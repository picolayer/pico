// Settings → Contexts, as on the Mac: the time zone Pico tells times in, and keeping work and
// personal apart. Say what belongs to each context, and which tools and accounts it uses
// ("Notion through the ntn CLI"); Pico puts every ask in one and keeps to its tools.

import SwiftUI

struct ContextsView: View {
    @Environment(AppModel.self) private var model
    @State private var saved: [LifeContext]?
    @State private var contexts: [LifeContext] = []
    @State private var problem: String?
    @State private var saving = false

    var body: some View {
        Form {
            if let zone = model.settings?.timeZone {
                Section {
                    NavigationLink {
                        TimeZoneView()
                    } label: {
                        LabeledContent("Time Zone", value: zone.isEmpty ? String(localized: "This Mac's") : TimeZoneView.title(zone))
                    }
                    .accessibilityIdentifier("settings-time-zone")
                } footer: {
                    Text("Pico and its workers tell and read times on this clock. Following the Mac, it changes as you travel.")
                }
            }
            if let hold = model.settings?.hold {
                TakeBackSection(hold: hold)
            }
            if saved != nil {
                ForEach(contexts.indices, id: \.self) { i in
                    Section {
                        TextField("Name (work)", text: $contexts[i].name)
                            .font(.headline)
                            .textInputAutocapitalization(.never)
                            .accessibilityIdentifier("context-name-\(i)")
                        TextField("What belongs to it, and its tools and accounts", text: $contexts[i].about, axis: .vertical)
                            .lineLimit(2...8)
                        Button("Remove", role: .destructive) { contexts.remove(at: i) }
                    }
                }
                Section {
                    Button("Add a Context", systemImage: "plus") { contexts.append(LifeContext(name: "", about: "")) }
                } footer: {
                    Text("Pico puts every ask in one, and keeps to its tools and accounts.")
                }
            } else {
                ProgressView()
            }
            if let problem {
                Section { Text(problem).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Contexts")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .confirmationAction) {
                Button(saving ? "Saving…" : "Save") { save() }
                    .disabled(saving || saved == nil || contexts == saved || contexts.contains { $0.name.trimmingCharacters(in: .whitespaces).isEmpty })
            }
        }
        .task {
            do {
                let now = try await model.contexts()
                saved = now
                contexts = now
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func save() {
        Task {
            saving = true
            defer { saving = false }
            do {
                let now = try await model.save(contexts: contexts)
                saved = now
                contexts = now
                problem = nil
            } catch {
                problem = error.localizedDescription
            }
        }
    }
}

#Preview {
    NavigationStack { ContextsView() }
        .environment(AppModel.preview())
}

/// How long what you send or decide waits on top before it counts, to take back, and for what:
/// as on the Mac.
private struct TakeBackSection: View {
    @Environment(AppModel.self) private var model
    let hold: Hold

    var body: some View {
        Section {
            Picker("Wait", selection: Binding(get: { hold.secs }, set: { secs in change { $0.secs = secs } })) {
                Text("Off").tag(0)
                Text("3 s").tag(3)
                Text("5 s").tag(5)
                Text("10 s").tag(10)
                Text("30 s").tag(30)
            }
            .accessibilityIdentifier("hold-secs")
            ForEach(HoldKind.allCases) { kind in
                Toggle(kind.title, isOn: Binding(
                    get: { hold.kinds.contains(kind) },
                    set: { on in change { $0.kinds = on ? $0.kinds + [kind] : $0.kinds.filter { $0 != kind } } }
                ))
                .disabled(hold.secs == 0)
            }
        } header: {
            Text("Take back")
        } footer: {
            Text("What you send or decide waits before it counts, as a line where it was (or a chip in the prompt), so you can take it back.")
        }
    }

    private func change(_ edit: (inout Hold) -> Void) {
        var next = hold
        edit(&next)
        Task { await model.setHold(next) }
    }
}
