// Settings → Buttons and Shortcuts: how to put Pico on the Action button and the Camera Control,
// in Control Center and on the Lock Screen, and Pico's own shortcuts (`App/Shortcuts.swift`),
// which are there as soon as the app is. The iPhone's own Settings can't be opened at those
// pages from here, so each says where to go, step by step.

import AppIntents
import AVFoundation
import SwiftUI

struct ButtonsView: View {
    /// "Pico", or "Pico Dev" for a developer build: what the iPhone's Settings lists.
    private var name: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Pico"
    }

    var body: some View {
        Form {
            Section {
                Steps([
                    "Open the **Settings** app, then **Action Button**.",
                    "Swipe to **Controls**, tap **Choose a Control**, and search for \(name): **Pico Camera** or **Ask Pico**.",
                    "Or swipe to **Shortcut**, tap **Choose a Shortcut**, and pick one of \(name)'s below.",
                ])
            } header: {
                Label("Action button", systemImage: "button.programmable")
            } footer: {
                Text("On iPhone 15 Pro and later. Press and hold the Action button to run it.")
            }
            .accessibilityIdentifier("buttons-action")

            Section {
                CameraAccess()
                Steps([
                    "Open the **Settings** app, then **Camera** → **Camera Control**.",
                    "Under **Launch Camera**, choose **\(name)**.",
                    "Press the Camera Control: Pico's camera opens, even while your iPhone is locked. Swipe to a mode (or slide on the Camera Control), then press it again for a photo, or hold it for a video. After Face ID, Pico opens with it: in the prompt for a note, or sent with the mode's prompt.",
                ])
                NavigationLink(value: SettingsRoute.camera) {
                    Label("Camera Modes", systemImage: "camera.viewfinder")
                }
                .accessibilityIdentifier("buttons-camera-modes")
            } header: {
                Label("Camera Control", systemImage: "camera.shutter.button")
            } footer: {
                Text("On iPhone 16 and later. \(name) needs the camera first, or iOS doesn't offer it there. Without Face ID, what you took waits, and is attached when you next open \(name).")
            }
            .accessibilityIdentifier("buttons-camera")

            Section {
                Steps([
                    "**Control Center**: swipe down from the top right, tap **+**, then **Add a Control**, and search for \(name).",
                    "**Lock Screen**: touch and hold it, tap **Customize**, then **Lock Screen**, and tap a control at the bottom to replace it.",
                ])
            } header: {
                Label("Control Center and the Lock Screen", systemImage: "switch.2")
            } footer: {
                Text("Pico Camera and Ask Pico are there as controls.")
            }

            Section {
                ForEach(Self.shortcuts, id: \.symbol) { shortcut in
                    Label {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(shortcut.title)
                            Text(shortcut.does).font(.footnote).foregroundStyle(.secondary)
                        }
                    } icon: {
                        Image(systemName: shortcut.symbol)
                    }
                }
                ShortcutsLink()
                    .frame(maxWidth: .infinity)
                    .listRowBackground(Color.clear)
            } header: {
                Label("Shortcuts and Siri", systemImage: "square.2.layers.3d")
            } footer: {
                Text("They're in the Shortcuts app as soon as \(name) is installed. Ask Siri: “Ask \(name)”, “Tell \(name)”, “What needs me in \(name)”.")
            }
            .accessibilityIdentifier("buttons-shortcuts")
        }
        .navigationTitle("Buttons and Shortcuts")
        .navigationBarTitleDisplayMode(.inline)
    }

    /// Pico's own shortcuts, as `PicoShortcuts` has them.
    static let shortcuts: [(title: LocalizedStringKey, does: LocalizedStringKey, symbol: String)] = [
        ("Open Pico", "Opens Pico.", "circle.circle"),
        ("Ask Pico", "Opens Pico ready to type or dictate.", "text.bubble"),
        ("Tell Pico", "Sends Pico a message without opening it.", "paperplane"),
        ("What Needs Me", "Says what needs you, and what's running.", "exclamationmark.bubble"),
        ("Pico Camera", "A photo or video for Pico, with a note if you like.", "camera"),
    ]
}

/// Whether Pico may use the camera (and the microphone, for videos). The lock screen's camera
/// needs it given here first: until then iOS doesn't list Pico for the Camera Control, and opens
/// the app instead of the camera.
private struct CameraAccess: View {
    @Environment(\.openURL) private var openURL
    @State private var camera = AVCaptureDevice.authorizationStatus(for: .video)

    var body: some View {
        switch camera {
        case .authorized:
            LabeledContent("Camera", value: String(localized: "Allowed"))
        case .notDetermined:
            Button("Allow the Camera", systemImage: "camera") {
                Task {
                    _ = await AVCaptureDevice.requestAccess(for: .video)
                    _ = await AVCaptureDevice.requestAccess(for: .audio)
                    camera = AVCaptureDevice.authorizationStatus(for: .video)
                }
            }
            .accessibilityIdentifier("allow-camera")
        default:
            Button("Allow the Camera in Settings", systemImage: "camera") {
                if let url = URL(string: UIApplication.openSettingsURLString) { openURL(url) }
            }
        }
    }
}

/// Numbered steps, one row each.
private struct Steps: View {
    let steps: [LocalizedStringKey]

    init(_ steps: [LocalizedStringKey]) {
        self.steps = steps
    }

    var body: some View {
        ForEach(Array(steps.enumerated()), id: \.offset) { n, step in
            HStack(alignment: .firstTextBaseline, spacing: 10) {
                Text("\(n + 1)")
                    .font(.callout.weight(.semibold).monospacedDigit())
                    .foregroundStyle(.secondary)
                Text(step)
            }
        }
    }
}
