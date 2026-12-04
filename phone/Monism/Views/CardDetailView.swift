// A card, whole: what happened, the proof, the reply drafted for you, and what to do next.

import SwiftUI

struct CardDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let id: Int
    @State private var laterOpen = false
    @State private var notNeededOpen = false
    @State private var why = ""

    var body: some View {
        if let card = model.brief?.cards.first(where: { $0.id == id }) {
            content(card)
        } else {
            ContentUnavailableView("Put Away", systemImage: "checkmark.circle", description: Text("This card isn't up any more."))
        }
    }

    private func content(_ card: Card) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                header(card)
                if let body = card.body, !body.isEmpty {
                    MarkdownView(body)
                        .foregroundStyle(.ink)
                }
                if let origin = card.origin {
                    Label("Came up in \(origin)", systemImage: "arrow.turn.down.right")
                        .font(.footnote)
                        .foregroundStyle(.muted)
                }
                if !card.facts.isEmpty {
                    FactsView(facts: card.facts)
                }
                if let visual = card.visual {
                    VisualView(visual: visual)
                }
                if let reply = card.reply, reply.sentAt == nil {
                    ReplySection(card: card, reply: reply) { dismiss() }
                }
                if !card.checks.isEmpty {
                    DetailSection(title: "Checked") {
                        ChecksView(checks: card.checks)
                    }
                }
                if !card.actions.isEmpty {
                    DetailSection(title: "Next") {
                        StepsView(card: card)
                    }
                }
                if !card.artifacts.isEmpty {
                    DetailSection(title: "To read") {
                        VStack(spacing: 8) {
                            ForEach(Array(card.artifacts.enumerated()), id: \.offset) { index, artifact in
                                ArtifactLink(card: card, index: index, artifact: artifact)
                            }
                        }
                    }
                }
                if !card.links.isEmpty {
                    DetailSection(title: "Links") {
                        VStack(alignment: .leading, spacing: 10) {
                            ForEach(card.links, id: \.self) { link in
                                if let url = URL(string: link) {
                                    Link(destination: url) {
                                        Label(url.host() ?? link, systemImage: "link")
                                            .font(.subheadline)
                                            .lineLimit(1)
                                    }
                                }
                            }
                        }
                    }
                }
                if !card.merged.isEmpty {
                    DetailSection(title: "Also about this") {
                        VStack(alignment: .leading, spacing: 6) {
                            ForEach(card.merged, id: \.id) { merged in
                                Text(merged.title).font(.subheadline).foregroundStyle(.muted)
                            }
                        }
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
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Menu("More", systemImage: "ellipsis") {
                    CardMenu(card: card, later: { laterOpen = true }, notNeeded: {
                        why = ""
                        notNeededOpen = true
                    })
                }
            }
            ToolbarItem(placement: .bottomBar) {
                Button { laterOpen = true } label: {
                    Label("Later", systemImage: "clock").labelStyle(.titleAndIcon)
                }
            }
            ToolbarSpacer(.flexible, placement: .bottomBar)
            ToolbarItem(placement: .bottomBar) {
                Button {
                    Task {
                        await model.done(card)
                        dismiss()
                    }
                } label: {
                    Label("Done", systemImage: "checkmark").labelStyle(.titleAndIcon)
                }
            }
        }
        .confirmationDialog("Bring it back", isPresented: $laterOpen, titleVisibility: .visible) {
            ForEach(LaterTime.choices()) { time in
                Button(time.label) {
                    Task {
                        await model.later(card, until: time.at)
                        dismiss()
                    }
                }
            }
        }
        .alert("Not needed", isPresented: $notNeededOpen) {
            TextField("Why? (not mine, already done…)", text: $why)
            Button("Put Away") {
                let why = why
                Task {
                    await model.notNeeded(card, why: why)
                    dismiss()
                }
            }
            Button("Cancel", role: .cancel) {}
        } message: {
            Text("Say why, if you like: monism learns from it.")
        }
    }

    private func header(_ card: Card) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            if let source = card.source {
                SourceLink(source: source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                if card.priority == .p0 {
                    UrgentMark()
                }
                Text(card.title)
                    .font(.title3.weight(.bold))
                    .foregroundStyle(.ink)
                    .fixedSize(horizontal: false, vertical: true)
            }
            ChipsLine(project: card.project, space: card.space, refs: card.refs)
        }
    }
}

/// Where it came from, opening the message itself (in Slack) when there's a link to it.
struct SourceLink: View {
    let source: CardSource

    var body: some View {
        if let url = source.url.flatMap(URL.init(string:)) {
            Link(destination: url) {
                HStack(spacing: 4) {
                    SourceLine(source)
                    Image(systemName: "arrow.up.right")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(.dim)
                }
            }
            .accessibilityHint("Opens it in Slack")
        } else {
            SourceLine(source)
        }
    }
}

/// A reply drafted in your voice: change it if you like, then send it. Nothing goes out until
/// you tap Send.
private struct ReplySection: View {
    @Environment(AppModel.self) private var model
    let card: Card
    let reply: ReplyDraft
    let sent: () -> Void
    @State private var text: String?
    @State private var confirming = false
    @State private var sending = false

    var body: some View {
        DetailSection(title: "Reply to \(reply.to) in \(reply.place)") {
            VStack(alignment: .leading, spacing: 12) {
                Text(reply.said)
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .padding(.leading, 12)
                    .overlay(alignment: .leading) {
                        Capsule().fill(.hairlineStrong).frame(width: 3)
                    }
                TextField("Reply", text: draft, axis: .vertical)
                    .lineLimit(3...12)
                    .tint(Color.accentMark)
                    .foregroundStyle(.ink)
                    .padding(14)
                    .background(.raised, in: .rect(cornerRadius: 14))
                    .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
                Button {
                    confirming = true
                } label: {
                    Text(sending ? "Sending…" : "Send")
                }
                .buttonStyle(PrimaryButtonStyle())
                .disabled(sending || draft.wrappedValue.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            }
        }
        .confirmationDialog("Send this to \(reply.to) in \(reply.place)?", isPresented: $confirming, titleVisibility: .visible) {
            Button("Send from Your Slack") {
                Task {
                    sending = true
                    defer { sending = false }
                    if await model.send(card, text: draft.wrappedValue) { sent() }
                }
            }
        }
    }

    private var draft: Binding<String> {
        Binding(get: { text ?? reply.draft }, set: { text = $0 })
    }
}

/// The next steps a card suggests: one tap starts each.
private struct StepsView: View {
    @Environment(AppModel.self) private var model
    let card: Card
    @State private var started: Set<Int> = []

    var body: some View {
        VStack(spacing: 8) {
            ForEach(Array(card.actions.enumerated()), id: \.offset) { index, step in
                if let url = step.url.flatMap(URL.init(string:)), step.instructions == nil {
                    Link(destination: url) {
                        StepLabel(step: step, symbol: "arrow.up.right.square", done: false)
                    }
                    .buttonStyle(BlockButtonStyle())
                } else {
                    Button {
                        Task {
                            if await model.act(card, step: index) { started.insert(index) }
                        }
                    } label: {
                        StepLabel(step: step, symbol: step.after == nil ? "play.circle.fill" : "clock.badge", done: started.contains(index) || step.taken != nil)
                    }
                    .buttonStyle(BlockButtonStyle())
                    .disabled(started.contains(index) || step.taken != nil)
                }
            }
        }
    }
}

private struct StepLabel: View {
    let step: NextStep
    let symbol: String
    let done: Bool

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            Image(systemName: done ? "checkmark.circle.fill" : symbol)
                .foregroundStyle(done ? AnyShapeStyle(.green) : AnyShapeStyle(Color.accentMark))
            VStack(alignment: .leading, spacing: 3) {
                Text(step.label).font(.subheadline.weight(.semibold)).foregroundStyle(.ink)
                if let detail = step.detail {
                    Text(detail).font(.footnote).foregroundStyle(.muted)
                }
                if let after = step.after {
                    Text("Once \(after)").font(.footnote).foregroundStyle(.muted)
                }
                if done {
                    Text("Started").font(.footnote).foregroundStyle(.green)
                }
            }
            Spacer(minLength: 0)
        }
    }
}

/// Something the work made for you to read: opens in a reader, or on the web.
private struct ArtifactLink: View {
    let card: Card
    let index: Int
    let artifact: Artifact

    var body: some View {
        if artifact.path == nil, let url = artifact.url.flatMap(URL.init(string:)) {
            Link(destination: url) { row(symbol: "safari") }
                .buttonStyle(BlockButtonStyle())
        } else {
            NavigationLink {
                ArtifactView(card: card, index: index, title: artifact.title)
            } label: {
                row(symbol: "doc.text")
            }
            .buttonStyle(BlockButtonStyle())
        }
    }

    private func row(symbol: String) -> some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).foregroundStyle(Color.accentMark)
            Text(artifact.title).font(.subheadline.weight(.medium)).foregroundStyle(.ink).lineLimit(2)
            Spacer(minLength: 0)
        }
    }
}

/// A write-up or file, as text: Markdown drawn, anything else as written.
struct ArtifactView: View {
    @Environment(AppModel.self) private var model
    let card: Card
    let index: Int
    let title: String
    @State private var text: ArtifactText?
    @State private var failure: String?

    var body: some View {
        Group {
            if let text {
                ScrollView {
                    Group {
                        if text.path.map({ $0.hasSuffix(".md") || $0.hasSuffix(".txt") }) ?? true {
                            MarkdownView(text.text)
                        } else {
                            Text(text.text).font(.callout.monospaced())
                        }
                    }
                    .textSelection(.enabled)
                    .foregroundStyle(.ink)
                    .padding(20)
                }
                .background(.canvas)
                .toolbar {
                    ToolbarItem(placement: .topBarTrailing) {
                        ShareLink(item: text.text, subject: Text(text.title))
                    }
                }
            } else if let failure {
                ContentUnavailableView("Can't Open It", systemImage: "doc.questionmark", description: Text(failure))
            } else {
                ProgressView()
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .task {
            do {
                text = try await model.artifact(card, index)
            } catch {
                failure = error.localizedDescription
            }
        }
    }
}

#Preview {
    NavigationStack {
        CardDetailView(id: 5)
    }
    .environment(AppModel.preview())
}
