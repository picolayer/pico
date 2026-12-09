// Small pieces shared by the screens: where something came from, what's urgent, a task's state.

import SwiftUI

/// Where a message came from: the app's mark, then who said it and where ("Sam · #releases").
struct SourceLine: View {
    let from: String?
    let place: String
    let via: String

    var body: some View {
        HStack(spacing: 6) {
            mark
            Text(words)
                .lineLimit(1)
        }
        .font(.footnote)
        .foregroundStyle(.muted)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(Text("From \(words), on \(via.capitalized)"))
    }

    private var words: String {
        [from, place].compactMap { $0?.isEmpty == false ? $0 : nil }.joined(separator: " · ")
    }

    private var mark: some View { Mark(via: via) }

    /// The app it came from: Slack's mark, or a speech bubble.
    struct Mark: View {
        let via: String

        var body: some View {
            if via == "slack" {
                Image("slack")
                    .resizable()
                    .frame(width: 13, height: 13)
                    .accessibilityHidden(true)
            } else {
                Image(systemName: "bubble.left")
                    .imageScale(.small)
                    .accessibilityHidden(true)
            }
        }
    }
}

extension SourceLine {
    init(_ source: CardSource) {
        self.init(from: source.from, place: source.place, via: source.via)
    }
}

/// The chips under a title: its project, then the PRs and issues it's about.
struct ChipsLine: View {
    let project: String?
    let space: String?
    let refs: [WorkRef]
    /// Who's in it, as pills that open each person.
    var people: [String] = []

    var body: some View {
        if project != nil || space != nil || !refs.isEmpty || !people.isEmpty {
            ScrollView(.horizontal) {
                HStack(spacing: 6) {
                    if project != nil || space != nil {
                        ProjectChip(name: project, space: space)
                    }
                    ForEach(people, id: \.self) { PersonLink(name: $0) }
                    ForEach(refs, id: \.id) { ref in
                        if let url = ref.url.flatMap(URL.init(string:)) {
                            Link(destination: url) { RefChip(ref) }
                                .accessibilityLabel(ref.spoken)
                        } else {
                            RefChip(ref).accessibilityLabel(ref.spoken)
                        }
                    }
                }
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
        }
    }
}

extension WorkRef {
    var symbol: String {
        switch (kind, state) {
        case ("pr", .merged?): "arrow.triangle.merge"
        case ("pr", .closed?): "xmark.circle"
        case ("pr", .draft?): "circle.dashed"
        case ("pr", _): "arrow.triangle.pull"
        case (_, .done?): "checkmark.circle"
        case (_, .canceled?), (_, .closed?): "slash.circle"
        default: "smallcircle.filled.circle"
        }
    }

    /// GitHub's colours: open green, merged purple, closed red; a draft and not planned grey.
    var tint: Color? {
        switch state {
        case .open?: .green
        case .merged?, .done?: .purple
        case .closed?: kind == "pr" ? .red : .dim
        case .draft?, .canceled?: .dim
        case nil: nil
        }
    }

    /// "GitHub PR #518 in example/storefront, merged".
    var spoken: String {
        let what = kind == "pr" ? "PR" : "issue"
        let site = provider == "linear" ? "Linear" : "GitHub"
        var words = "\(site) \(what) \(id)"
        if let repo { words += " in \(repo)" }
        if let state {
            let said = switch state {
            case .open: "open"
            case .draft: "a draft"
            case .merged: "merged"
            case .closed: "closed"
            case .done: "done"
            case .canceled: "not planned"
            }
            words += ", \(said)"
        }
        return words
    }
}

/// It looks like an attack: a red shield, and why when there's room.
struct DangerMark: View {
    var body: some View {
        Image(systemName: "exclamationmark.shield.fill")
            .foregroundStyle(.red)
            .accessibilityLabel("Looks like an attack")
    }
}

/// A task's status, as its icon.
struct StatusMark: View {
    let status: TaskStatus

    var body: some View {
        Image(systemName: symbol)
            .symbolRenderingMode(.hierarchical)
            .foregroundStyle(color)
            .symbolEffect(.rotate, options: .repeating, isActive: status == .running)
            .font(.body)
            .frame(width: 22)
            .accessibilityLabel(Text(status.label))
    }

    private var symbol: String {
        switch status {
        case .starting: "circle.dashed"
        case .running: "arrow.trianglehead.2.clockwise"
        case .awaitingDecision: "questionmark.circle.fill"
        case .blocked: "exclamationmark.octagon.fill"
        case .idle: "pause.circle.fill"
        case .queued: "hourglass.circle.fill"
        case .done: "checkmark.circle.fill"
        case .failed: "xmark.octagon.fill"
        case .stopped: "stop.circle.fill"
        }
    }

    private var color: Color {
        switch status {
        case .starting, .running: .accentMark
        case .awaitingDecision: .decision
        case .blocked, .failed: .red
        case .queued: .amber
        case .done: .green
        case .idle, .stopped: .dim
        }
    }
}

extension TaskStatus {
    var label: LocalizedStringResource {
        switch self {
        case .starting: "Starting"
        case .running: "Working"
        case .awaitingDecision: "Waiting for you"
        case .blocked: "Blocked"
        case .idle: "Paused"
        case .queued: "Waiting for usage"
        case .done: "Done"
        case .failed: "Failed"
        case .stopped: "Stopped"
        }
    }
}

extension FactTone? {
    var color: Color {
        switch self {
        case .ok: .green
        case .warn: .amber
        case .bad: .red
        case nil: .ink
        }
    }
}

/// The last part of a path: `/code/storefront` → `storefront`.
func basename(_ path: String) -> String {
    path.split(separator: "/").last.map(String.init) ?? path
}

/// Markdown as plain words, for a one-line preview.
func plain(_ markdown: String) -> String {
    let text = (try? AttributedString(markdown: markdown, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace)))
        .map { String($0.characters) } ?? markdown
    return text.split(whereSeparator: \.isNewline).joined(separator: " ")
}

#Preview {
    VStack(alignment: .leading, spacing: 16) {
        SourceLine(from: "Sam", place: "#releases", via: "slack")
        PriorityMark(icon: .urgent, name: "Urgent")
        ChipsLine(project: "storefront", space: "Amplified", refs: [])
        HStack { StatusMark(status: .running); StatusMark(status: .blocked); StatusMark(status: .done) }
    }
    .padding()
}

/// A priority's mark, as on the Mac: bars like a signal (more filled, more urgent), red for what's
/// urgent. Sized by the font around it.
struct PriorityMark: View {
    let icon: PriorityIcon
    var name: String? = nil
    @ScaledMetric(relativeTo: .subheadline) private var size: CGFloat = 15

    init(icon: PriorityIcon, name: String? = nil) {
        self.icon = icon
        self.name = name
    }

    /// The mark `p` shows with, as the levels are set.
    init(priorities: Priorities, of p: Priority) {
        let level = priorities.level(p)
        self.init(icon: priorities.icon(level), name: priorities.name(level))
    }

    var body: some View {
        mark
            .frame(width: size, height: size)
            .accessibilityElement()
            .accessibilityLabel(name.map { Text($0) } ?? Text(""))
            .accessibilityHidden(name == nil || icon == .none)
    }

    @ViewBuilder private var mark: some View {
        switch icon {
        case .urgent:
            RoundedRectangle(cornerRadius: size * 0.22)
                .fill(.red)
                .padding(size / 14)
                .overlay {
                    Image(systemName: "exclamationmark")
                        .font(.system(size: size * 0.55, weight: .heavy))
                        .foregroundStyle(Color.canvas)
                }
        case .alert: Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.red)
        case .flame: Image(systemName: "flame.fill").foregroundStyle(.red)
        case .arrowUp: Image(systemName: "arrow.up").foregroundStyle(.muted)
        case .arrowDown: Image(systemName: "arrow.down").foregroundStyle(.muted)
        case .dot: Circle().fill(Color.muted).padding(size * 0.29)
        case .dashes:
            HStack(spacing: size / 10) {
                ForEach(0..<3, id: \.self) { _ in Capsule().fill(Color.muted).frame(height: size / 9) }
            }
            .padding(.horizontal, size / 14)
        case .none: Color.clear
        case .bars1, .bars2, .bars3:
            let filled = icon == .bars3 ? 3 : icon == .bars2 ? 2 : 1
            HStack(alignment: .bottom, spacing: size / 14 * 1.0) {
                ForEach(0..<3, id: \.self) { i in
                    RoundedRectangle(cornerRadius: size / 18)
                        .fill(i < filled ? Color.muted : Color.dim.opacity(0.45))
                        .frame(height: size * (4 + CGFloat(i) * 3) / 14)
                }
            }
            .padding(.horizontal, size / 14)
            .padding(.bottom, size / 14)
            .frame(maxHeight: .infinity, alignment: .bottom)
        }
    }
}
