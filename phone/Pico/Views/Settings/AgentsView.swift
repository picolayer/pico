// Settings → Agents, as on the Mac: what happens to work when an agent runs out of usage. It
// waits instead of failing; when usage is back it resumes on its own, most important first, or,
// with that off, waits for you to resume it from its card.

import SwiftUI

struct AgentsView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Form {
            if let on = model.settings?.autoResume {
                Section {
                    Toggle("Resume on Its Own", isOn: Binding(get: { on }, set: { new in Task { await model.setAutoResume(new) } }))
                        .accessibilityIdentifier("auto-resume")
                } header: {
                    Text("When Usage Runs Out")
                } footer: {
                    Text("Work on an agent that's out of usage waits instead of failing. When usage is back, it carries on by itself, most important first. Off, it waits for you to resume it, from its card.")
                }
            } else {
                Section {
                    Text("Your Mac's Pico always resumes work when usage is back; update it to choose.")
                        .foregroundStyle(.secondary)
                }
            }
        }
        .navigationTitle("Agents")
        .navigationBarTitleDisplayMode(.inline)
    }
}
