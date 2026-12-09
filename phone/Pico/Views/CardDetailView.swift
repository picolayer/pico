// A card, whole: what happened, the proof, the reply drafted for you, and what to do next.

import SwiftUI

struct CardDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @Environment(\.stepOn) private var stepOn
    let id: Int
    @State private var ask: ItemAsk?
    /// The card to show once this one's handled.
    @State private var upcoming: Route?
    @State private var replying = false

    var body: some View {
        if let card = model.brief?.cards.first(where: { $0.id == id }) {
            content(card)
                .nextCard(after: .card(id), into: $upcoming)
                .goingOnTop()
                .onAppear {
                    model.markOpened("c\(id)")
                    model.looking(at: AttentionTarget(cardId: id, taskId: card.taskId))
                }
                .onDisappear {
                    model.looking(at: nil)
                    model.closed("c\(id)")
                }
        } else {
            ContentUnavailableView("Put Away", systemImage: "checkmark.circle", description: Text("This card isn't up any more."))
        }
    }

    private func content(_ card: Card) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                header(card)
                if let danger = card.danger {
                    QuarantineBanner(card: card, why: danger)
                }
                if let body = card.body, !body.isEmpty {
                    MarkdownView(body, title: card.title)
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
                    ReplySection(card: card, reply: reply) { leave() }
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
                    CardMenu(card: card, ask: $ask) { replying = true }
                }
                .accessibilityIdentifier("card-more")
            }
            ToolbarItem(placement: .bottomBar) {
                Button { ask = .later(.card(card.id)) } label: {
                    Label("Later", systemImage: "clock").labelStyle(.titleAndIcon)
                }
            }
            ToolbarSpacer(.flexible, placement: .bottomBar)
            ToolbarItem(placement: .bottomBar) {
                Button { replying = true } label: {
                    Label("Reply", systemImage: "arrowshape.turn.up.left").labelStyle(.titleAndIcon)
                }
                .accessibilityLabel("Ask or Reply")
            }
            ToolbarSpacer(.flexible, placement: .bottomBar)
            ToolbarItem(placement: .bottomBar) {
                Button {
                    Task {
                        await model.done(card)
                        leave()
                    }
                } label: {
                    Label("Done", systemImage: "checkmark").labelStyle(.titleAndIcon)
                }
            }
        }
        .itemAsks($ask) { dismiss() }
        .sheet(isPresented: $replying) {
            ReplySheet(route: .card(card.id), title: card.title) { dismiss() }
        }
    }

    private func header(_ card: Card) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            if let source = card.source {
                SourceLink(source: source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                if card.danger != nil {
                    DangerMark()
                } else {
                    PriorityMark(priorities: InboxSettings.shared.priorities, of: card.priority)
                }
                Text(card.title)
                    .font(.title3.weight(.bold))
                    .foregroundStyle(.ink)
                    .fixedSize(horizontal: false, vertical: true)
            }
            HStack(spacing: 8) {
                ChipsLine(project: card.project, space: card.space, refs: card.refs, people: model.people(in: .card(card)))
                Spacer(minLength: 0)
                DevId(id: "c\(card.id)")
                if let task = card.taskId { DevId(id: "t\(task)") }
            }
        }
    }
}

extension Card {
    /// Its links, less those a PR or issue chip already opens, and the message it's about (that
    /// opens from its own mark).
    var otherLinks: [URL] {
        let covered = Set(refs.compactMap(\.url))
        let message = (reply?.url ?? source?.url).flatMap(URL.init(string:))
        return links.filter { !covered.contains($0) }.compactMap(URL.init(string:))
            .filter { url in !(message.map { samePage(url, $0) } ?? false) }
    }
}

/// The same page, whatever its query says (a Slack message, with or without its thread).
private func samePage(_ a: URL, _ b: URL) -> Bool {
    a.host() == b.host() && a.path() == b.path()
}

/// It looks like an attack: why, and what to do about it (as the Mac's options).
private struct QuarantineBanner: View {
    @Environment(AppModel.self) private var model
    let card: Card
    let why: String

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Label {
                Text("Looks like an attack: \(why)")
            } icon: {
                DangerMark()
            }
            .font(.subheadline.weight(.medium))
            .foregroundStyle(.red)
            Text("It's in quarantine: Pico doesn't read it or act on it.")
                .font(.footnote)
                .foregroundStyle(.muted)
            VStack(alignment: .leading, spacing: 8) {
                if let source = card.source, source.fromId != nil {
                    Button("Always treat \(source.from ?? "them") as adversarial") {
                        Task { await model.treatAsAdversarial(card) }
                    }
                    .buttonStyle(OutlineButtonStyle())
                }
                Button("Not an attack") { Task { await model.markSafe(card) } }
                    .buttonStyle(OutlineButtonStyle())
            }
            .lineLimit(1)
            .minimumScaleFactor(0.8)
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.red.opacity(0.08), in: .rect(cornerRadius: 14))
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(Color.red.opacity(0.3), lineWidth: 1))
    }
}

/// Where it came from: who said it, which opens a DM with them, and where, which opens the
/// message itself (in Slack, when there's a link to it).
struct SourceLink: View {
    @Environment(\.openURL) private var openURL
    let source: CardSource

    var body: some View {
        let message = source.url.flatMap(URL.init(string:))
        let person = SlackLink.places(source).person
        HStack(spacing: 6) {
            SourceLine.Mark(via: source.via)
            if let from = source.from, !from.isEmpty {
                if let person {
                    Button(from) { openURL(person) }
                        .fontWeight(.semibold)
                        .foregroundStyle(.ink)
                        .accessibilityLabel("\(from), on \(source.via.capitalized)")
                        .accessibilityHint("Opens a DM with them")
                        .accessibilityIdentifier("source-person")
                } else {
                    Text(from)
                }
                if !source.place.isEmpty { Text("·").accessibilityHidden(true) }
            }
            if !source.place.isEmpty || message != nil {
                if let message {
                    Button { openURL(message) } label: {
                        HStack(spacing: 4) {
                            Text(source.place.isEmpty ? String(localized: "the message") : source.place)
                            Image(systemName: "arrow.up.right")
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(.dim)
                        }
                    }
                    .accessibilityLabel(source.place.isEmpty ? Text("The message") : Text("In \(source.place)"))
                    .accessibilityHint("Opens the message in Slack")
                    .accessibilityIdentifier("source-message")
                } else {
                    Text(source.place)
                }
            }
        }
        .buttonStyle(.plain)
        .lineLimit(1)
        .font(.footnote)
        .foregroundStyle(.muted)
    }
}

/// A reply drafted in your voice: change it if you like (your changes stay while the card's up),
/// then send it, send it and start the work it hands you, or answer with ✅ instead. Nothing goes
/// out until you say so.
private struct ReplySection: View {
    @Environment(AppModel.self) private var model
    let card: Card
    let reply: ReplyDraft
    let sent: () -> Void
    @State private var confirming: Confirm?
    @State private var sending = false

    private enum Confirm: Identifiable {
        case sendAndStart(Int), react
        var id: String { "\(self)" }
    }

    var body: some View {
        DetailSection(title: "Reply to \(reply.recipient)") {
            VStack(alignment: .leading, spacing: 12) {
                if !reply.isChannelPost {
                    SlackMessage(text: reply.said)
                }
                if let failed = reply.failed {
                    Label("Didn't go out: \(failed)", systemImage: "exclamationmark.triangle.fill")
                        .font(.footnote)
                        .foregroundStyle(.red)
                        .accessibilityIdentifier("reply-failed")
                }
                TextField("Reply", text: draft, axis: .vertical)
                    .lineLimit(3...12)
                    .tint(Color.accentMark)
                    .foregroundStyle(.ink)
                    .padding(14)
                    .background(.raised, in: .rect(cornerRadius: 14))
                    .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
                    .accessibilityIdentifier("reply-draft")
                    .suggestions(for: draft, edge: .bottom)
                if let first {
                    Button {
                        confirming = .sendAndStart(first.index)
                    } label: {
                        Text(sending ? "Sending…" : "Send and \(first.step.label.prefix(1).lowercased() + first.step.label.dropFirst())")
                    }
                    .buttonStyle(PrimaryButtonStyle())
                    .disabled(!ready)
                }
                HStack(spacing: 8) {
                    Button {
                        // No "are you sure": it waits a few seconds on the Mac, and Undo stops it.
                        go { await model.send(card, text: draft.wrappedValue) }
                    } label: {
                        Text(sending && first == nil ? "Sending…" : "Send")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(first == nil ? AnyButtonStyle(PrimaryButtonStyle()) : AnyButtonStyle(OutlineButtonStyle()))
                    .disabled(!ready)
                    if reply.reactable {
                        Button("React ✅") { confirming = .react }
                            .buttonStyle(OutlineButtonStyle())
                            .disabled(sending)
                            .accessibilityHint("Answers \(reply.to)'s message with a reaction instead of a reply")
                    }
                }
            }
        }
        .confirmationDialog(question, isPresented: Binding(get: { confirming != nil }, set: { if !$0 { confirming = nil } }), titleVisibility: .visible, presenting: confirming) { what in
            switch what {
            case .sendAndStart(let index):
                Button("Send, Then Start It") { go { await model.sendAndStart(card, text: draft.wrappedValue, step: index) } }
            case .react:
                Button("React ✅ as You") {
                    go {
                        await model.react(card)
                        return true
                    }
                }
            }
        }
    }

    private var question: String {
        switch confirming {
        case .react: String(localized: "React ✅ to \(reply.to)'s message?")
        default: String(localized: "Send this to \(reply.recipient)?")
        }
    }

    /// With a reply to send and work to start (someone handed you a problem), both in one tap.
    private var first: (index: Int, step: NextStep)? {
        card.actions.enumerated().first { $0.element.instructions != nil && $0.element.taken == nil }.map { ($0.offset, $0.element) }
    }

    private var ready: Bool {
        !sending && !draft.wrappedValue.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private func go(_ work: @escaping () async -> Bool) {
        Task {
            sending = true
            defer { sending = false }
            if await work() {
                model.replyEdits[card.id] = nil
                sent()
            }
        }
    }

    private var draft: Binding<String> {
        // What you sent it as comes back when you undo it, or it didn't go (from either device).
        Binding(get: { model.replyEdits[card.id] ?? reply.edited ?? reply.draft }, set: { model.replyEdits[card.id] = $0 })
    }
}

/// A button style chosen at run time.
struct AnyButtonStyle: ButtonStyle {
    private let make: (Configuration) -> AnyView

    init(_ style: some ButtonStyle) {
        make = { AnyView(style.makeBody(configuration: $0)) }
    }

    func makeBody(configuration: Configuration) -> some View { make(configuration) }
}

/// The next steps a card suggests: one tap starts each; ⓘ reads what it will do first.
private struct StepsView: View {
    @Environment(AppModel.self) private var model
    let card: Card
    @State private var started: Set<Int> = []
    @State private var reading: Int?
    /// Steps ticked to do together.
    @State private var chosen: Set<Int> = []
    @State private var doing = false

    var body: some View {
        let several = card.actions.indices.filter(joinable).count >= 2
        // Only what's still there and can still be done.
        let picked = chosen.filter(joinable).sorted()
        VStack(spacing: 8) {
            ForEach(Array(card.actions.enumerated()), id: \.offset) { index, step in
                HStack(spacing: 0) {
                    if several {
                        tick(index, step)
                    }
                    if step.isLink, let url = step.url.flatMap(URL.init(string:)) {
                        Link(destination: url) {
                            StepLabel(step: step, symbol: "arrow.up.right.square", state: .open)
                        }
                        .buttonStyle(BlockButtonStyle())
                    } else {
                        Button {
                            Task {
                                if await model.act(card, step: index) { started.insert(index) }
                            }
                        } label: {
                            StepLabel(step: step, symbol: step.after == nil ? "play.circle.fill" : "clock.badge", state: state(step, index))
                        }
                        .buttonStyle(BlockButtonStyle())
                        .disabled(state(step, index) != .open)
                    }
                    if step.instructions != nil {
                        Button {
                            reading = index
                        } label: {
                            Image(systemName: "info.circle")
                                .foregroundStyle(.muted)
                                .frame(width: 44, height: 44)
                                .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel("What “\(step.label)” will do")
                    }
                }
            }
            if !picked.isEmpty {
                HStack(spacing: 12) {
                    Button {
                        Task { await doTogether(picked) }
                    } label: {
                        Label(picked.count == 1 ? "Do “\(card.actions[picked[0]].label)”" : "Do These \(picked.count)", systemImage: "checklist")
                            .lineLimit(1)
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(doing)
                    .accessibilityIdentifier("steps-together")
                    Button("Clear") { chosen = [] }
                        .buttonStyle(.bordered)
                    Spacer(minLength: 0)
                }
                .controlSize(.small)
                .padding(.leading, 44)
                .padding(.top, 2)
            }
        }
        .animation(.snappy, value: picked)
        .sheet(item: Binding(get: { reading.map(StepIndex.init) }, set: { reading = $0?.index })) { at in
            StepSheet(card: card, index: at.index, started: state(card.actions[at.index], at.index) != .open) {
                started.insert(at.index)
            }
        }
    }

    /// The box to tick a step with, to do it with others; room for one by a step that can't be.
    @ViewBuilder
    private func tick(_ index: Int, _ step: NextStep) -> some View {
        if joinable(index) {
            let on = chosen.contains(index)
            Button {
                if on { chosen.remove(index) } else { chosen.insert(index) }
            } label: {
                Image(systemName: on ? "checkmark.square.fill" : "square")
                    .foregroundStyle(on ? AnyShapeStyle(Color.accentMark) : AnyShapeStyle(.dim))
                    .frame(width: 44, height: 44)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Pick “\(step.label)”")
            .accessibilityValue(on ? Text("Picked") : Text(""))
            .accessibilityAddTraits(on ? .isSelected : [])
            .accessibilityHint("To do it with others")
        } else {
            Color.clear.frame(width: 44, height: 44).accessibilityHidden(true)
        }
    }

    /// Can be done together with others: a step to start (not a page to open) that isn't done.
    private func joinable(_ index: Int) -> Bool {
        let step = card.actions[index]
        return !step.isLink && state(step, index) == .open
    }

    /// Start the ticked steps, one after another.
    private func doTogether(_ steps: [Int]) async {
        doing = true
        chosen = []
        for index in steps {
            if await model.act(card, step: index) { started.insert(index) }
        }
        doing = false
    }

    private func state(_ step: NextStep, _ index: Int) -> StepLabel.State {
        if started.contains(index) { return .started }
        guard let taken = step.taken else { return .open }
        return taken.status == .done ? .doneAlready(taken.at) : .beingDone
    }
}

private struct StepIndex: Identifiable {
    let index: Int
    var id: Int { index }
}

private struct StepLabel: View {
    enum State: Equatable {
        case open, started, beingDone
        case doneAlready(Date?)
    }

    let step: NextStep
    let symbol: String
    let state: State

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            Image(systemName: state == .open ? symbol : "checkmark.circle.fill")
                .foregroundStyle(state == .open ? AnyShapeStyle(Color.accentMark) : AnyShapeStyle(.green))
            VStack(alignment: .leading, spacing: 3) {
                Text(step.label).font(.subheadline.weight(.semibold)).foregroundStyle(.ink)
                    .strikethrough(state != .open && state != .started, color: .dim)
                if let detail = step.detail ?? step.instructions?.split(separator: "\n").first.map(String.init) {
                    Text(detail).font(.footnote).foregroundStyle(.muted).lineLimit(2)
                }
                if let after = step.after {
                    Text("Once \(after)").font(.footnote).foregroundStyle(.muted)
                }
                switch state {
                case .open: EmptyView()
                case .started: Text("Started").font(.footnote).foregroundStyle(.green)
                case .beingDone: Text("Already being done").font(.footnote).foregroundStyle(.muted)
                case .doneAlready(let at):
                    if let at {
                        Text("Already done \(at, format: .relative(presentation: .named)), after this card went up").font(.footnote).foregroundStyle(.muted)
                    } else {
                        Text("Already done, after this card went up").font(.footnote).foregroundStyle(.muted)
                    }
                }
            }
            Spacer(minLength: 0)
        }
    }
}

/// What a step will do, whole, before you start it.
private struct StepSheet: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let card: Card
    let index: Int
    let started: Bool
    let start: () -> Void

    var body: some View {
        let step = card.actions[index]
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 18) {
                    Text("From “\(card.title)”")
                        .font(.footnote)
                        .foregroundStyle(.muted)
                    if let detail = step.detail {
                        Text(detail).foregroundStyle(.ink)
                    }
                    if let instructions = step.instructions {
                        DetailSection(title: "What it will do") {
                            MarkdownView(instructions).foregroundStyle(.ink)
                        }
                    }
                    if let url = step.url.flatMap(URL.init(string:)) {
                        LinkRow(url: url)
                    }
                }
                .padding(20)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .background(.canvas)
            .navigationTitle(step.label)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Close", systemImage: "xmark") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button(started ? "Started" : "Start") {
                        Task {
                            if await model.act(card, step: index) {
                                start()
                                dismiss()
                            }
                        }
                    }
                    .disabled(started)
                }
            }
        }
        .presentationDetents([.medium, .large])
    }
}

/// Something the work made for you to read: opens in a reader, or on the web.
private struct ArtifactLink: View {
    let card: Card
    let index: Int
    let artifact: Artifact

    var body: some View {
        if artifact.path == nil, let url = artifact.url.flatMap(URL.init(string:)) {
            let claude = LinkName.of(url.absoluteString)?.kind == .artifact
            Link(destination: url) { row(symbol: claude ? "asterisk" : "safari", tint: claude ? .claude : Color.accentMark) }
                .buttonStyle(BlockButtonStyle())
        } else {
            NavigationLink {
                ArtifactView(card: card, index: index, title: artifact.title)
            } label: {
                row(symbol: "doc.text", tint: Color.accentMark)
            }
            .buttonStyle(BlockButtonStyle())
        }
    }

    private func row(symbol: String, tint: Color) -> some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).foregroundStyle(tint)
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
                    VStack(alignment: .leading, spacing: 12) {
                        if let path = text.path {
                            Text(path)
                                .font(.caption.monospaced())
                                .foregroundStyle(.dim)
                                .lineLimit(1)
                                .truncationMode(.middle)
                        }
                        Group {
                            if text.path.map({ $0.hasSuffix(".md") || $0.hasSuffix(".txt") }) ?? true {
                                MarkdownView(text.text, title: text.title)
                            } else {
                                Text(text.text).font(.callout.monospaced())
                            }
                        }
                        .textSelection(.enabled)
                        .foregroundStyle(.ink)
                    }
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

/// What someone wrote in Slack (what a reply answers), with Slack's bold, italic and struck-through
/// text as such: its first lines, and a button for the rest, so a long one doesn't push the reply
/// out of sight. As on the Mac (`LongText.svelte`).
struct SlackMessage: View {
    let text: String
    /// The most lines it shows until you ask for all of it.
    var lines = 8
    @State private var whole = false
    /// How tall it is all there, and as shown.
    @State private var full: CGFloat = 0
    @State private var shown: CGFloat = 0

    private var styled: AttributedString { Inline.text(Inline.slack(text)) }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(styled)
                .lineLimit(whole ? nil : lines)
                .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { shown = $0 }
                .background(alignment: .topLeading) {
                    Text(styled)
                        .fixedSize(horizontal: false, vertical: true)
                        .hidden()
                        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { full = $0 }
                }
                .accessibilityIdentifier("slack-message")
            if whole || full > shown + 1 {
                Button(whole ? "Show Less" : "Show the Whole Message") {
                    withAnimation(.snappy) { whole.toggle() }
                }
                .font(.footnote.weight(.medium))
                .foregroundStyle(.dim)
                .buttonStyle(.plain)
                .accessibilityIdentifier("slack-message-more")
            }
        }
        .font(.subheadline)
        .foregroundStyle(.muted)
        .padding(.leading, 12)
        .overlay(alignment: .leading) {
            Capsule().fill(.hairlineStrong).frame(width: 3)
        }
    }
}

extension CardDetailView {
    /// Handled: the next card in this one's place (when the display options say so), or back to
    /// the list.
    fileprivate func leave() {
        if InboxSettings.shared.display.openNext, let stepOn, let upcoming { stepOn(upcoming) } else { dismiss() }
    }
}
