// Settings → Projects, as on the Mac: how work in each project gets its own git worktree (a
// script that readies it, files to copy from your checkout, or none at all), and the worktrees
// there are on disk. Opening one is the Mac's (its folder, in your editor).

import SwiftUI

struct ProjectsView: View {
    @Environment(AppModel.self) private var model
    /// Each project's setup as you're editing it; saved with its Save.
    @State private var drafts: [ProjectSetup] = []
    /// The one saved last, to say so.
    @State private var saved: String?
    @State private var adding = ""
    /// The worktree whose removal waits for a second tap (it has work not committed).
    @State private var confirming: Int?

    var body: some View {
        Form {
            if model.settings?.projectLooks != nil, !named.isEmpty {
                Section {
                    ForEach(named, id: \.self) { p in
                        NavigationLink {
                            ProjectLookView(project: p)
                        } label: {
                            LabeledContent {
                                ProjectChip(name: p)
                            } label: {
                                Text(verbatim: p)
                            }
                        }
                        .accessibilityIdentifier("project-look-\(p)")
                    }
                } header: {
                    Text("Colour and Icon")
                } footer: {
                    Text("How each project shows on its cards and in the inbox's groups and filters, on your Mac too.")
                }
            }
            if model.settings?.projectSetups != nil {
                Section {
                    HStack {
                        TextField("A project", text: $adding)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .submitLabel(.done)
                            .onSubmit { add(adding) }
                            .accessibilityIdentifier("setup-project")
                        if !suggestions.isEmpty {
                            Menu {
                                ForEach(suggestions, id: \.self) { p in Button(p) { add(p) } }
                            } label: {
                                Image(systemName: "chevron.up.chevron.down")
                            }
                            .accessibilityLabel(Text("Projects"))
                        }
                    }
                    Button("Set Up a Project") { add(adding) }
                        .disabled(adding.trimmingCharacters(in: .whitespaces).isEmpty)
                } header: {
                    Text("Worktrees")
                } footer: {
                    Text("Work in a git repo runs in a worktree of its own, on its own branch (pico/t84-…), so it can't collide with other work or with yours; the worker may change files only there. A project's setup readies each new one before its worker starts.")
                }
                ForEach($drafts, id: \.project) { $d in
                    SetupSection(setup: $d, saved: saved == d.project) {
                        let setup = d
                        Task { if await model.setProjectSetup(setup) { saved = setup.project } }
                    } remove: {
                        let project = d.project
                        drafts.removeAll { $0.project == project }
                        Task { await model.removeProjectSetup(project) }
                    }
                }
            } else {
                Section {
                    Text("Your Mac's Pico doesn't make worktrees yet; update it to set them up.")
                        .foregroundStyle(.secondary)
                }
            }
            if let worktrees = model.worktrees {
                Section {
                    ForEach(worktrees) { w in
                        HStack(alignment: .firstTextBaseline) {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(verbatim: "t\(w.taskId) \(w.title)")
                                Text(verbatim: "\(w.project) · \(Self.progress(w))")
                                    .font(.footnote)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer(minLength: 8)
                            Button(Self.removeLabel(w, confirming: confirming == w.taskId), role: confirming == w.taskId ? .destructive : nil) {
                                remove(w)
                            }
                            .buttonStyle(.borderless)
                            .disabled(w.status.isOpen)
                            .accessibilityHint(w.status.isOpen ? Text("Its work is still going") : Text(verbatim: ""))
                            .accessibilityIdentifier("remove-worktree-\(w.taskId)")
                        }
                    }
                    if worktrees.isEmpty {
                        Text("None yet: they're made as work starts.")
                            .foregroundStyle(.secondary)
                    }
                } header: {
                    Text("On Disk")
                } footer: {
                    Text("Worktrees of finished work go on their own once nothing in them is left to keep. One with work not committed never does.")
                }
            }
        }
        .navigationTitle("Projects")
        .navigationBarTitleDisplayMode(.inline)
        .onAppear { drafts = model.settings?.projectSetups ?? [] }
        .onChange(of: model.settings?.projectSetups) { _, now in drafts = now ?? [] }
        .task { await model.loadWorktrees() }
    }

    /// Every project there's a card or a look for, A to Z.
    private var named: [String] {
        Array(Set(model.projects + (model.settings?.projectLooks ?? []).map(\.project)))
            .sorted { $0.localizedCompare($1) == .orderedAscending }
    }

    /// Projects there are, not set up yet.
    private var suggestions: [String] {
        model.projects
            .filter { p in !drafts.contains { $0.project.caseInsensitiveCompare(p) == .orderedSame } }
            .sorted { $0.localizedCompare($1) == .orderedAscending }
    }

    private func add(_ name: String) {
        let project = name.trimmingCharacters(in: .whitespaces)
        adding = ""
        guard !project.isEmpty, !drafts.contains(where: { $0.project.caseInsensitiveCompare(project) == .orderedSame }) else { return }
        drafts.append(ProjectSetup(project: project))
    }

    private func remove(_ w: WorktreeInfo) {
        if w.uncommitted > 0 && confirming != w.taskId {
            confirming = w.taskId
            return
        }
        confirming = nil
        Task { await model.removeWorktree(w, force: w.uncommitted > 0) }
    }

    /// Remove, or, waiting for the second tap, what it loses.
    static func removeLabel(_ w: WorktreeInfo, confirming: Bool) -> String {
        confirming ? String(localized: "Remove, losing \(plural(w.uncommitted, "file"))") : String(localized: "Remove")
    }

    /// How far a worktree has come, in a line.
    static func progress(_ w: WorktreeInfo) -> String {
        var parts = [w.worktree.branch]
        if !w.exists {
            parts.append(String(localized: "made again when its work continues"))
        } else {
            parts.append(w.ahead > 0
                ? String(localized: "\(plural(w.ahead, "commit")) ahead of \(w.worktree.base)")
                : String(localized: "nothing beyond \(w.worktree.base)"))
            if w.uncommitted > 0 { parts.append(String(localized: "\(plural(w.uncommitted, "file")) not committed")) }
        }
        return parts.joined(separator: " · ")
    }

    private static func plural(_ n: Int, _ one: String) -> String {
        "\(n) \(n == 1 ? one : one + "s")"
    }
}

/// One project's setup: worktrees or not, the files to copy, the script that readies each.
private struct SetupSection: View {
    @Binding var setup: ProjectSetup
    let saved: Bool
    let save: () -> Void
    let remove: () -> Void

    var body: some View {
        Section {
            Toggle(isOn: $setup.worktrees) {
                Text("Worktrees")
                Text(setup.worktrees ? "A worktree for each piece of work" : "Work runs in your checkout")
            }
            .accessibilityIdentifier("worktrees-\(setup.project)")
            if setup.worktrees {
                NavigationLink {
                    NamesView(
                        title: String(localized: "Copy from Your Checkout"),
                        add: ".env",
                        names: setup.copy,
                        options: [".env", ".env.local", ".envrc"]
                    ) { copy in setup.copy = copy }
                } label: {
                    LabeledContent("Copy from Your Checkout", value: setup.copy.isEmpty ? String(localized: "None") : setup.copy.formatted(.list(type: .and, width: .narrow)))
                }
                .accessibilityIdentifier("copy-\(setup.project)")
                VStack(alignment: .leading, spacing: 6) {
                    Text("Setup Script")
                    TextField("bun install", text: $setup.script, axis: .vertical)
                        .font(.footnote.monospaced())
                        .lineLimit(3...10)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .accessibilityLabel(Text("Setup script for \(setup.project)"))
                        .accessibilityIdentifier("script-\(setup.project)")
                }
                Picker(selection: $setup.landing) {
                    ForEach(Landing.allCases, id: \.self) { l in Text(l.label).tag(l) }
                } label: {
                    Text("When Work Is Done")
                    Text(setup.landing.detail)
                }
                .accessibilityIdentifier("landing-\(setup.project)")
            }
            HStack {
                Button(saved ? "Saved" : "Save", action: save)
                    .buttonStyle(.borderless)
                    .accessibilityIdentifier("save-\(setup.project)")
                Spacer()
                Button("Remove", role: .destructive, action: remove)
                    .buttonStyle(.borderless)
            }
        } header: {
            Text(verbatim: setup.project)
        } footer: {
            if setup.worktrees {
                Text("Runs in the new worktree with $PICO_REPO (your checkout), $PICO_WORKTREE and $PICO_BRANCH set.")
            }
        }
    }
}

#Preview {
    NavigationStack { ProjectsView() }
        .environment(AppModel.preview())
}

/// One project's colour and icon: each kept as soon as it's picked, on the Mac too.
struct ProjectLookView: View {
    @Environment(AppModel.self) private var model
    let project: String
    private var looks = ProjectLooks.shared

    init(project: String) {
        self.project = project
    }

    var body: some View {
        let look = looks.look(project)
        Form {
            Section {
                HStack {
                    Spacer()
                    ProjectChip(name: project)
                    Spacer()
                }
            }
            Section("Colour") {
                LazyVGrid(columns: Array(repeating: GridItem(.flexible()), count: 5), spacing: 12) {
                    ForEach(ProjectLooks.colors, id: \.value) { c in
                        let on = look?.color == c.value
                        Button {
                            Task { await model.setProjectLook(project, color: on ? "" : c.value) }
                        } label: {
                            Circle()
                                .fill(Color(uiColor: UIColor(hex: c.hex)))
                                .frame(width: 34, height: 34)
                                .overlay {
                                    if on { Image(systemName: "checkmark").font(.footnote.weight(.bold)).foregroundStyle(.white) }
                                }
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text(c.title))
                        .accessibilityAddTraits(on ? .isSelected : [])
                        .accessibilityIdentifier("look-color-\(c.value)")
                    }
                }
                .padding(.vertical, 4)
            }
            Section("Icon") {
                LazyVGrid(columns: Array(repeating: GridItem(.flexible()), count: 5), spacing: 8) {
                    ForEach(ProjectLooks.icons, id: \.value) { i in
                        let on = look?.icon == i.value
                        Button {
                            Task { await model.setProjectLook(project, icon: on ? "" : i.value) }
                        } label: {
                            Image(systemName: i.symbol)
                                .font(.title3)
                                .foregroundStyle(on ? ProjectChip.color(project) : .secondary)
                                .frame(width: 44, height: 44)
                                .background(on ? Color.secondary.opacity(0.15) : .clear, in: .rect(cornerRadius: 10))
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text(i.title))
                        .accessibilityAddTraits(on ? .isSelected : [])
                        .accessibilityIdentifier("look-icon-\(i.value)")
                    }
                }
                .padding(.vertical, 4)
            }
            if look != nil {
                Section {
                    Button("Back to Its Own") {
                        Task { await model.setProjectLook(project, color: "", icon: "") }
                    }
                }
            }
        }
        .navigationTitle(Text(verbatim: project))
        .navigationBarTitleDisplayMode(.inline)
    }
}
