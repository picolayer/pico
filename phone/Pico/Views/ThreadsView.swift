// The Now and Threads layout (Settings → Appearance → Layout): Now is the inbox, with a line for
// the work going on over it; Threads lists every thread of work, from what started it (you
// asking, a Slack message) to how it ended, and each opens whole. A card's page shows what came
// before it in its thread, in either layout.

import SwiftUI

// MARK: Now

/// The inbox, with how much work is going on over it: a tap shows that work's threads.
struct NowView: View {
    @Environment(AppModel.self) private var model
    /// Show the threads with work going on.
    let showWorking: () -> Void
    @State private var stopping = false

    var body: some View {
        CardsView()
            .safeAreaInset(edge: .top, spacing: 0) {
                if let brief = model.brief, !brief.inProgress.isEmpty || !brief.blocked.isEmpty {
                    WorkingStrip(working: brief.inProgress.count, blocked: brief.blocked.count, open: showWorking) { stopping = true }
                }
            }
            .stopsAllWork($stopping)
    }
}

/// "3 working · 1 blocked", a thin line over the inbox: a tap shows the work, its menu stops it all.
private struct WorkingStrip: View {
    let working: Int
    let blocked: Int
    let open: () -> Void
    let stop: () -> Void

    var body: some View {
        HStack(spacing: 10) {
            Button(action: open) {
                HStack(spacing: 8) {
                    Image(systemName: "circle.fill")
                        .font(.system(size: 7))
                        .foregroundStyle(Color.accentMark)
                        .symbolEffect(.pulse, options: .repeating, isActive: working > 0)
                        .accessibilityHidden(true)
                    Text("\(working) working")
                        .foregroundStyle(.muted)
                    if blocked > 0 {
                        Text(verbatim: "·").foregroundStyle(.dim).accessibilityHidden(true)
                        Text("\(blocked) blocked").foregroundStyle(.red)
                    }
                    Spacer(minLength: 0)
                }
                .font(.footnote.weight(.medium))
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityElement(children: .combine)
            .accessibilityHint("Shows the threads with work going on")
            .accessibilityIdentifier("working-strip")
            Menu {
                Button("Show the Work", systemImage: "bubble.left.and.text.bubble.right", action: open)
                Button("Stop All Work", systemImage: "stop.circle", role: .destructive, action: stop)
            } label: {
                Image(systemName: "ellipsis")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(.dim)
                    .frame(width: 28, height: 22)
                    .contentShape(.rect)
            }
            .accessibilityLabel("Work")
            .accessibilityIdentifier("working-menu")
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 8)
        .background(.canvas)
        .overlay(alignment: .bottom) { Rectangle().fill(.hairline).frame(height: 1) }
    }
}

extension View {
    /// Asks before stopping every task at once (Tasks → Stop All, Now's work line, Threads → Working).
    func stopsAllWork(_ asking: Binding<Bool>) -> some View {
        modifier(StopsAllWork(asking: asking))
    }
}

private struct StopsAllWork: ViewModifier {
    @Environment(AppModel.self) private var model
    @Binding var asking: Bool

    func body(content: Content) -> some View {
        content.confirmationDialog("Stop all work now?", isPresented: $asking, titleVisibility: .visible) {
            Button("Stop All Work", role: .destructive) {
                Task { await model.stopAll() }
            }
        } message: {
            Text("Every task stops at once, on your Mac too.")
        }
    }
}

// MARK: Threads

/// Every thread, newest activity first: filtered (needs you, working, done, who started it) and
/// found by the words in its title or its latest line.
struct ThreadsView: View {
    @Environment(AppModel.self) private var model
    @Binding var filter: ThreadFilter
    @State private var query = ""
    @State private var stopping = false

    var body: some View {
        Group {
            if let threads = model.threads {
                list(threads)
            } else {
                ConnectingView()
            }
        }
        .refreshable { await model.loadThreads() }
        // Again whenever the brief changes: threads move as their cards and work do.
        .task(id: model.brief) { await model.loadThreads() }
        .stopsAllWork($stopping)
    }

    private func list(_ threads: [ThreadSummary]) -> some View {
        let shown = ThreadSummary.matching(query, filter: filter, in: threads)
        return List {
            VStack(alignment: .leading, spacing: 10) {
                HStack(spacing: 6) {
                    Image(systemName: "magnifyingglass").foregroundStyle(.dim)
                    TextField("Find a thread", text: $query)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .submitLabel(.search)
                }
                .font(.subheadline)
                .padding(.horizontal, 12)
                .frame(minHeight: 36)
                .background(.raised, in: .capsule)
                FilterChips(filter: $filter)
            }
            .listRowSeparator(.hidden)
            .picoRow()
            if filter == .working, let brief = model.brief, !brief.inProgress.isEmpty {
                HStack {
                    GroupHeader(title: "Working", count: brief.inProgress.count, color: .accentMark)
                    Spacer()
                    Button("Stop All", role: .destructive) { stopping = true }
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(.red)
                        .buttonStyle(.plain)
                }
                .listRowSeparator(.hidden)
                .picoRow()
            }
            ForEach(shown) { thread in
                NavigationLink(value: Route.thread(thread.key)) {
                    ThreadRow(thread: thread)
                }
                .picoRow()
            }
            if shown.isEmpty {
                Text(threads.isEmpty ? "What you ask, what comes in from Slack and the work it starts, each as a thread from start to end."
                     : query.trimmingCharacters(in: .whitespaces).isEmpty ? "No thread here." : "No thread has “\(query.trimmingCharacters(in: .whitespaces))”.")
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 24)
                    .listRowSeparator(.hidden)
                    .picoRow()
            }
        }
        .picoList()
    }
}

/// The filters, as chips in a row: the one on is filled.
private struct FilterChips: View {
    @Binding var filter: ThreadFilter

    var body: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 6) {
                ForEach(ThreadFilter.allCases) { item in
                    let on = filter == item
                    Button {
                        filter = item
                    } label: {
                        Text(item.title)
                            .font(.footnote.weight(on ? .semibold : .medium))
                            .foregroundStyle(on ? .ink : .muted)
                            .padding(.horizontal, 11)
                            .frame(minHeight: 28)
                            .background(on ? Color.raised : .clear, in: .capsule)
                            .overlay(Capsule().strokeBorder(on ? .hairlineStrong : .hairline, lineWidth: 1))
                            .contentShape(.capsule)
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(on ? [.isSelected, .isButton] : .isButton)
                    .accessibilityIdentifier("thread-filter-\(item.rawValue)")
                    .sensoryFeedback(.selection, trigger: on) { _, now in now }
                }
            }
        }
        .scrollIndicators(.hidden)
        .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
    }
}

/// Where a thread is, as a mark: needs you (in the accent), working (turning), done (dim).
struct ThreadMark: View {
    let state: ThreadState

    var body: some View {
        Group {
            switch state {
            case .needsYou:
                Image(systemName: "circle.fill")
                    .font(.system(size: 9))
                    .foregroundStyle(Color.accentMark)
            case .working:
                Image(systemName: "arrow.trianglehead.2.clockwise")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(.muted)
                    .symbolEffect(.rotate, options: .repeating)
            case .done:
                Image(systemName: "checkmark")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(.dim)
            }
        }
        .frame(width: 20)
        .accessibilityLabel(Text(state.label))
    }
}

extension ThreadState {
    var label: LocalizedStringResource {
        switch self {
        case .needsYou: "Needs you"
        case .working: "Working"
        case .done: "Done"
        }
    }
}

private struct ThreadRow: View {
    let thread: ThreadSummary

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            ThreadMark(state: thread.state)
            VStack(alignment: .leading, spacing: 5) {
                Text(thread.title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(thread.state == .done ? .muted : .ink)
                    .lineLimit(2)
                Text(plain(thread.latest))
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(1)
                ThreadChips(thread: thread)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

/// A thread's project, who started it (from Slack), its id and when it last moved.
private struct ThreadChips: View {
    let thread: ThreadSummary

    var body: some View {
        HStack(spacing: 8) {
            if let project = thread.project {
                ProjectChip(name: project)
            }
            if thread.from == .slack, let with = thread.with {
                PersonPill(name: with)
            }
            Spacer(minLength: 0)
            DevId(id: thread.key)
            Text(thread.updatedAt, format: .relative(presentation: .named))
                .font(.caption)
                .foregroundStyle(.dim)
        }
    }
}

// MARK: A thread

/// A thread, whole, in order: what you said and Pico answered, Slack messages, the work, the cards
/// and what became of them. Each task and card opens.
struct ThreadPage: View {
    @Environment(AppModel.self) private var model
    /// Any of its items' keys.
    let key: String
    @State private var thread: PicoThread?
    @State private var failure: String?
    @State private var loaded = false

    var body: some View {
        Group {
            if let thread {
                content(thread)
            } else if let failure {
                ContentUnavailableView("Can't Open It", systemImage: "bubble.left.and.text.bubble.right", description: Text(failure))
            } else if loaded {
                ContentUnavailableView("Not in a Thread", systemImage: "bubble.left.and.text.bubble.right", description: Text("Your Mac has no thread for this."))
            } else {
                ProgressView()
            }
        }
        .background(.canvas)
        .navigationBarTitleDisplayMode(.inline)
        // Again whenever the brief changes: a card answered, work that moved on.
        .task(id: model.brief) { await load() }
    }

    private func load() async {
        do {
            thread = try await model.thread(key)
            failure = nil
        } catch {
            if thread == nil { failure = error.localizedDescription }
        }
        loaded = true
    }

    private func content(_ thread: PicoThread) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                VStack(alignment: .leading, spacing: 10) {
                    HStack(spacing: 6) {
                        ThreadMark(state: thread.summary.state)
                        Text("\(thread.summary.state.label) · \(thread.summary.updatedAt, format: .relative(presentation: .named))")
                            .font(.subheadline)
                            .foregroundStyle(.muted)
                    }
                    Text(thread.summary.title)
                        .font(.title3.weight(.bold))
                        .foregroundStyle(.ink)
                        .fixedSize(horizontal: false, vertical: true)
                    if thread.summary.project != nil || thread.summary.with != nil {
                        HStack(spacing: 8) {
                            if let project = thread.summary.project { ProjectChip(name: project) }
                            if thread.summary.from == .slack, let with = thread.summary.with { PersonPill(name: with) }
                            Spacer(minLength: 0)
                            DevId(id: thread.summary.key)
                        }
                    }
                }
                ThreadEntries(entries: thread.entries)
            }
            .padding(.horizontal, 20)
            .padding(.top, 4)
            .padding(.bottom, 24)
            .frame(maxWidth: 700, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .refreshable { await load() }
    }
}

/// A thread's entries, in order.
private struct ThreadEntries: View {
    let entries: [ThreadEntry]

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            ForEach(Array(entries.enumerated()), id: \.offset) { _, entry in
                ThreadEntryView(entry: entry)
            }
        }
    }
}

/// One thing in a thread, as it shows elsewhere: what you said as in Chat, Pico's answer, a Slack
/// message with its link, a task or card that opens.
struct ThreadEntryView: View {
    let entry: ThreadEntry

    var body: some View {
        switch entry {
        case .you(_, _, let text):
            Text(text)
                .foregroundStyle(.ink)
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(.raised, in: .rect(cornerRadius: 18))
                .overlay(RoundedRectangle(cornerRadius: 18).strokeBorder(.hairline, lineWidth: 1))
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .trailing)
                .padding(.leading, 48)
        case .pico(let at, let text):
            VStack(alignment: .leading, spacing: 6) {
                MarkdownView(text)
                    .foregroundStyle(.ink)
                    .textSelection(.enabled)
                Text(at, format: .relative(presentation: .named))
                    .font(.caption2)
                    .foregroundStyle(.dim)
            }
            .padding(.trailing, 32)
        case .slack(_, _, let from, let place, let text, let url):
            VStack(alignment: .leading, spacing: 8) {
                SourceLink(source: CardSource(via: "slack", url: url, place: place, from: from))
                SlackMessage(text: text, lines: 4)
            }
        case .task(_, let taskId, let title, let status, let summary):
            NavigationLink(value: Route.task(taskId)) {
                ItemLine(title: title, line: summary) { StatusMark(status: status) }
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text("\(title), \(status.label)"))
        case .card(let key, _, let title, let outcome):
            if let route = Self.route(key, up: outcome == nil) {
                NavigationLink(value: route) {
                    ItemLine(title: title, line: outcome, up: outcome == nil) {
                        Image(systemName: key.hasPrefix("d") ? "arrow.triangle.branch" : "square.text.square")
                            .font(.subheadline)
                            .foregroundStyle(outcome == nil ? Color.accentMark : .dim)
                            .frame(width: 22)
                            .accessibilityHidden(true)
                    }
                }
                .buttonStyle(.plain)
            }
        case .note(_, let text):
            Text(text)
                .font(.footnote)
                .foregroundStyle(.dim)
                .padding(.leading, 32)
        }
    }

    /// Where a card in a thread opens: while it's up, the card or decision; once handled, as it
    /// went (history).
    static func route(_ key: String, up: Bool) -> Route? {
        guard up else { return .history(key) }
        guard let id = Int(key.dropFirst()) else { return nil }
        switch key.first {
        case "c": return .card(id)
        case "d": return .decision(id)
        default: return nil
        }
    }
}

/// A task or card in a thread: its mark, its title, and its latest or what became of it; "Up
/// now" while it waits for you.
private struct ItemLine<Mark: View>: View {
    let title: String
    let line: String?
    var up = false
    @ViewBuilder let mark: Mark

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            mark
            VStack(alignment: .leading, spacing: 4) {
                Text(title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                    .multilineTextAlignment(.leading)
                if up {
                    Text("Up now")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(Color.accentMark)
                        .padding(.horizontal, 7)
                        .frame(minHeight: 18)
                        .background(Color.accentMark.opacity(0.14), in: .capsule)
                } else if let line {
                    Text(plain(line))
                        .font(.subheadline)
                        .foregroundStyle(.muted)
                        .lineLimit(2)
                        .multilineTextAlignment(.leading)
                }
            }
            Spacer(minLength: 0)
            Image(systemName: "chevron.right")
                .font(.caption2.weight(.semibold))
                .foregroundStyle(.dim)
        }
        .padding(12)
        .background(.raised, in: .rect(cornerRadius: 12))
        .contentShape(.rect)
    }
}

// MARK: Earlier in this thread

/// On a card's or decision's page: what came before it in its thread (the card before this one,
/// what started it), the latest few with the rest a tap away, and the whole thread. Not there when
/// it's first in its thread, or in none. The page loads the thread (`threadOf`).
struct EarlierInThread: View {
    /// The card's or decision's key (`c5`, `d12`).
    let key: String
    let thread: PicoThread?
    @State private var all = false
    /// How many it shows until you ask for all.
    static let few = 5

    var body: some View {
        if let thread, case let earlier = thread.earlier(than: key), !earlier.isEmpty {
            DetailSection(title: "Earlier in this thread") {
                VStack(alignment: .leading, spacing: 14) {
                    if earlier.count > Self.few, !all {
                        Button("Show All \(earlier.count)") { withAnimation(.snappy) { all = true } }
                            .font(.footnote.weight(.medium))
                            .foregroundStyle(.dim)
                            .buttonStyle(.plain)
                            .accessibilityIdentifier("thread-show-all")
                    }
                    ForEach(Array((all ? earlier : Array(earlier.suffix(Self.few))).enumerated()), id: \.offset) { _, entry in
                        ThreadEntryView(entry: entry)
                    }
                    NavigationLink(value: Route.thread(thread.summary.key)) {
                        HStack(spacing: 6) {
                            Image(systemName: "bubble.left.and.text.bubble.right")
                            Text("Open Thread")
                        }
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(.ink)
                    }
                    .buttonStyle(.plain)
                    .accessibilityIdentifier("open-thread")
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier("earlier-in-thread")
        }
    }
}

extension View {
    /// Loads the thread the card or decision `key` is in, into `thread` (nil when it's in none).
    func threadOf(_ key: String, into thread: Binding<PicoThread?>) -> some View {
        modifier(ThreadOf(key: key, thread: thread))
    }
}

private struct ThreadOf: ViewModifier {
    @Environment(AppModel.self) private var model
    let key: String
    @Binding var thread: PicoThread?

    func body(content: Content) -> some View {
        content.task(id: key) { thread = try? await model.thread(key) }
    }
}

#Preview("Threads") {
    @Previewable @State var filter = ThreadFilter.all
    NavigationStack {
        ThreadsView(filter: $filter)
    }
    .environment(AppModel.preview())
}

#Preview("A thread") {
    NavigationStack {
        ThreadPage(key: "s1")
    }
    .environment(AppModel.preview())
}
