// Showing Pico a photo: the camera, full screen (Camera Control and the volume buttons take
// the picture), then back to the prompt with it attached, to say what it's about. Without a
// camera (the Simulator) or with it turned off for Pico, one from your library instead.

import AVFoundation
import PhotosUI
import SwiftUI
import UIKit

struct CameraSheet: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL
    /// Called with the photo taken (or chosen); then the sheet closes.
    let taken: (Photo) -> Void
    @State private var access = AVCaptureDevice.authorizationStatus(for: .video)
    @State private var chosen: PhotosPickerItem?

    private var hasCamera: Bool { UIImagePickerController.isSourceTypeAvailable(.camera) }

    var body: some View {
        Group {
            if hasCamera, access == .authorized {
                CameraPicker(taken: keep) { dismiss() }
                    .ignoresSafeArea()
            } else if hasCamera, access == .notDetermined {
                ProgressView()
                    .task {
                        _ = await AVCaptureDevice.requestAccess(for: .video)
                        access = AVCaptureDevice.authorizationStatus(for: .video)
                    }
            } else {
                noCamera
            }
        }
        .onChange(of: chosen) { _, item in
            guard let item else { return }
            Task {
                if let data = try? await item.loadTransferable(type: Data.self), let image = UIImage(data: data) {
                    keep(image)
                }
            }
        }
    }

    private func keep(_ image: UIImage) {
        if let photo = Photo(image: image) { taken(photo) }
        dismiss()
    }

    private var noCamera: some View {
        NavigationStack {
            ContentUnavailableView {
                if hasCamera {
                    Label("Camera Is Off for Pico", systemImage: "camera.fill")
                } else {
                    Label("No Camera Here", systemImage: "camera")
                }
            } description: {
                Text(hasCamera
                    ? "Allow it in Settings to take photos for Pico, or choose one from your library."
                    : "Choose a photo from your library to show Pico.")
            } actions: {
                PhotosPicker(selection: $chosen, matching: .images) {
                    Text("Choose a Photo")
                }
                .buttonStyle(OutlineButtonStyle())
                .accessibilityIdentifier("choose-photo")
                if hasCamera {
                    Button("Open Settings") {
                        if let url = URL(string: UIApplication.openSettingsURLString) { openURL(url) }
                    }
                    .buttonStyle(.glass)
                }
            }
            .background(.canvas)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", systemImage: "xmark") { dismiss() }
                }
            }
        }
    }
}

/// The photos going with the next message, over the prompt: each can be taken off.
struct AttachedPhotos: View {
    let photos: [Photo]
    let remove: (Photo) -> Void

    var body: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(photos) { photo in
                    Image(uiImage: photo.preview)
                        .resizable()
                        .scaledToFill()
                        .frame(width: 64, height: 64)
                        .clipShape(.rect(cornerRadius: 14))
                        .overlay(alignment: .topTrailing) {
                            Button {
                                remove(photo)
                            } label: {
                                Image(systemName: "xmark")
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(.ink)
                                    .frame(width: 22, height: 22)
                                    .background(.canvas.opacity(0.85), in: .circle)
                            }
                            .buttonStyle(.plain)
                            .padding(4)
                            .accessibilityLabel("Remove Photo")
                        }
                        .accessibilityElement(children: .contain)
                        .accessibilityLabel("Photo")
                }
            }
            .padding(8)
            // The glass hugs the photos, not the whole width.
            .glassEffect(in: .rect(cornerRadius: 22))
        }
        .scrollIndicators(.hidden)
        .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
        .scrollClipDisabled()
        .accessibilityIdentifier("attached-photos")
        .transition(.opacity)
    }
}

/// Small pictures of the photos that went with something you said.
struct PhotoThumbnails: View {
    let photos: [Photo]
    var side: CGFloat = 72

    var body: some View {
        HStack(spacing: 6) {
            ForEach(photos) { photo in
                Image(uiImage: photo.preview)
                    .resizable()
                    .scaledToFill()
                    .frame(width: side, height: side)
                    .clipShape(.rect(cornerRadius: 12))
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(photos.count == 1 ? Text("Photo") : Text("\(photos.count) photos"))
    }
}
