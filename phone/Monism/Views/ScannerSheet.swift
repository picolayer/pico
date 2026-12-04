// Scanning the code the Mac shows, with the camera (VisionKit's live scanner).

import AVFoundation
import SwiftUI
import UIKit
import Vision
import VisionKit

struct ScannerSheet: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL
    /// Called once, with the first monism code seen.
    let found: (LinkCode) -> Void
    @State private var access: AVAuthorizationStatus = AVCaptureDevice.authorizationStatus(for: .video)

    var body: some View {
        NavigationStack {
            Group {
                if !DataScannerViewController.isSupported {
                    ContentUnavailableView {
                        Label("Can't Scan Here", systemImage: "camera.badge.ellipsis")
                    } description: {
                        Text("This device has no camera that scans codes. On your Mac, click **Copy link** under the code, then paste it here.")
                    }
                } else {
                    switch access {
                    case .authorized:
                        CodeScanner(found: found)
                            .ignoresSafeArea()
                            .overlay(alignment: .bottom) {
                                Text("Point at the code on your Mac")
                                    .font(.subheadline.weight(.medium))
                                    .padding(.horizontal, 16)
                                    .padding(.vertical, 10)
                                    .glassEffect(in: .capsule)
                                    .padding(.bottom, 24)
                            }
                    case .notDetermined:
                        ProgressView()
                            .task {
                                _ = await AVCaptureDevice.requestAccess(for: .video)
                                access = AVCaptureDevice.authorizationStatus(for: .video)
                            }
                    default:
                        ContentUnavailableView {
                            Label("Camera Is Off for monism", systemImage: "camera.fill")
                        } description: {
                            Text("Allow it in Settings to scan the code, or paste the link from your Mac instead.")
                        } actions: {
                            Button("Open Settings") {
                                if let url = URL(string: UIApplication.openSettingsURLString) { openURL(url) }
                            }
                            .buttonStyle(.glass)
                        }
                    }
                }
            }
            .navigationTitle("Scan Code")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", systemImage: "xmark", role: .cancel) { dismiss() }
                }
            }
        }
    }
}

/// The camera, looking for QR codes; reports the first one that's a monism link.
private struct CodeScanner: UIViewControllerRepresentable {
    let found: (LinkCode) -> Void

    func makeUIViewController(context: Context) -> DataScannerViewController {
        let scanner = DataScannerViewController(
            recognizedDataTypes: [.barcode(symbologies: [.qr])],
            qualityLevel: .balanced,
            recognizesMultipleItems: false,
            isHighFrameRateTrackingEnabled: false,
            isPinchToZoomEnabled: true,
            isGuidanceEnabled: false,
            isHighlightingEnabled: true
        )
        scanner.delegate = context.coordinator
        return scanner
    }

    func updateUIViewController(_ scanner: DataScannerViewController, context: Context) {
        if !scanner.isScanning, DataScannerViewController.isAvailable {
            try? scanner.startScanning()
        }
    }

    static func dismantleUIViewController(_ scanner: DataScannerViewController, coordinator: Coordinator) {
        scanner.stopScanning()
    }

    func makeCoordinator() -> Coordinator {
        Coordinator(found: found)
    }

    @MainActor
    final class Coordinator: NSObject, DataScannerViewControllerDelegate {
        let found: (LinkCode) -> Void
        private var done = false

        init(found: @escaping (LinkCode) -> Void) {
            self.found = found
        }

        func dataScanner(_ scanner: DataScannerViewController, didAdd added: [RecognizedItem], allItems: [RecognizedItem]) {
            guard !done else { return }
            for item in added {
                if case .barcode(let barcode) = item, let text = barcode.payloadStringValue, let code = LinkCode(text) {
                    done = true
                    scanner.stopScanning()
                    UINotificationFeedbackGenerator().notificationOccurred(.success)
                    found(code)
                    return
                }
            }
        }
    }
}
