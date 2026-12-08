// Pico's camera in the app, over whatever's on screen: from a shortcut, or the Camera Control
// while the iPhone is unlocked. Shown from the topmost screen (Settings, a card, any sheet):
// SwiftUI doesn't present from below a sheet that's showing, so the camera didn't come up then.

import UIKit

@MainActor
enum CameraSheet {
    /// The camera showing now and what it hands back to, kept while it shows.
    private static var showing: (picker: UIImagePickerController, delegate: CapturePicker)?

    /// Shows the camera; `took` gets what it took (nil: cancelled) before it closes. False when
    /// there's no camera (the Simulator) or nothing on screen to show it over yet.
    @discardableResult
    static func present(_ took: @escaping @MainActor (Captured?) -> Void) -> Bool {
        if showing != nil { return true }
        guard UIImagePickerController.isSourceTypeAvailable(.camera), let top = topmost() else { return false }
        let delegate = CapturePicker { taken in
            took(taken)
            showing?.picker.dismiss(animated: true)
            showing = nil
        }
        let picker = delegate.picker(colour: Appearance.shared.accent.shades.dark)
        picker.modalPresentationStyle = .fullScreen
        showing = (picker, delegate)
        top.present(picker, animated: true)
        return true
    }

    /// Closes the camera, if it's showing (Pico was opened from the lock screen's camera, with what
    /// it took: that's the camera, already).
    static func close() {
        showing?.picker.dismiss(animated: false)
        showing = nil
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
