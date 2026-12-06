// Pico on the iPhone: what needs you, the work, and a line to the lead, from the Mac Pico
// runs on, over Tailscale.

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
/// (which wakes the app in the background, with no window) reaches the same one, and so do the
/// Action button, Camera Control and the controls, which can run before any screen shows.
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
        Launches.listen { [model] in model.open($0) }
        Task { [model] in await LockedPhotos.follow { model.took($0) } }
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
        .onOpenURL { url in
            // `pico://ask`: open ready to type; `pico://camera`: on the camera (for a Shortcut).
            if url.scheme == "pico", let launch = url.host().flatMap(Launch.init(link:)) {
                model.open(launch)
                return
            }
            guard let code = LinkCode(url.absoluteString) else { return }
            incoming = code
        }
        // Unlocked from the camera on the Lock Screen: its photos follow (`LockedPhotos`).
        .onContinueUserActivity(NSUserActivityTypeLockedCameraCapture) { _ in
            model.open(.prompt)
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
    /// cards and tasks (with `-sample-photo`, a photo from the Lock Screen waits over the prompt);
    /// `-unlinked` starts from the link screen.
    static func launching(arguments: [String] = ProcessInfo.processInfo.arguments) -> AppModel {
        #if DEBUG
        if arguments.contains("-sample-data") {
            let model = AppModel.preview()
            if arguments.contains("-sample-photo"), let photo = Photo.sample { model.took([photo]) }
            return model
        }
        if arguments.contains("-unlinked") { LinkStore.clear() }
        #endif
        return AppModel()
    }
}

extension Launch {
    /// The `pico://` address for it: `ask`, `camera`.
    init?(link host: String) {
        switch host {
        case "ask": self = .prompt
        case "camera": self = .camera
        default: return nil
        }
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
