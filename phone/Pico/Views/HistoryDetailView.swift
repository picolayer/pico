// Something from history, in full, as it went (the Mac's reader for history): the card with its
// checks, facts, write-ups and reply, or the decision with each option and what you chose, and
// what the work behind it did, step by step.

import SwiftUI

struct HistoryDetailView: View {
    @Environment(AppModel.self) private var model
    let key: String
    @State private var detail: HistoryDetail?
    @State private var failure: String?

    var body: some View {
        Group {
            if let detail {
                content(detail)
            } else if let failure {
                ContentUnavailableView("Can't Open It", systemImage: "clock.badge.questionmark", description: Text(failure))
            } else {
                ProgressView()
            }
        }
        .background(.canvas)
        .navigationBarTitleDisplayMode(.inline)
        .task {
            do {
                detail = try await model.historyDetail(key)
            } catch {
                failure = error.localizedDescription
            }
        }
    }

    private func content(_ detail: HistoryDetail) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                VStack(alignment: .leading, spacing: 10) {
                    HStack(spacing: 6) {
                        Image(systemName: detail.item.symbol)
                        Text(detail.item.outcome)
                        Text("·")
                        Text(detail.item.at, format: .relative(presentation: .named))
                        Spacer(minLength: 0)
                        DevId(id: detail.item.key)
                    }
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    Text(detail.item.title)
                        .font(.title3.weight(.bold))
                        .foregroundStyle(.ink)
                        .fixedSize(horizontal: false, vertical: true)
                    ChipsLine(project: detail.item.project ?? detail.card?.project, space: detail.card?.space, refs: detail.card?.refs ?? [])
                }
                if let card = detail.card { CardAsItWent(card: card) }
                if let decision = detail.decision { DecisionAsItWent(decision: decision) }
                if !detail.steps.isEmpty {
                    DetailSection(title: "What the work did") {
                        ScrollView(.horizontal) {
                            VStack(alignment: .leading, spacing: 4) {
                                ForEach(Array(detail.steps.enumerated()), id: \.offset) { _, step in
                                    Text(step)
                                }
                            }
                            .font(.caption.monospaced())
                            .foregroundStyle(.ink)
                            .textSelection(.enabled)
                            .padding(12)
                        }
                        .scrollIndicators(.hidden)
                        .background(.raised, in: .rect(cornerRadius: 12))
                    }
                }
            }
            .padding(.horizontal, 20)
            .padding(.top, 4)
            .padding(.bottom, 24)
            .frame(maxWidth: 700, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
    }
}

private struct CardAsItWent: View {
    let card: Card

    var body: some View {
        VStack(alignment: .leading, spacing: 24) {
            if let body = card.body, !body.isEmpty {
                MarkdownView(body, title: card.title).foregroundStyle(.ink)
            }
            if let reply = card.reply {
                DetailSection(title: reply.sentAt == nil ? "Drafted to \(reply.recipient)" : "Sent to \(reply.recipient)") {
                    VStack(alignment: .leading, spacing: 10) {
                        if !reply.isChannelPost {
                            Text(reply.said)
                                .font(.subheadline)
                                .foregroundStyle(.muted)
                                .padding(.leading, 12)
                                .overlay(alignment: .leading) { Capsule().fill(.hairlineStrong).frame(width: 3) }
                        }
                        Text(reply.draft).foregroundStyle(.ink).textSelection(.enabled)
                    }
                }
            }
            if !card.facts.isEmpty {
                DetailSection(title: "Details") { FactsView(facts: card.facts) }
            }
            if let visual = card.visual { VisualView(visual: visual) }
            if !card.checks.isEmpty {
                DetailSection(title: "Checked") { ChecksView(checks: card.checks) }
            }
            if !card.artifacts.isEmpty {
                DetailSection(title: "What it made") {
                    VStack(alignment: .leading, spacing: 8) {
                        ForEach(Array(card.artifacts.enumerated()), id: \.offset) { _, artifact in
                            if let url = artifact.url.flatMap(URL.init(string:)) {
                                LinkRow(url: url, title: artifact.title)
                            } else {
                                Label(artifact.title, systemImage: "doc.text")
                                    .font(.subheadline)
                                    .foregroundStyle(.ink)
                            }
                        }
                    }
                }
            }
            let links = card.otherLinks
            if !links.isEmpty {
                DetailSection(title: "Links") {
                    VStack(alignment: .leading, spacing: 12) {
                        ForEach(links, id: \.self) { url in
                            LinkRow(url: url, title: card.artifacts.first { $0.url == url.absoluteString }?.title)
                        }
                    }
                }
            }
        }
    }
}

private struct DecisionAsItWent: View {
    let decision: DecisionDetail

    var body: some View {
        VStack(alignment: .leading, spacing: 24) {
            // A long question's points, then why it needed you.
            let why = [Question.split(decision.question).rest, decision.context].compactMap { $0?.isEmpty == false ? $0 : nil }
            if !why.isEmpty {
                MarkdownView(why.joined(separator: "\n\n")).foregroundStyle(.ink)
            }
            DetailSection(title: "Options") {
                VStack(alignment: .leading, spacing: 10) {
                    ForEach(options, id: \.option) { choice in
                        let chosen = choice.option == decision.answer
                        VStack(alignment: .leading, spacing: 3) {
                            HStack(spacing: 6) {
                                Text(choice.option).font(.callout.weight(.semibold)).foregroundStyle(.ink)
                                if chosen {
                                    Text("· chosen").font(.callout).foregroundStyle(Color.accentMark)
                                }
                            }
                            if !choice.does.isEmpty {
                                Text(choice.does).font(.subheadline).foregroundStyle(.muted)
                            }
                        }
                        .padding(14)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(chosen ? Color.hairlineStrong : .hairline, lineWidth: 1))
                    }
                    if let answer = decision.answer, !decision.options.contains(answer) {
                        Label("You said: \(answer)", systemImage: "text.bubble")
                            .font(.subheadline)
                            .foregroundStyle(.ink)
                    }
                }
            }
            if !decision.asked.isEmpty {
                DetailSection(title: "You asked") {
                    VStack(alignment: .leading, spacing: 14) {
                        ForEach(decision.asked, id: \.askedAt) { asked in
                            VStack(alignment: .leading, spacing: 6) {
                                Text(asked.question).font(.subheadline.weight(.semibold)).foregroundStyle(.ink)
                                if let answer = asked.answer {
                                    MarkdownView(answer).font(.subheadline).foregroundStyle(.ink)
                                } else if let error = asked.error {
                                    Text(error).font(.footnote).foregroundStyle(.red)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    private var options: [Choice] {
        decision.choices.isEmpty ? decision.options.map { Choice(option: $0, does: "") } : decision.choices
    }
}

#Preview {
    NavigationStack {
        HistoryDetailView(key: "d9")
    }
    .environment(AppModel.preview())
}
