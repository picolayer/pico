// Settings → Pico Camera: the modes you swipe between in Pico's camera (and slide between on
// the Camera Control). Ask attaches what you take to the prompt, for a note; the others send
// their prompt with it at once. Change one, put them in another order, delete one, or add your
// own with an icon and a prompt. They're kept on the Mac, so Pico can add one when you ask.

import SwiftUI

struct CameraModesView: View {
    @Environment(AppModel.self) private var model
    @State private var saved: [CameraMode]?
    @State private var modes: [CameraMode] = []
    @State private var editing: Editing?
    @State private var problem: String?
    @State private var saving = false

    /// A mode open in the editor: one of the list's, or a new one.
    struct Editing: Identifiable {
        let id = UUID()
        var index: Int?
        var mode: CameraMode
    }

    var body: some View {
        Form {
            Section {
                if saved != nil {
                    ForEach(modes.indices, id: \.self) { i in
                        Button { editing = Editing(index: i, mode: modes[i]) } label: { row(modes[i]) }
                            .buttonStyle(.plain)
                            .deleteDisabled(modes[i].id == CameraMode.ask.id)
                            .moveDisabled(modes[i].id == CameraMode.ask.id)
                            .accessibilityIdentifier("camera-mode-row-\(modes[i].id.isEmpty ? "new\(i)" : modes[i].id)")
                    }
                    .onDelete { modes.remove(atOffsets: $0) }
                    .onMove { from, to in
                        modes.move(fromOffsets: from, toOffset: max(to, 1))
                    }
                } else {
                    ProgressView()
                }
                if modes.count < CameraMode.max {
                    Button("Add a Mode", systemImage: "plus") {
                        editing = Editing(index: nil, mode: CameraMode(id: "", name: "", symbol: "sparkles"))
                    }
                    .accessibilityIdentifier("camera-mode-add")
                    .disabled(saved == nil)
                }
            } header: {
                Text("Modes")
            } footer: {
                Text("Swipe between them in Pico's camera, or slide on the Camera Control. Ask puts what you take in the prompt, for a note; the others send their prompt with it at once. You can also ask Pico: “add a camera mode that translates menus”.")
            }
            if let problem {
                Section { Text(problem).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Pico Camera")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                EditButton()
            }
            ToolbarItem(placement: .confirmationAction) {
                Button(saving ? "Saving…" : "Save") { save() }
                    .disabled(saving || saved == nil || modes == saved)
                    .accessibilityIdentifier("camera-modes-save")
            }
        }
        .sheet(item: $editing) { open in
            CameraModeEditor(mode: open.mode, isAsk: open.mode.id == CameraMode.ask.id) { edited in
                if let i = open.index { modes[i] = edited } else { modes.append(edited) }
            }
        }
        .task {
            await model.loadCameraModes()
            saved = model.cameraModes
            modes = model.cameraModes
        }
    }

    private func row(_ mode: CameraMode) -> some View {
        HStack(spacing: 12) {
            Image(systemName: CaptureView.symbol(mode.symbol))
                .font(.body.weight(.semibold))
                .frame(width: 28)
                .foregroundStyle(.ink)
            VStack(alignment: .leading, spacing: 2) {
                Text(mode.name).foregroundStyle(.ink)
                Text(mode.hint)
                    .font(.caption)
                    .foregroundStyle(.dim)
                    .lineLimit(2)
            }
            Spacer(minLength: 0)
        }
        .contentShape(.rect)
    }

    private func save() {
        Task {
            saving = true
            defer { saving = false }
            do {
                let now = try await model.save(cameraModes: modes)
                saved = now
                modes = now
                problem = nil
            } catch {
                problem = error.localizedDescription
            }
        }
    }
}

/// One mode: its name, its icon, and what's sent with what you take.
struct CameraModeEditor: View {
    @Environment(\.dismiss) private var dismiss
    @State var mode: CameraMode
    /// Ask: it has no prompt (what you take waits in the prompt for you).
    let isAsk: Bool
    let done: (CameraMode) -> Void

    /// Icons that suit a camera's modes; any SF Symbol's name works too.
    static let symbols = [
        "sparkles", "text.viewfinder", "magnifyingglass", "translate", "fork.knife", "leaf",
        "cart", "tag", "book", "doc.text", "list.bullet.rectangle", "calendar",
        "person.crop.square", "pawprint", "car", "house", "wrench.and.screwdriver", "pills",
        "tshirt", "gift", "wineglass", "dumbbell", "chart.bar", "lightbulb",
    ]

    private var ready: Bool {
        !mode.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && (isAsk || !mode.prompt.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
    }

    var body: some View {
        NavigationStack {
            Form {
                Section("Name") {
                    TextField("Menu", text: $mode.name)
                        .accessibilityIdentifier("camera-mode-name")
                        .onChange(of: mode.name) { _, name in
                            if name.count > CameraMode.longestName { mode.name = String(name.prefix(CameraMode.longestName)) }
                        }
                }
                if isAsk {
                    Section {
                        Text("Ask puts what you take in the prompt, for you to add a note.")
                            .foregroundStyle(.dim)
                    }
                } else {
                    Section {
                        TextField("Translate the menu in this photo into English", text: $mode.prompt, axis: .vertical)
                            .lineLimit(2...6)
                            .accessibilityIdentifier("camera-mode-prompt")
                            .onChange(of: mode.prompt) { _, prompt in
                                if prompt.count > CameraMode.longestPrompt { mode.prompt = String(prompt.prefix(CameraMode.longestPrompt)) }
                            }
                    } header: {
                        Text("Sent with what you take")
                    }
                }
                Section("Icon") {
                    LazyVGrid(columns: Array(repeating: GridItem(.flexible()), count: 6), spacing: 12) {
                        ForEach(Self.symbols, id: \.self) { symbol in
                            let on = mode.symbol == symbol
                            Button { mode.symbol = symbol } label: {
                                Image(systemName: symbol)
                                    .font(.title3)
                                    .frame(width: 40, height: 40)
                                    .foregroundStyle(on ? Color.canvas : Color.ink)
                                    .background(on ? AnyShapeStyle(.ink) : AnyShapeStyle(.clear), in: .rect(cornerRadius: 10))
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel(symbol)
                            .accessibilityAddTraits(on ? .isSelected : [])
                        }
                    }
                    .padding(.vertical, 4)
                    TextField("Or any SF Symbol's name", text: $mode.symbol)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .font(.callout.monospaced())
                }
            }
            .navigationTitle(isAsk ? "Ask" : (mode.id.isEmpty ? "New Mode" : mode.name))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", role: .cancel) { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") {
                        var kept = mode
                        kept.name = kept.name.trimmingCharacters(in: .whitespacesAndNewlines)
                        kept.prompt = isAsk ? "" : kept.prompt.trimmingCharacters(in: .whitespacesAndNewlines)
                        kept.symbol = kept.symbol.trimmingCharacters(in: .whitespacesAndNewlines)
                        done(kept)
                        dismiss()
                    }
                    .disabled(!ready)
                    .accessibilityIdentifier("camera-mode-done")
                }
            }
        }
    }
}

#Preview {
    NavigationStack { CameraModesView() }
        .environment(AppModel.preview())
}
