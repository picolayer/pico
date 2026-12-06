// Pico's controls: buttons the system shows outside the app, for the Action button, Camera
// Control, Control Center and the Lock Screen. Each opens pico: on the prompt, or on the camera.

import AppIntents
import SwiftUI
import WidgetKit

@main
struct PicoControls: WidgetBundle {
    var body: some Widget {
        AskControl()
        CameraControl()
    }
}

/// Opens Pico ready to type or dictate.
struct AskControl: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(kind: "com.picolayer.Pico.ask") {
            ControlWidgetButton(action: AskIntent()) {
                Label("Ask Pico", systemImage: "text.bubble")
            }
        }
        .displayName("Ask Pico")
        .description("Opens Pico ready to type or dictate.")
    }
}

/// Opens Pico's camera: a photo to show it. The one Camera Control can launch; on a locked
/// iPhone it opens straight into the camera, without unlocking.
struct CameraControl: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(kind: "com.picolayer.Pico.camera") {
            ControlWidgetButton(action: CaptureIntent()) {
                Label("Pico Camera", systemImage: "camera")
            }
        }
        .displayName("Pico Camera")
        .description("Take a photo and show it to Pico.")
    }
}
