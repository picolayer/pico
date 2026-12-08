// Files with a message, as on the Mac (its + menu's "Add files", and a pasted picture): photos,
// one taken now, a picture you copied, or any file. Each goes to the Mac as soon as it's picked (up to 100 MB), so sending doesn't wait; the
// strip over the prompt shows them, going, there or failed, each with ✕ to take it off.

import Combine
import PhotosUI
import UIKit
import SwiftUI
import UniformTypeIdentifiers

/// The largest file the Mac takes.
let attachmentLimit = 100 * 1024 * 1024

/// The prompt's +: add photos, take one, paste a picture you copied, or add files.
struct AddMenu: View {
    @Environment(AppModel.self) private var model
    /// There's a picture to paste (asking doesn't read it, so iOS doesn't ask you first).
    @State private var pasteable = UIPasteboard.general.hasImages
    @State private var photosOpen = false
    @State private var photos: [PhotosPickerItem] = []
    @State private var filesOpen = false
    @State private var cameraOpen = false

    var body: some View {
        Menu {
            Button("Photos", systemImage: "photo.on.rectangle") { photosOpen = true }
            if UIImagePickerController.isSourceTypeAvailable(.camera) {
                Button("Take Photo", systemImage: "camera") { cameraOpen = true }
            }
            Button("Files", systemImage: "folder") { filesOpen = true }
            if pasteable {
                Button("Paste", systemImage: "doc.on.clipboard") { paste() }
                    .accessibilityHint("Attaches the picture you copied")
            }
        } label: {
            Image(systemName: "plus")
                .font(.body.weight(.semibold))
                .foregroundStyle(.ink)
                .frame(width: 34, height: 34)
                .contentShape(.circle)
        }
        .accessibilityLabel("Add")
        .accessibilityIdentifier("prompt-add")
        .photosPicker(isPresented: $photosOpen, selection: $photos, maxSelectionCount: 10, matching: .any(of: [.images, .screenshots]))
        .onChange(of: photos) { _, picked in
            guard !picked.isEmpty else { return }
            photos = []
            Task { await add(picked) }
        }
        .fileImporter(isPresented: $filesOpen, allowedContentTypes: [.item], allowsMultipleSelection: true) { result in
            if case .success(let urls) = result { add(urls) }
        }
        // Something copied here, or in another app while away.
        .onReceive(NotificationCenter.default.publisher(for: UIPasteboard.changedNotification)) { _ in
            pasteable = UIPasteboard.general.hasImages
        }
        .onReceive(NotificationCenter.default.publisher(for: UIApplication.didBecomeActiveNotification)) { _ in
            pasteable = UIPasteboard.general.hasImages
        }
        .fullScreenCover(isPresented: $cameraOpen) {
            CameraView { image in
                if let image { add(image, name: Self.name("photo", "jpg")) }
            }
            .ignoresSafeArea()
        }
    }

    /// Attach the pictures you copied.
    private func paste() {
        let pictures = Self.pictures(on: .general)
        guard !pictures.isEmpty else {
            model.problem = String(localized: "There's no picture to paste: copy one first.")
            return
        }
        for picture in pictures {
            guard picture.data.count <= attachmentLimit else {
                model.problem = String(localized: "That picture is too big to attach: up to 100 MB.")
                continue
            }
            model.attach(picture.data, name: Self.name("pasted", picture.ext), type: picture.type, thumbnail: UIImage(data: picture.data)?.thumbnail())
        }
    }

    /// The pictures on `board`, as files: one as it was copied (a screenshot stays a PNG, sharp),
    /// several as JPEGs.
    static func pictures(on board: UIPasteboard) -> [(data: Data, type: String, ext: String)] {
        let images = board.images ?? []
        if images.count == 1 {
            if let png = board.data(forPasteboardType: UTType.png.identifier) { return [(png, "image/png", "png")] }
            if let jpeg = board.data(forPasteboardType: UTType.jpeg.identifier) { return [(jpeg, "image/jpeg", "jpg")] }
        }
        return images.compactMap { image in image.jpegData(compressionQuality: 0.85).map { ($0, "image/jpeg", "jpg") } }
    }

    private func add(_ picked: [PhotosPickerItem]) async {
        for item in picked {
            guard let data = try? await item.loadTransferable(type: Data.self), let image = UIImage(data: data) else {
                model.problem = String(localized: "Couldn't read that photo.")
                continue
            }
            add(image, name: Self.name("photo", "jpg"))
        }
    }

    private func add(_ image: UIImage, name: String) {
        guard let data = image.jpegData(compressionQuality: 0.85) else { return }
        guard data.count <= attachmentLimit else {
            model.problem = String(localized: "That photo is too big to attach: up to 100 MB.")
            return
        }
        model.attach(data, name: name, type: "image/jpeg", thumbnail: image.thumbnail())
    }

    private func add(_ urls: [URL]) {
        for url in urls {
            let open = url.startAccessingSecurityScopedResource()
            defer { if open { url.stopAccessingSecurityScopedResource() } }
            guard let data = try? Data(contentsOf: url) else {
                model.problem = String(localized: "Couldn't read \(url.lastPathComponent).")
                continue
            }
            guard data.count <= attachmentLimit else {
                model.problem = String(localized: "\(url.lastPathComponent) is too big to attach: up to 100 MB.")
                continue
            }
            let type = UTType(filenameExtension: url.pathExtension)?.preferredMIMEType ?? "application/octet-stream"
            let thumbnail = type.hasPrefix("image/") ? UIImage(data: data)?.thumbnail() : nil
            model.attach(data, name: url.lastPathComponent, type: type, thumbnail: thumbnail)
        }
    }

    /// `photo-20261207-143002.jpg`, as the Mac names a pasted picture.
    static func name(_ what: String, _ ext: String, at date: Date = .now) -> String {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.dateFormat = "yyyyMMdd-HHmmss"
        return "\(what)-\(f.string(from: date)).\(ext)"
    }
}

/// The files going with the next message, over the prompt.
struct AttachmentsStrip: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        if !model.attachments.isEmpty {
            ScrollView(.horizontal) {
                HStack(spacing: 8) {
                    ForEach(model.attachments) { file in
                        AttachmentPill(file: file) {
                            withAnimation(.snappy) { model.unattach(file.id) }
                        }
                    }
                }
                .padding(.horizontal, 4)
            }
            .scrollIndicators(.hidden)
            .transition(.opacity)
        }
    }
}

struct AttachmentPill: View {
    let file: PendingAttachment
    let remove: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            thumbnail
                .frame(width: 28, height: 28)
                .clipShape(.rect(cornerRadius: 6))
            VStack(alignment: .leading, spacing: 1) {
                Text(file.name)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(.ink)
                    .lineLimit(1)
                    .truncationMode(.middle)
                Text(status)
                    .font(.caption2)
                    .foregroundStyle(isFailed ? AnyShapeStyle(.red) : AnyShapeStyle(.dim))
            }
            .frame(maxWidth: 140, alignment: .leading)
            if file.state == .uploading {
                ProgressView().controlSize(.small)
            } else if case .failed = file.state {
                Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.red).imageScale(.small)
            }
            Button(action: remove) {
                Image(systemName: "xmark")
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.dim)
                    .frame(width: 22, height: 22)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Take off \(file.name)")
        }
        .padding(.leading, 6)
        .padding(.trailing, 4)
        .padding(.vertical, 5)
        .glassEffect(in: .rect(cornerRadius: 12))
        .accessibilityElement(children: .contain)
    }

    @ViewBuilder private var thumbnail: some View {
        if let data = file.thumbnail, let image = UIImage(data: data) {
            Image(uiImage: image).resizable().scaledToFill()
        } else {
            Image(systemName: "doc").foregroundStyle(.muted)
        }
    }

    private var isFailed: Bool {
        if case .failed = file.state { true } else { false }
    }

    private var status: String {
        switch file.state {
        case .uploading: String(localized: "Sending…")
        case .ready: Int64(file.size).formatted(.byteCount(style: .file))
        case .failed: String(localized: "Didn't go")
        }
    }
}

/// The camera, for a photo to send.
struct CameraView: UIViewControllerRepresentable {
    let took: (UIImage?) -> Void

    func makeUIViewController(context: Context) -> UIImagePickerController {
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        picker.delegate = context.coordinator
        return picker
    }

    func updateUIViewController(_ controller: UIImagePickerController, context: Context) {}

    func makeCoordinator() -> Coordinator { Coordinator(took: took) }

    final class Coordinator: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
        let took: (UIImage?) -> Void

        init(took: @escaping (UIImage?) -> Void) {
            self.took = took
        }

        func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
            took(info[.originalImage] as? UIImage)
            picker.dismiss(animated: true)
        }

        func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
            took(nil)
            picker.dismiss(animated: true)
        }
    }
}

extension UIImage {
    /// A small copy, for the strip (JPEG).
    func thumbnail(side: CGFloat = 96) -> Data? {
        let scale = side / max(size.width, size.height, 1)
        let target = CGSize(width: size.width * scale, height: size.height * scale)
        return UIGraphicsImageRenderer(size: target).image { _ in draw(in: CGRect(origin: .zero, size: target)) }
            .jpegData(compressionQuality: 0.7)
    }
}
