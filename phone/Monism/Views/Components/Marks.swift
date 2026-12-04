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

    @ViewBuilder private var mark: some View {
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

extension SourceLine {
    init(_ source: CardSource) {
        self.init(from: source.from, place: source.place, via: source.via)
    }
}

/// The one mark a card can carry: it's urgent (P0). Everything else is plain.
struct UrgentMark: View {
    var body: some View {
        Image(systemName: "exclamationmark.triangle.fill")
            .foregroundStyle(.red)
            .accessibilityLabel("Urgent")
    }
}

/// The chips under a title: its project, then the PRs and issues it's about.
struct ChipsLine: View {
    let project: String?
    let space: String?
    let refs: [WorkRef]

    var body: some View {
        if project != nil || space != nil || !refs.isEmpty {
            ScrollView(.horizontal) {
                HStack(spacing: 6) {
                    if project != nil || space != nil {
                        ProjectChip(name: project, space: space)
                    }
                    ForEach(refs, id: \.id) { ref in
                        if let url = ref.url.flatMap(URL.init(string:)) {
                            Link(destination: url) { RefChip(text: ref.id, symbol: ref.symbol) }
                        } else {
                            RefChip(text: ref.id, symbol: ref.symbol)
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
    var symbol: String { kind == "pr" ? "arrow.triangle.pull" : "smallcircle.filled.circle" }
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
        UrgentMark()
        ChipsLine(project: "storefront", space: "Amplified", refs: [])
        HStack { StatusMark(status: .running); StatusMark(status: .blocked); StatusMark(status: .done) }
    }
    .padding()
}
