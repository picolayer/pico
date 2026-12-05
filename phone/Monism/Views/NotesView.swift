// Your notes: ideas, plans and to-dos you told monism, kept on your Mac. To-dos first (a box to
// check off), then ideas, then the rest, then what's finished. Each opens in full: your words and
// monism's apart, each with when.

import SwiftUI

struct NotesView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Group {
            if let brief = model.brief {
                List {
                    section(brief.notes.filter { $0.isOpen && $0.kind == .todo }, "To Do")
                    section(brief.notes.filter { $0.isOpen && $0.kind == .idea }, "Ideas")
                    section(brief.notes.filter { $0.isOpen && $0.kind == .note }, "Notes")
                    section(brief.notes.filter { !$0.isOpen }, "Finished")
                }
                .monismList()
                .overlay {
                    if brief.notes.isEmpty {
                        Text("Tell monism an idea, a plan or something to do (“remind me to get groceries tonight”) and it keeps it here, in your words.")
                            .font(.subheadline)
                            .foregroundStyle(.muted)
                            .multilineTextAlignment(.center)
                            .padding(40)
                    }
                }
                .refreshable { await model.refresh() }
            } else {
                ConnectingView()
            }
        }
    }

    @ViewBuilder
    private func section(_ notes: [Note], _ title: LocalizedStringKey) -> some View {
        if !notes.isEmpty {
            Section {
                ForEach(notes) { note in
                    NavigationLink(value: Route.note(note.id)) {
                        NoteRow(note: note)
                    }
                    .monismRow()
                    .swipeActions(edge: .leading) {
                        if note.kind == .todo {
                            Button(note.isOpen ? "Done" : "Reopen", systemImage: note.isOpen ? "checkmark" : "arrow.uturn.backward") {
                                Task { await model.setStatus(note, note.isOpen ? .done : .open) }
                            }
                            .tint(.ink)
                        }
                    }
                }
            } header: {
                GroupHeader(title: title, count: notes.count)
            }
        }
    }
}

private struct NoteRow: View {
    @Environment(AppModel.self) private var model
    let note: Note

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            if note.kind == .todo {
                Button {
                    Task { await model.setStatus(note, note.status == .done ? .open : .done) }
                } label: {
                    Image(systemName: note.status == .done ? "checkmark.square" : "square")
                        .foregroundStyle(note.status == .done ? .muted : .ink)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(note.status == .done ? "Put it back on the list" : "Check it off")
            } else {
                Image(systemName: note.kind == .idea ? "lightbulb" : "note.text")
                    .foregroundStyle(.dim)
            }
            VStack(alignment: .leading, spacing: 5) {
                Text(note.title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(note.isOpen ? .ink : .muted)
                    .strikethrough(!note.isOpen, color: .dim)
                    .lineLimit(2)
                if let last = note.lastSaid, let line = note.lastLine, line != note.title {
                    Text("\(last.by == .user ? String(localized: "You") : "monism"): \(line)")
                        .font(.subheadline)
                        .foregroundStyle(.muted)
                        .lineLimit(2)
                }
                HStack(spacing: 8) {
                    if let project = note.project {
                        ProjectChip(name: project)
                    }
                    Spacer(minLength: 0)
                    NoteWhen(note: note)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

/// What's next for a note: its reminder, else its deadline, else when it last changed.
private struct NoteWhen: View {
    let note: Note

    var body: some View {
        Group {
            if note.isOpen, let at = note.remindAt {
                Label { Text(at, format: .relative(presentation: .named)) } icon: { Image(systemName: "bell") }
            } else if note.isOpen, let due = note.dueAt {
                Label { Text("due \(due, format: .relative(presentation: .named))") } icon: { Image(systemName: "calendar") }
            } else {
                Text(note.updatedAt, format: .relative(presentation: .named))
            }
        }
        .font(.caption)
        .foregroundStyle(.dim)
        .labelStyle(.titleAndIcon)
    }
}

/// One note in full, found by its number in what the Mac sent last.
struct NoteDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let id: Int
    @State private var adding = ""
    @State private var remindOpen = false
    @State private var deleteOpen = false
    @FocusState private var typing: Bool

    var body: some View {
        if let note = model.brief?.notes.first(where: { $0.id == id }) {
            content(note)
        } else {
            ContentUnavailableView("Gone", systemImage: "note.text", description: Text("This note was deleted."))
        }
    }

    private func content(_ note: Note) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                VStack(alignment: .leading, spacing: 10) {
                    Text(standing(note))
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(.muted)
                    Text(note.title)
                        .font(.title3.weight(.bold))
                        .foregroundStyle(.ink)
                        .fixedSize(horizontal: false, vertical: true)
                    if let project = note.project {
                        ProjectChip(name: project)
                    }
                }
                VStack(alignment: .leading, spacing: 14) {
                    ForEach(Array(note.entries.enumerated()), id: \.offset) { _, entry in
                        EntryView(entry: entry)
                    }
                }
                HStack(spacing: 8) {
                    TextField("Add to it, in your words…", text: $adding, axis: .vertical)
                        .focused($typing)
                        .lineLimit(1...5)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 10)
                        .background(.raised, in: .rect(cornerRadius: 14))
                    Button {
                        let text = adding
                        Task {
                            if await model.add(to: note, text) { adding = "" }
                        }
                    } label: {
                        Image(systemName: "arrow.up")
                            .font(.body.weight(.semibold))
                            .frame(width: 22, height: 22)
                    }
                    .buttonStyle(.glassProminent)
                    .buttonBorderShape(.circle)
                    .disabled(adding.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    .accessibilityLabel("Add")
                }
            }
            .padding(.horizontal, 20)
            .padding(.top, 4)
            .padding(.bottom, 24)
            .frame(maxWidth: 700, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .background(.canvas)
        .scrollDismissesKeyboard(.interactively)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Menu("More", systemImage: "ellipsis") {
                    if note.isOpen {
                        Button("Not Needed", systemImage: "xmark.circle") {
                            Task { await model.setStatus(note, .dropped) }
                        }
                        if note.remindAt != nil {
                            Button("No Reminder", systemImage: "bell.slash") {
                                Task { await model.remind(note, at: nil) }
                            }
                        }
                    }
                    Button("Delete", systemImage: "trash", role: .destructive) { deleteOpen = true }
                }
            }
            if note.isOpen {
                ToolbarItem(placement: .bottomBar) {
                    Button { remindOpen = true } label: {
                        Label(note.remindAt == nil ? "Remind Me" : "Change Reminder", systemImage: "bell").labelStyle(.titleAndIcon)
                    }
                }
                ToolbarSpacer(.flexible, placement: .bottomBar)
                ToolbarItem(placement: .bottomBar) {
                    Button {
                        Task { await model.setStatus(note, .done) }
                    } label: {
                        Label("Done", systemImage: "checkmark").labelStyle(.titleAndIcon)
                    }
                }
            } else {
                ToolbarSpacer(.flexible, placement: .bottomBar)
                ToolbarItem(placement: .bottomBar) {
                    Button {
                        Task { await model.setStatus(note, .open) }
                    } label: {
                        Label("Back on the List", systemImage: "arrow.uturn.backward").labelStyle(.titleAndIcon)
                    }
                }
            }
        }
        .confirmationDialog("Remind me", isPresented: $remindOpen, titleVisibility: .visible) {
            ForEach(LaterTime.choices()) { time in
                Button(time.label) {
                    Task { await model.remind(note, at: time.at) }
                }
            }
        }
        .confirmationDialog("Delete this note?", isPresented: $deleteOpen, titleVisibility: .visible) {
            Button("Delete", role: .destructive) {
                Task {
                    await model.delete(note)
                    dismiss()
                }
            }
        } message: {
            Text("It's gone from your Mac too, with everything in it.")
        }
    }

    private func standing(_ note: Note) -> String {
        let kind = switch note.kind {
        case .todo: String(localized: "To-do")
        case .idea: String(localized: "Idea")
        case .note: String(localized: "Note")
        }
        switch note.status {
        case .done: return "\(kind) · \(String(localized: "done"))"
        case .dropped: return "\(kind) · \(String(localized: "not needed"))"
        case .open:
            guard let at = note.remindAt else { return kind }
            return "\(kind) · \(String(localized: "reminds you")) \(at.formatted(.relative(presentation: .named)))"
        }
    }
}

/// One entry: yours in your words on a raised ground, monism's in markdown, events as a line.
private struct EntryView: View {
    let entry: NoteEntry

    private var who: String { entry.by == .user ? String(localized: "You") : "monism" }

    var body: some View {
        if entry.kind == .event {
            HStack(spacing: 6) {
                Text("\(who): \(entry.text)")
                Spacer(minLength: 0)
                Text(entry.at, format: .relative(presentation: .named))
            }
            .font(.footnote)
            .foregroundStyle(.dim)
        } else {
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 6) {
                    Text(who)
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(entry.by == .user ? .ink : .muted)
                    if entry.kind == .found {
                        Text("found").font(.footnote).foregroundStyle(.dim)
                    }
                    if let via = entry.via {
                        Text("via \(via)").font(.footnote).foregroundStyle(.dim)
                    }
                    Spacer(minLength: 0)
                    Text(entry.at, format: .relative(presentation: .named))
                        .font(.caption)
                        .foregroundStyle(.dim)
                }
                if entry.by == .user {
                    Text(entry.text)
                        .foregroundStyle(.ink)
                        .textSelection(.enabled)
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(.raised, in: .rect(cornerRadius: 12))
                } else {
                    MarkdownView(entry.text).foregroundStyle(.ink)
                }
                ForEach(entry.links, id: \.self) { link in
                    if let url = URL(string: link) {
                        Link(destination: url) {
                            Label(url.host() ?? link, systemImage: "link")
                        }
                        .font(.footnote)
                    }
                }
            }
            .accessibilityElement(children: .combine)
        }
    }
}

#Preview {
    NavigationStack {
        NotesView()
    }
    .environment(AppModel.preview())
}
