// Pico on the iPhone: what needs you, the work, and a line to the lead, from the Mac Pico
// runs on, over Tailscale.

import AppIntents
import LockedCameraCapture
import SwiftUI
import UserNotifications

@main
struct PicoApp: App {
    @UIApplicationDelegateAdaptor private var delegate: AppDelegate
    @Environment(\.scenePhase) private var phase

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(delegate.model)
                // Buttons, links and toolbars in black, white and grey, as on the Mac; the accent
                // is only for marks (and the caret).
                .tint(.ink)
        }
        .onChange(of: phase) { _, phase in
            // Follow the Mac while the app is in front; let go in the background.
            switch phase {
            case .active: delegate.model.start()
            case .background: delegate.model.stop()
            default: break
            }
        }
    }
}

/// The app's start, and its notifications: the address Apple gives this iPhone for them, and
/// what was tapped or pressed on one. It holds the model, so a button pressed on the lock screen
/// (which wakes the app in the background, with no window) reaches the same one.
@MainActor
final class AppDelegate: NSObject, UIApplicationDelegate, UNUserNotificationCenterDelegate {
    let model = AppModel.launching()

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
    ) -> Bool {
        let center = UNUserNotificationCenter.current()
        center.delegate = self
        center.setNotificationCategories(Notes.categories)
        // Apple's addresses for the island, for the Mac (it wakes the app with one for an
        // activity the Mac started).
        let model = model
        Island.follow { token in await model.gotIsland(token) }
        // What the shortcuts work with (`Shortcuts.swift`).
        AppDependencyManager.shared.add(dependency: model)
        // What Pico's camera took on the lock screen goes to Pico as soon as it's here.
        Captures.follow { await model.sendCaptures() }
        return true
    }

    func application(_ application: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken deviceToken: Data) {
        Task { await model.gotPushToken(deviceToken) }
    }

    func application(_ application: UIApplication, didFailToRegisterForRemoteNotificationsWithError error: any Error) {
        // The Simulator, or a build without the push entitlement: no notifications, nothing else changes.
    }

    /// In front: shown anyway; it may be about something that isn't on screen.
    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification
    ) async -> UNNotificationPresentationOptions {
        [.banner, .list, .sound]
    }

    /// Tapped: open what it's about. A button: do it.
    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
        guard let item = NoteItem(response.notification.request.content.userInfo["about"] as? String) else { return }
        if response.actionIdentifier == UNNotificationDefaultActionIdentifier {
            model.opening = item.route
        } else if let action = NoteAction(rawValue: response.actionIdentifier) {
            await model.act(action, on: item, text: (response as? UNTextInputNotificationResponse)?.userText)
        }
    }
}

/// Linked: the app. Not yet: how to link.
struct RootView: View {
    @Environment(AppModel.self) private var model
    /// A code the Camera app (or a link) opened Pico with.
    @State private var incoming: LinkCode?

    var body: some View {
        Group {
            if model.isLinked {
                MainView()
                    .transition(.opacity)
            } else {
                LinkView(incoming: $incoming)
                    .transition(.opacity)
            }
        }
        .animation(.smooth, value: model.isLinked)
        // Light, dark, or as the phone is (Settings → Appearance).
        .preferredColorScheme(Appearance.shared.theme.scheme)
        .onOpenURL { url in
            // `pico://ask`: open ready to type (a shortcut on the Action button, say).
            if url.scheme == "pico", url.host() == "ask" {
                model.askForPrompt()
                return
            }
            // `pico://task/24`, `pico://card/5`: straight to it.
            if let route = Route(url) {
                model.opening = route
                return
            }
            guard let code = LinkCode(url.absoluteString) else { return }
            incoming = code
        }
        .sheet(item: relinking) { code in
            RelinkSheet(code: code)
        }
        // A shortcut or control asked for the prompt or the camera (`IntentInbox`).
        .onAppear(perform: answerAsk)
        .onReceive(NotificationCenter.default.publisher(for: .picoAsked)) { _ in answerAsk() }
        // Opened from Pico's camera on the lock screen: what it took goes now.
        .onContinueUserActivity(NSUserActivityTypeLockedCameraCapture) { _ in
            Task { await model.sendCaptures() }
        }
        .fullScreenCover(isPresented: Binding(get: { model.capturing }, set: { model.capturing = $0 })) {
            CaptureCamera { taken in
                model.capturing = false
                guard let taken else { return }
                // Kept now: the camera lets go of a video's file once this returns.
                let folder = FileManager.default.temporaryDirectory.appending(path: "captures/\(UUID().uuidString)")
                guard let file = try? taken.keep(in: folder) else {
                    model.problem = String(localized: "Couldn't keep what the camera took.")
                    return
                }
                Task { await model.send(captured: file, from: folder) }
            }
            .ignoresSafeArea()
        }
    }

    /// Shows what a shortcut or control asked for, once linked.
    private func answerAsk() {
        guard model.isLinked, let ask = IntentInbox.take() else { return }
        switch ask {
        case .prompt: model.askForPrompt()
        case .camera: model.capturing = true
        }
    }

    /// A code scanned while already linked: link to that Mac instead?
    private var relinking: Binding<LinkCode?> {
        Binding(
            get: { model.isLinked ? incoming : nil },
            set: { incoming = $0 }
        )
    }
}

extension AppModel {
    /// The model the app starts with. For UI tests (debug builds only): `-sample-data` shows made-up
    /// cards and tasks; `-unlinked` starts from the link screen.
    static func launching(arguments: [String] = ProcessInfo.processInfo.arguments) -> AppModel {
        #if DEBUG
        if arguments.contains("-sample-data") {
            // A fresh start each time: what one run typed or chose doesn't carry into the next.
            for key in ["home.draft", "cards.groupBy"] { UserDefaults.standard.removeObject(forKey: key) }
            return .preview()
        }
        if arguments.contains("-unlinked") { LinkStore.clear() }
        #endif
        return AppModel()
    }
}

extension LinkCode: Identifiable {
    var id: String { code }
}

#Preview("Linked") {
    RootView()
        .environment(AppModel.preview())
}

#Preview("Not linked") {
    RootView()
        .environment(AppModel.preview(linked: false))
}
