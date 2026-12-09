// Pico's Live Activity, in the Dynamic Island and on the Lock Screen (the app starts and updates it:
// `Pico/Model/Island.swift`). Compact: Pico in its pose on the left, a count on the right. Minimal
// (sharing the island with another app): Pico alone. Expanded and on the Lock Screen: Pico and a line.
// And Pico's controls, for Control Center, the Lock Screen and the Action button: Pico's camera
// and Ask Pico (`Pico/Shared/Intents.swift`).

import ActivityKit
import AppIntents
import SwiftUI
import WidgetKit

@main
struct PicoActivityBundle: WidgetBundle {
    var body: some Widget {
        PicoActivityWidget()
        PicoCameraControl()
        AskPicoControl()
    }
}

/// Pico's camera: a photo or video that goes to Pico, even from the lock screen.
struct PicoCameraControl: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(kind: "com.picolayer.Pico.camera") {
            ControlWidgetButton(action: PicoCaptureIntent()) {
                Label("Pico Camera", systemImage: "camera")
            }
        }
        .displayName("Pico Camera")
        .description("Take a photo or video and send it to Pico.")
    }
}

/// Pico, ready to ask.
struct AskPicoControl: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(kind: "com.picolayer.Pico.ask") {
            ControlWidgetButton(action: AskPicoIntent()) {
                Label("Ask Pico", systemImage: "text.bubble")
            }
        }
        .displayName("Ask Pico")
        .description("Open Pico ready to ask or tell it something.")
    }
}

struct PicoActivityWidget: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(for: PicoActivityAttributes.self) { context in
            IslandSummary(state: context.state.shown(stale: context.isStale))
                .padding(16)
                .activityBackgroundTint(.black.opacity(0.85))
                .activitySystemActionForegroundColor(.white)
        } dynamicIsland: { context in
            let state = context.state.shown(stale: context.isStale)
            return DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    PicoView(pose: state.pose, colour: state.colour, spin: state.spin)
                        .frame(width: 40, height: 40)
                }
                DynamicIslandExpandedRegion(.trailing) {
                    IslandCount(state: state).font(.title2)
                }
                DynamicIslandExpandedRegion(.bottom) {
                    Text(state.line)
                        .font(.headline)
                        .foregroundStyle(.white)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            } compactLeading: {
                PicoView(pose: state.pose, colour: state.colour, spin: state.spin)
                    .frame(width: 24, height: 24)
            } compactTrailing: {
                IslandCount(state: state)
            } minimal: {
                PicoView(pose: state.pose, colour: state.colour, spin: state.spin)
                    .frame(width: 22, height: 22)
            }
            .keylineTint(Color(hex: state.colour))
        }
    }
}
