// Pico's Live Activity, in the Dynamic Island and on the Lock Screen (the app starts and updates it:
// `Pico/Model/Island.swift`). Compact: Pico in its pose on the left, a count on the right. Minimal
// (sharing the island with another app): Pico alone. Expanded and on the Lock Screen: Pico and a line.

import ActivityKit
import SwiftUI
import WidgetKit

@main
struct PicoActivityBundle: WidgetBundle {
    var body: some Widget {
        PicoActivityWidget()
    }
}

struct PicoActivityWidget: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(for: PicoActivityAttributes.self) { context in
            IslandSummary(state: context.state)
                .padding(16)
                .activityBackgroundTint(.black.opacity(0.85))
                .activitySystemActionForegroundColor(.white)
        } dynamicIsland: { context in
            let state = context.state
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
