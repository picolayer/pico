// The camera Pico's camera button opens: photos and videos (up to a minute), the rear
// camera. The same in the app and in `PicoCamera` (on the lock screen), as Apple asks. Apple's
// picker handles the Camera Control and the volume buttons (`AVCaptureEventInteraction`), which
// keeps the lock screen's camera running.

import SwiftUI
import UIKit
import UniformTypeIdentifiers

struct CaptureCamera: UIViewControllerRepresentable {
    /// What was taken (nil: cancelled). Called before the picker lets go of a video's file, so
    /// keep it then (`Captured.keep`).
    let took: @MainActor (Captured?) -> Void

    func makeUIViewController(context: Context) -> UIImagePickerController {
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        picker.mediaTypes = [UTType.image.identifier, UTType.movie.identifier]
        picker.cameraDevice = .rear
        // Up to a minute keeps it under what the Mac takes (100 MB).
        picker.videoQuality = .typeHigh
        picker.videoMaximumDuration = 60
        picker.delegate = context.coordinator
        return picker
    }

    func updateUIViewController(_ controller: UIImagePickerController, context: Context) {}

    func makeCoordinator() -> Coordinator { Coordinator(took: took) }

    final class Coordinator: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
        let took: @MainActor (Captured?) -> Void

        init(took: @escaping @MainActor (Captured?) -> Void) {
            self.took = took
        }

        func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
            if let movie = info[.mediaURL] as? URL {
                took(.video(movie))
            } else if let image = info[.originalImage] as? UIImage, let jpeg = image.jpegData(compressionQuality: 0.85) {
                took(.photo(jpeg))
            } else {
                took(nil)
            }
        }

        func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
            took(nil)
        }
    }
}
