// The work: what's going on now, what's stuck, and what finished.

import SwiftUI

struct TasksView: View {
    @Environment(AppModel.self) private var model
    @State private var stopping = false

    var body: some View {
        Group {
            if let brief = model.brief {
                List {
                    section(brief.inProgress) {
                        HStack {
                            GroupHeader(title: "Working", count: brief.inProgress.count, color: .accentMark)
                            Spacer()
                            Button("Stop All", role: .destructive) { stopping = true }
                                .font(.footnote.weight(.semibold))
                                .foregroundStyle(.red)
                                .textCase(nil)
                        }
                    }
                    section(brief.blocked) {
                        GroupHeader(title: "Blocked", count: brief.blocked.count, color: .red)
                    }
                    section(Array(brief.done.prefix(30))) {
                        GroupHeader(title: "Done")
                    }
                }
                .picoList()
                .overlay {
                    if brief.inProgress.isEmpty, brief.blocked.isEmpty, brief.done.isEmpty {
                        Text("When Pico hands something off, it shows here as it goes.")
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
        .confirmationDialog("Stop all work now?", isPresented: $stopping, titleVisibility: .visible) {
            Button("Stop All Work", role: .destructive) {
                Task { await model.stopAll() }
            }
        } message: {
            Text("Every task stops at once, on your Mac too.")
        }
    }

    @ViewBuilder
    private func section(_ tasks: [TaskLine], @ViewBuilder header: () -> some View) -> some View {
        if !tasks.isEmpty {
            Section {
                ForEach(tasks) { task in
                    NavigationLink(value: Route.task(task.taskId)) {
                        TaskRow(task: task)
                    }
                    .picoRow()
                }
            } header: {
                header()
            }
        }
    }
}

private struct TaskRow: View {
    let task: TaskLine

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            StatusMark(status: task.status)
            VStack(alignment: .leading, spacing: 5) {
                Text(task.title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                if let line = task.blocker ?? task.summary {
                    Text(line)
                        .font(.subheadline)
                        .foregroundStyle(task.status == .blocked ? Color.red : .muted)
                        .lineLimit(2)
                }
                HStack(spacing: 8) {
                    ProjectChip(name: basename(task.repo))
                    if let branch = task.branch {
                        Text(branch)
                            .font(.caption.monospaced())
                            .foregroundStyle(.dim)
                            .lineLimit(1)
                            .truncationMode(.middle)
                    }
                    Spacer(minLength: 0)
                    DevId(id: "t\(task.taskId)")
                    // At work: how long it's been at it. Otherwise: when it last did something.
                    if let started = task.startedAt, task.status == .running || task.status == .starting {
                        Text("for \(Duration.seconds(max(60, Date.now.timeIntervalSince(started))).formatted(.units(allowed: [.hours, .minutes], width: .narrow)))")
                            .font(.caption)
                            .foregroundStyle(.dim)
                    } else {
                        Text(task.lastActivityAt, format: .relative(presentation: .named))
                            .font(.caption)
                            .foregroundStyle(.dim)
                    }
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

extension Brief {
    /// Every task it lists: working, blocked, done.
    var tasks: [TaskLine] { inProgress + blocked + done }

    func task(_ id: Int) -> TaskLine? { tasks.first { $0.taskId == id } }

    /// The thread `task` is in: the work in its situation (one started from another's card, a
    /// follow-up), oldest first. Just it, when it's on its own.
    func thread(of task: TaskLine) -> [TaskLine] {
        guard let situation = task.situationId else { return [task] }
        return tasks.filter { $0.situationId == situation }.sorted { $0.taskId < $1.taskId }
    }
}

/// A task named in what Pico says (`t24`), or a chip of the work a request started: how it's
/// going, and the thread it's part of, without leaving what you were reading (the Mac's
/// popover). Open it for all of it.
struct TaskPeek: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let id: Int
    /// Open task `id` in full (this one, or one in its thread).
    let open: (Int) -> Void

    var body: some View {
        NavigationStack {
            Group {
                if let brief = model.brief, let task = brief.task(id) {
                    content(task, thread: brief.thread(of: task))
                } else {
                    ContentUnavailableView("Gone", systemImage: "checklist", description: Text("This task isn't on your Mac's list any more."))
                }
            }
            .background(.canvas)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Close", systemImage: "xmark") { dismiss() }
                }
                if model.brief?.task(id) != nil {
                    ToolbarItem(placement: .confirmationAction) {
                        Button("Open") { show(id) }
                    }
                }
            }
        }
        .presentationDetents([.medium, .large])
    }

    private func content(_ task: TaskLine, thread: [TaskLine]) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 6) {
                    Text(task.title)
                        .font(.headline)
                        .foregroundStyle(.ink)
                        .fixedSize(horizontal: false, vertical: true)
                    HStack(spacing: 6) {
                        StatusMark(status: task.status)
                        Text("\(task.status.label) · \(task.lastActivityAt, format: .relative(presentation: .named))")
                            .foregroundStyle(.muted)
                        Spacer(minLength: 0)
                        DevId(id: "t\(task.taskId)")
                    }
                    .font(.footnote)
                }
                if let summary = task.summary {
                    Text(summary).font(.subheadline).foregroundStyle(.muted)
                }
                if let blocker = task.blocker {
                    Text(blocker).font(.subheadline).foregroundStyle(.red)
                }
                if thread.count > 1 {
                    DetailSection(title: "Thread") {
                        ThreadList(thread: thread, current: task.taskId) { show($0) }
                    }
                }
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func show(_ task: Int) {
        dismiss()
        open(task)
    }
}

/// The tasks in a thread, oldest first, each opening; the one you're on is marked.
private struct ThreadList: View {
    let thread: [TaskLine]
    let current: Int
    let open: (Int) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            ForEach(thread) { task in
                if task.taskId == current {
                    row(task, here: true)
                        .accessibilityElement(children: .combine)
                        .accessibilityLabel("\(task.title), \(task.status.label), this one")
                } else {
                    Button { open(task.taskId) } label: { row(task, here: false) }
                        .buttonStyle(.plain)
                        .accessibilityLabel("\(task.title), \(task.status.label)")
                }
            }
        }
    }

    private func row(_ task: TaskLine, here: Bool) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            StatusMark(status: task.status)
            Text(task.title)
                .fontWeight(here ? .semibold : .regular)
                .foregroundStyle(here ? AnyShapeStyle(.ink) : AnyShapeStyle(.muted))
                .lineLimit(2)
                .multilineTextAlignment(.leading)
            Spacer(minLength: 0)
            if !here {
                Image(systemName: "chevron.right").font(.caption2.weight(.semibold)).foregroundStyle(.dim)
            }
        }
        .font(.subheadline)
        .padding(.vertical, 6)
        .contentShape(.rect)
    }
}

/// One task, found by its number in what the Mac sent last.
struct TaskDetailView: View {
    @Environment(AppModel.self) private var model
    let id: Int
    @State private var path: Int?

    var body: some View {
        if let task = model.brief?.task(id) {
            content(task)
        } else {
            ContentUnavailableView("Gone", systemImage: "checklist", description: Text("This task isn't on your Mac's list any more."))
        }
    }

    private func content(_ task: TaskLine) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                VStack(alignment: .leading, spacing: 10) {
                    HStack(spacing: 6) {
                        StatusMark(status: task.status)
                        Text(task.status.label)
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(.muted)
                    }
                    Text(task.title)
                        .font(.title3.weight(.bold))
                        .foregroundStyle(.ink)
                        .fixedSize(horizontal: false, vertical: true)
                    HStack(spacing: 8) {
                        ProjectChip(name: basename(task.repo))
                        Text(task.lastActivityAt, format: .relative(presentation: .named))
                            .font(.caption)
                            .foregroundStyle(.dim)
                        Spacer(minLength: 0)
                        DevId(id: "t\(task.taskId)")
                    }
                }
                if let summary = task.summary {
                    DetailSection(title: "Latest") {
                        MarkdownView(summary).foregroundStyle(.ink)
                    }
                }
                if let blocker = task.blocker {
                    DetailSection(title: "Blocked by") {
                        Text(blocker).foregroundStyle(.red)
                    }
                }
                if let proof = task.proof {
                    DetailSection(title: "Proof") {
                        if let url = URL(string: proof), url.scheme?.hasPrefix("http") == true {
                            Link(destination: url) {
                                Label(url.host() ?? proof, systemImage: "checkmark.seal")
                            }
                        } else {
                            Text(proof).foregroundStyle(.ink)
                        }
                    }
                } else if task.status == .done, task.unverified {
                    Label("Said it's done, without proof", systemImage: "exclamationmark.triangle")
                        .font(.subheadline)
                        .foregroundStyle(.amber)
                } else if task.status == .done {
                    Label("No proof given", systemImage: "questionmark.circle")
                        .font(.subheadline)
                        .foregroundStyle(.muted)
                }
                if let thread = model.brief?.thread(of: task), thread.count > 1 {
                    DetailSection(title: "Thread") {
                        ThreadList(thread: thread, current: task.taskId) { path = $0 }
                    }
                }
            }
            .padding(.horizontal, 20)
            .padding(.top, 4)
            .padding(.bottom, 24)
            .frame(maxWidth: 700, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .background(.canvas)
        .navigationBarTitleDisplayMode(.inline)
        .navigationDestination(item: $path) { TaskDetailView(id: $0) }
    }
}

#Preview {
    NavigationStack {
        TasksView()
    }
    .environment(AppModel.preview())
}
