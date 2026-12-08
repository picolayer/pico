// Pico's camera in the app, over whatever's on screen: from the Camera Control while the iPhone is
// unlocked, a shortcut, `pico://camera`, or the prompt's + → Take Photo. Shown from the topmost
// screen (Settings, a card, any sheet): SwiftUI doesn't present from below a sheet that's showing.
// It closes before handing back what it took, so the screen under it can move (to the prompt).

import SwiftUI
import UIKit

@MainActor
enum CameraSheet {
    /// The camera showing now.
    private static var showing: UIViewController?

    /// Whether the camera's up.
    static var isShowing: Bool { showing != nil }

    /// Shows the camera with `modes`; `took` gets what it took, in which mode, once it's closed.
    /// False when there's nothing on screen to show it over yet.
    @discardableResult
    static func present(
        modes: [CameraMode],
        colour: UInt32,
        took: @escaping @MainActor (Captured, CameraMode) -> Void
    ) -> Bool {
        if showing != nil { return true }
        guard let top = topmost() else { return false }
        let camera = CameraHost(rootView: AnyView(EmptyView()))
        camera.rootView = AnyView(
            CaptureView(modes: modes, colour: colour, inApp: true) { taken, mode in
                // A video's file goes once this returns: keep it before the camera closes.
                let kept = taken.keptForLater()
                close {
                    if let kept { took(kept, mode) }
                }
            } close: {
                close()
            }
        )
        camera.modalPresentationStyle = .fullScreen
        camera.overrideUserInterfaceStyle = .dark
        showing = camera
        top.present(camera, animated: true)
        return true
    }

    /// Closes the camera, if it's showing; then `done`. (Pico was opened from the lock screen's
    /// camera with what it took: that's the camera, already.)
    static func close(animated: Bool = true, _ done: (@MainActor () -> Void)? = nil) {
        guard let camera = showing else {
            done?()
            return
        }
        showing = nil
        // The camera itself: its presenter can be the window's root, which would take down what's
        // between (Settings) too, behind SwiftUI's back.
        guard camera.presentingViewController != nil else {
            done?()
            return
        }
        camera.dismiss(animated: animated) { done?() }
    }

    /// The screen on top: the key window's, then whatever it presents, all the way up.
    private static func topmost() -> UIViewController? {
        let window = UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .flatMap(\.windows)
            .first(where: \.isKeyWindow)
        var top = window?.rootViewController
        while let next = top?.presentedViewController, !next.isBeingDismissed { top = next }
        return top
    }
}

/// The camera's screen: no status bar, portrait.
private final class CameraHost: UIHostingController<AnyView> {
    override var prefersStatusBarHidden: Bool { true }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .portrait }
}

extension Captured {
    /// The same, with a video copied somewhere it stays until it's sent (the camera lets go of
    /// its own file); nil if it couldn't be.
    func keptForLater() -> Captured? {
        guard case .video(let movie) = self else { return self }
        let copy = FileManager.default.temporaryDirectory.appending(path: "pico-taken-\(UUID().uuidString).\(movie.pathExtension)")
        guard (try? FileManager.default.copyItem(at: movie, to: copy)) != nil else { return nil }
        return .video(copy)
    }
}
