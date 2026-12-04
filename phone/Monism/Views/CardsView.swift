// What needs you: decisions first, then cards, then what comes back later. Plain rows, as on the
// Mac: a title, one line, its project. Swipe a card to put it away or off; touch and hold for more.

import SwiftUI

struct CardsView: View {
    @Environment(AppModel.self) private var model
    @State private var laterCard: Card?
    @State private var laterDecision: Decision?
    @State private var notNeeded: Card?
    @State private var why = ""

    var body: some View {
        Group {
            if let brief = model.brief {
                list(brief)
            } else {
                ConnectingView()
            }
        }
        .confirmationDialog("Bring it back", isPresented: present($laterCard), titleVisibility: .visible, presenting: laterCard) { card in
            ForEach(LaterTime.choices()) { time in
                Button(time.label) { Task { await model.later(card, until: time.at) } }
            }
        }
        .confirmationDialog("Bring it back", isPresented: present($laterDecision), titleVisibility: .visible, presenting: laterDecision) { decision in
            ForEach(LaterTime.choices()) { time in
                Button(time.label) { Task { await model.later(decision, until: time.at) } }
            }
        }
        .alert("Not needed", isPresented: present($notNeeded), presenting: notNeeded) { card in
            TextField("Why? (not mine, already done…)", text: $why)
            Button("Put Away") {
                let why = why
                Task { await model.notNeeded(card, why: why) }
            }
            Button("Cancel", role: .cancel) {}
        } message: { _ in
            Text("Say why, if you like: monism learns from it.")
        }
    }

    private func list(_ brief: Brief) -> some View {
        List {
            if !brief.usage.isEmpty {
                Section {
                    ForEach(brief.usage, id: \.agent) { limit in
                        UsageRow(agent: limit.agent, resetsAt: limit.resetsAt, waiting: limit.queued.count)
                            .monismRow()
                    }
                }
            }
            if !brief.needsYou.isEmpty {
                Section {
                    ForEach(brief.needsYou) { decision in
                        NavigationLink(value: Route.decision(decision.decisionId)) {
                            DecisionRow(decision: decision)
                        }
                        .monismRow()
                        .swipeActions(edge: .leading) {
                            Button("Later", systemImage: "clock") { laterDecision = decision }
                                .tint(.amber)
                        }
                        .contextMenu {
                            Button("Later…", systemImage: "clock") { laterDecision = decision }
                        }
                    }
                } header: {
                    GroupHeader(title: "Decide", count: brief.needsYou.count, color: .decision)
                }
            }
            if !brief.cards.isEmpty {
                Section {
                    ForEach(brief.cards) { card in
                        NavigationLink(value: Route.card(card.id)) {
                            CardRow(card: card)
                        }
                        .monismRow()
                        .swipeActions(edge: .trailing, allowsFullSwipe: true) {
                            Button("Done", systemImage: "checkmark") { Task { await model.done(card) } }
                                .tint(.green)
                        }
                        .swipeActions(edge: .leading) {
                            Button("Later", systemImage: "clock") { laterCard = card }
                                .tint(.amber)
                        }
                        .contextMenu {
                            CardMenu(card: card, later: { laterCard = card }, notNeeded: {
                                why = ""
                                notNeeded = card
                            })
                        }
                    }
                } header: {
                    GroupHeader(title: "Cards", count: brief.cards.count, color: .amber)
                }
            }
            if !brief.later.isEmpty {
                Section {
                    ForEach(brief.later) { item in
                        LaterRow(title: item.title, at: item.at, waitingFor: item.waitingFor)
                            .monismRow()
                            .swipeActions(edge: .trailing) {
                                Button("Now", systemImage: "arrow.uturn.backward") { Task { await model.bringBack(item) } }
                                    .tint(.accentMark)
                            }
                            .contextMenu {
                                Button("Bring Back Now", systemImage: "arrow.uturn.backward") { Task { await model.bringBack(item) } }
                            }
                    }
                } header: {
                    GroupHeader(title: "Later", count: brief.later.count)
                }
            }
        }
        .monismList()
        .overlay {
            if brief.needsYou.isEmpty, brief.cards.isEmpty, brief.usage.isEmpty, brief.later.isEmpty {
                AllClear()
            }
        }
        .refreshable { await model.refresh() }
    }

    private func present<T>(_ item: Binding<T?>) -> Binding<Bool> {
        Binding(get: { item.wrappedValue != nil }, set: { if !$0 { item.wrappedValue = nil } })
    }
}

/// Nothing needs you: the ring, and a word.
private struct AllClear: View {
    var body: some View {
        VStack(spacing: 14) {
            Circle()
                .strokeBorder(.hairlineStrong, lineWidth: 5)
                .frame(width: 44, height: 44)
            Text("Nothing needs you right now.")
                .font(.subheadline)
                .foregroundStyle(.muted)
        }
        .accessibilityElement(children: .combine)
    }
}

/// What you can do with a card, from its row or its screen.
struct CardMenu: View {
    @Environment(AppModel.self) private var model
    let card: Card
    let later: () -> Void
    let notNeeded: () -> Void

    var body: some View {
        Button("Done", systemImage: "checkmark") { Task { await model.done(card) } }
        Button("Later…", systemImage: "clock", action: later)
        Button("Not Needed…", systemImage: "xmark.bin", action: notNeeded)
    }
}

struct CardRow: View {
    let card: Card

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let source = card.source {
                SourceLine(source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                if card.priority == .p0 {
                    UrgentMark().font(.subheadline)
                }
                Text(card.title)
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
            }
            if let line = card.body.map(plain), !line.isEmpty {
                Text(line)
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(1)
            }
            RowFooter(project: card.project, space: card.space, at: card.updatedAt)
        }
        .accessibilityElement(children: .combine)
    }
}

struct DecisionRow: View {
    let decision: Decision

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let source = decision.source {
                SourceLine(source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                if decision.priority == .p0 {
                    UrgentMark().font(.subheadline)
                }
                Text(decision.question)
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(3)
            }
            if let recommendation = decision.recommendation {
                Text("Suggested: \(recommendation)")
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(1)
            }
            RowFooter(project: decision.project, space: decision.space, at: decision.createdAt)
        }
        .accessibilityElement(children: .combine)
    }
}

private struct RowFooter: View {
    let project: String?
    let space: String?
    let at: Date

    var body: some View {
        HStack(spacing: 8) {
            if project != nil || space != nil {
                ProjectChip(name: project, space: space)
            }
            Spacer(minLength: 0)
            Text(at, format: .relative(presentation: .named))
                .font(.caption)
                .foregroundStyle(.dim)
        }
        .padding(.top, 2)
    }
}

private struct LaterRow: View {
    let title: String
    let at: Date?
    let waitingFor: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.subheadline.weight(.medium))
                .foregroundStyle(.ink)
                .lineLimit(2)
            Group {
                if let at {
                    Text("Back \(at, format: .relative(presentation: .named))")
                } else if let waitingFor {
                    Text("When \(waitingFor)")
                }
            }
            .font(.caption)
            .foregroundStyle(.dim)
        }
        .accessibilityElement(children: .combine)
    }
}

private struct UsageRow: View {
    let agent: String
    let resetsAt: Date?
    let waiting: Int

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            Image(systemName: "hourglass")
                .foregroundStyle(.amber)
            VStack(alignment: .leading, spacing: 2) {
                Text(agent == "lead" ? "monism is out of usage" : "\(agent) is out of usage")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                Group {
                    if let resetsAt {
                        Text("Back \(resetsAt, format: .relative(presentation: .named)); \(waiting) waiting")
                    } else {
                        Text("\(waiting) waiting; they go on when it's back")
                    }
                }
                .font(.caption)
                .foregroundStyle(.muted)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

#Preview {
    NavigationStack {
        CardsView()
    }
    .environment(AppModel.preview())
}
