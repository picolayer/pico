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
            // Your reading time counts while the app is in front.
            delegate.model.setInFront(phase == .active)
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
        // What Pico's camera took on the lock screen is attached as soon as it's here.
        Captures.follow { await model.sendCaptures() }
        Appearance.shared.tellCamera()
        #if DEBUG
        TestPresses.listen()
        #endif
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
            let info = response.notification.request.content.userInfo
            let text = action == .takeSuggestion ? info["suggest"] as? String : (response as? UNTextInputNotificationResponse)?.userText
            await model.act(action, on: item, text: text)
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
            // `pico://camera`: Pico's camera, as the Camera Control opens it.
            if url.scheme == "pico", url.host() == "camera" {
                IntentInbox.ask(.camera)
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
            Captures.openedFromCamera = .now
            if IntentInbox.pending == .camera { _ = IntentInbox.take() }
            CameraSheet.close()
            Task { await model.sendCaptures() }
        }
    }

    /// Shows what a shortcut or control asked for, once linked.
    private func answerAsk() {
        guard model.isLinked, let ask = IntentInbox.take() else { return }
        switch ask {
        case .prompt: model.askForPrompt()
        case .camera:
            // Over whatever's showing; a moment first, when it's just launched. Not when Pico was
            // opened from the lock screen's camera with what it took (iOS asks for the camera then
            // too), and not again while it's up (a second press would bring another once the
            // first closed).
            guard !CameraSheet.isShowing else { return }
            Task {
                try? await Task.sleep(for: .milliseconds(400))
                guard !Captures.justOpened, !CameraSheet.isShowing else { return }
                if !model.openCamera() {
                    model.problem = String(localized: "The camera isn't available right now.")
                }
            }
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
    /// cards and tasks; `-unlinked` starts from the link screen; `-open-camera` starts as the Camera
    /// Control starts it.
    static func launching(arguments: [String] = ProcessInfo.processInfo.arguments) -> AppModel {
        #if DEBUG
        // As when the Camera Control launches Pico: the camera's asked for before there's a screen.
        if arguments.contains("-open-camera") { IntentInbox.ask(.camera) }
        if arguments.contains("-sample-data") {
            // A fresh start each time: what one run typed or chose doesn't carry into the next.
            for key in ["home.draft", "appearance.layout"] + InboxSettings.Keys.all { UserDefaults.standard.removeObject(forKey: key) }
            InboxSettings.shared.reset()
            Appearance.shared.layout = HomeLayout(rawValue: UserDefaults.standard.string(forKey: "appearance.layout") ?? "") ?? .tabs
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

#if DEBUG
/// For the UI tests (debug builds only): the Camera Control pressed with Pico in front, as its
/// intent asks for the camera (`PicoCaptureIntent`), without leaving the app as opening a link
/// would. The tests post `com.picolayer.pico.test.camera` (a Darwin notification).
enum TestPresses {
    static let camera = "com.picolayer.pico.test.camera"

    static func listen() {
        CFNotificationCenterAddObserver(
            CFNotificationCenterGetDarwinNotifyCenter(), nil,
            { _, _, _, _, _ in
                Task { @MainActor in IntentInbox.ask(.camera) }
            },
            camera as CFString, nil, .deliverImmediately
        )
    }
}
#endif
