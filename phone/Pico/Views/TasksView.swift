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
                    Spacer(minLength: 0)
                    DevId(id: "t\(task.taskId)")
                    Text(task.lastActivityAt, format: .relative(presentation: .named))
                        .font(.caption)
                        .foregroundStyle(.dim)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

/// One task, found by its number in what the Mac sent last.
struct TaskDetailView: View {
    @Environment(AppModel.self) private var model
    let id: Int

    var body: some View {
        if let task = model.brief.flatMap({ $0.inProgress + $0.blocked + $0.done }).flatMap({ $0.first { $0.taskId == id } }) {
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
            }
            .padding(.horizontal, 20)
            .padding(.top, 4)
            .padding(.bottom, 24)
            .frame(maxWidth: 700, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .background(.canvas)
        .navigationBarTitleDisplayMode(.inline)
    }
}

#Preview {
    NavigationStack {
        TasksView()
    }
    .environment(AppModel.preview())
}
