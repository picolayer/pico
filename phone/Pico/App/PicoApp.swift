// pico on the iPhone: what needs you, the work, and a line to the lead, from the Mac pico
// runs on, over Tailscale.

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
        return true
    }

    func application(_ application: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken deviceToken: Data) {
        Task { await model.gotPushToken(deviceToken) }
    }

    func application(_ application: UIApplication, didFailToRegisterForRemoteNotificationsWithError error: any Error) {
        // The Simulator, or a build without the push entitlement: no notifications, nothing else changes.
    }

    /// An urgent one woke pico in the background: ring, in case its extension couldn't (it's the
    /// same alarm, so it never rings twice).
    func application(
        _ application: UIApplication,
        didReceiveRemoteNotification userInfo: [AnyHashable: Any]
    ) async -> UIBackgroundFetchResult {
        guard Ring.wanted(userInfo) else { return .noData }
        let alert = (userInfo["aps"] as? [String: Any])?["alert"] as? [String: Any]
        let title = alert?["title"] as? String ?? "pico"
        return await Ring.start(title: title, about: userInfo["about"] as? String) ? .newData : .failed
    }

    /// In front: shown anyway; it may be about something that isn't on screen. An urgent one
    /// rings too.
    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification
    ) async -> UNNotificationPresentationOptions {
        let content = notification.request.content
        if Ring.wanted(content.userInfo) {
            await Ring.start(title: content.title, about: content.userInfo["about"] as? String)
        }
        return [.banner, .list, .sound]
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
    /// A code the Camera app (or a link) opened pico with.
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
        .onOpenURL { url in
            // `pico://ask`: open ready to type (a shortcut on the Action button, say).
            if url.scheme == "pico", url.host() == "ask" {
                model.askForPrompt()
                return
            }
            guard let code = LinkCode(url.absoluteString) else { return }
            incoming = code
        }
        .sheet(item: relinking) { code in
            RelinkSheet(code: code)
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
        if arguments.contains("-sample-data") { return .preview() }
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
