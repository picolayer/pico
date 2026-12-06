// The camera, for a photo to show pico: the system's own (so Camera Control and the volume
// buttons take the picture too), in the app and in the capture extension the Lock Screen opens.

import SwiftUI
import UIKit
import UniformTypeIdentifiers

/// The system camera, for one photo at a time.
struct CameraPicker: UIViewControllerRepresentable {
    let taken: (UIImage) -> Void
    var cancelled: () -> Void = {}

    func makeUIViewController(context: Context) -> UIImagePickerController {
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        picker.mediaTypes = [UTType.image.identifier]
        picker.cameraCaptureMode = .photo
        picker.cameraDevice = .rear
        picker.delegate = context.coordinator
        return picker
    }

    func updateUIViewController(_ picker: UIImagePickerController, context: Context) {
        context.coordinator.parent = self
    }

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    @MainActor
    final class Coordinator: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
        var parent: CameraPicker

        init(_ parent: CameraPicker) {
            self.parent = parent
        }

        func imagePickerController(
            _ picker: UIImagePickerController,
            didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]
        ) {
            guard let image = info[.originalImage] as? UIImage else { return }
            parent.taken(image)
        }

        func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
            parent.cancelled()
        }
    }
}

extension UIImage {
    /// The longest side a photo for Pico keeps: enough to read a whiteboard or a screen, small
    /// enough to reach the Mac quickly (models scale larger ones down anyway).
    static let photoSide: CGFloat = 2048

    /// As a JPEG for pico: upright (the camera's rotation drawn in) and at most `photoSide` on
    /// its longest side.
    func photoJPEG(side: CGFloat = UIImage.photoSide) -> Data? {
        let longest = max(size.width, size.height)
        guard longest > 0 else { return nil }
        let scale = min(1, side / longest)
        let target = CGSize(width: (size.width * scale).rounded(), height: (size.height * scale).rounded())
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        format.opaque = true
        let upright = UIGraphicsImageRenderer(size: target, format: format).image { _ in
            draw(in: CGRect(origin: .zero, size: target))
        }
        return upright.jpegData(compressionQuality: 0.8)
    }
}
