// What you can do with a card or a decision from its row (touch and hold) or its screen (⋯), as
// on the Mac's right-click menu (`CardMenu.svelte`): the quick actions first (done, ask or reply,
// later, not needed), quarantine, then putting it in another project, renaming its project, or
// saying what its project is part of. Pico remembers both, and where things from its source go.

import SwiftUI

/// Something a menu asks more about before it's done: when, why, or a name.
enum ItemAsk: Identifiable, Equatable {
    case later(Route)
    case notNeeded(Card)
    case move(Route, current: String?)
    case rename(String)
    case space(project: String, current: String?)
    case danger(Card)
    /// Say something about it without putting it away (developer mode).
    case feedback(Route)

    var id: String {
        switch self {
        case .later(let r): "later-\(r)"
        case .notNeeded(let c): "why-\(c.id)"
        case .move(let r, _): "move-\(r)"
        case .rename(let p): "rename-\(p)"
        case .space(let p, _): "space-\(p)"
        case .danger(let c): "danger-\(c.id)"
        case .feedback(let r): "feedback-\(r)"
        }
    }
}

/// A card's menu.
struct CardMenu: View {
    @Environment(AppModel.self) private var model
    @Environment(\.openURL) private var openURL
    let card: Card
    @Binding var ask: ItemAsk?
    /// Ask about it, or answer it in your words.
    let reply: () -> Void

    var body: some View {
        Button("Done", systemImage: "checkmark") { Task { await model.done(card) } }
        Button("Ask or Reply…", systemImage: "arrowshape.turn.up.left") { reply() }
        Button("Later…", systemImage: "clock") { ask = .later(.card(card.id)) }
        Button("Not Needed…", systemImage: "xmark.bin") { ask = .notNeeded(card) }
        if model.settings?.developer == true {
            Button("Feedback…", systemImage: "text.bubble.badge.plus") { ask = .feedback(.card(card.id)) }
        }
        if let reply = card.reply, reply.reactable, reply.sentAt == nil {
            Button("React ✅", systemImage: "checkmark.circle") { Task { await model.react(card) } }
        }
        Section {
            if card.danger != nil {
                if let source = card.source, source.fromId != nil {
                    Button("Always Treat \(source.from ?? "Them") as Adversarial", systemImage: "hand.raised") {
                        Task { await model.treatAsAdversarial(card) }
                    }
                }
                Button("Not an Attack", systemImage: "checkmark.shield") { Task { await model.markSafe(card) } }
            } else if card.source != nil {
                Button("It's an Attack…", systemImage: "exclamationmark.shield", role: .destructive) { ask = .danger(card) }
            }
        }
        ProjectMenu(route: .card(card.id), project: card.project, space: card.space, ask: $ask) { to in
            Task { await model.move(card, to: to) }
        }
        if let url = card.source?.url.flatMap(URL.init(string:)) {
            Button("Open in Slack", systemImage: "arrow.up.right.square") { openURL(url) }
        }
    }
}

/// A decision's menu.
struct DecisionMenu: View {
    @Environment(AppModel.self) private var model
    @Environment(\.openURL) private var openURL
    let decision: Decision
    @Binding var ask: ItemAsk?
    /// Ask about it, or answer it in your words.
    let reply: () -> Void

    var body: some View {
        Button("Ask or Answer in Your Words…", systemImage: "text.bubble") { reply() }
        Button("Later…", systemImage: "clock") { ask = .later(.decision(decision.decisionId)) }
        if model.settings?.developer == true {
            Button("Feedback…", systemImage: "text.bubble.badge.plus") { ask = .feedback(.decision(decision.decisionId)) }
        }
        ProjectMenu(route: .decision(decision.decisionId), project: decision.project, space: decision.space, ask: $ask) { to in
            Task { await model.move(decision, to: to) }
        }
        if let url = decision.source?.url.flatMap(URL.init(string:)) {
            Button("Open in Slack", systemImage: "arrow.up.right.square") { openURL(url) }
        }
    }
}

/// Move to another project, rename this one, or say what it's part of.
private struct ProjectMenu: View {
    @Environment(AppModel.self) private var model
    let route: Route
    let project: String?
    let space: String?
    @Binding var ask: ItemAsk?
    let move: (String) -> Void

    var body: some View {
        Section {
            Menu("Move To", systemImage: "folder") {
                ForEach(model.projects.filter { $0 != project }.prefix(8), id: \.self) { name in
                    Button(name) { move(name) }
                }
                Button("Another Project…", systemImage: "plus") { ask = .move(route, current: project) }
            }
            if let project {
                Button("Rename “\(project)”…", systemImage: "pencil") { ask = .rename(project) }
                Button(space.map { "“\(project)” Is Part of \($0)…" } ?? "What “\(project)” Is Part Of…", systemImage: "square.stack.3d.up") {
                    ask = .space(project: project, current: space)
                }
            }
        }
    }
}

extension View {
    /// Asks what an item's menu needs to know (when, why, a name), then does it. `done` runs
    /// once it's gone from your list (put off, put away).
    func itemAsks(_ ask: Binding<ItemAsk?>, done: @escaping () -> Void = {}) -> some View {
        modifier(ItemAsks(ask: ask, done: done))
    }
}

private struct ItemAsks: ViewModifier {
    @Environment(AppModel.self) private var model
    @Binding var ask: ItemAsk?
    let done: () -> Void
    @State private var text = ""

    func body(content: Content) -> some View {
        content
            .confirmationDialog("Bring it back", isPresented: shows { if case .later = $0 { true } else { false } }, titleVisibility: .visible) {
                if case .later(let route) = ask {
                    ForEach(LaterTime.choices()) { time in
                        Button(time.label) { later(route, time.at) }
                    }
                }
            }
            .alert(title, isPresented: shows { if case .later = $0 { false } else { true } }) {
                TextField(placeholder, text: $text)
                Button(confirm, role: isDanger ? .destructive : nil) { submit() }
                Button("Cancel", role: .cancel) {}
            } message: {
                Text(message)
            }
            .onChange(of: ask) { _, now in
                text = prefill(now)
                if case .feedback = now { Task { await model.loadFeedback() } }
            }
    }

    /// Whether `ask` is one `kind` says.
    private func shows(_ kind: @escaping (ItemAsk) -> Bool) -> Binding<Bool> {
        Binding(get: { ask.map(kind) ?? false }, set: { if !$0 { ask = nil } })
    }

    private var isDanger: Bool {
        if case .danger = ask { true } else { false }
    }

    private func prefill(_ ask: ItemAsk?) -> String {
        switch ask {
        case .rename(let p): p
        case .space(_, let current): current ?? ""
        default: ""
        }
    }

    private var title: LocalizedStringKey {
        switch ask {
        case .notNeeded: "Not needed"
        case .move: "Move to a project"
        case .rename(let p): "Rename “\(p)”"
        case .space(let p, _): "What is “\(p)” part of?"
        case .danger: "It's an attack?"
        case .feedback: "Feedback"
        default: ""
        }
    }

    private var placeholder: LocalizedStringKey {
        switch ask {
        case .notNeeded: "Why? (not mine, already done…)"
        case .move: "Project"
        case .rename: "New name"
        case .space: "A space (Example), or nothing"
        case .danger: "Why? (optional)"
        case .feedback: "What's off, or what you'd want"
        default: ""
        }
    }

    private var confirm: LocalizedStringKey {
        switch ask {
        case .notNeeded: "Put Away"
        case .move: "Move"
        case .rename: "Rename"
        case .space: "Save"
        case .danger: "Quarantine"
        case .feedback: "Keep"
        default: "OK"
        }
    }

    private var message: LocalizedStringKey {
        switch ask {
        case .notNeeded: "Say why, if you like: Pico learns from it."
        case .move: "Pico learns where things from its source belong."
        case .rename: "Everywhere, from now on."
        case .space: "Projects in the same space show together (Example › storefront). Empty takes it out."
        case .danger: "It goes to quarantine: Pico doesn't read or act on it."
        case .feedback(let r): LocalizedStringKey(model.feedback.first { $0.about == r.key }.map { "It stays up. Kept to go over later. Last time: “\($0.said)”" } ?? "It stays up. Kept, with the card as it is, to go over later.")
        default: ""
        }
    }

    private func later(_ route: Route, _ until: Date) {
        Task {
            switch route {
            case .card(let id):
                if let card = model.brief?.cards.first(where: { $0.id == id }) { await model.later(card, until: until) }
            case .decision(let id):
                if let decision = model.brief?.needsYou.first(where: { $0.decisionId == id }) { await model.later(decision, until: until) }
            default:
                return
            }
            done()
        }
    }

    private func submit() {
        let text = text
        guard let ask else { return }
        Task {
            switch ask {
            case .notNeeded(let card):
                await model.notNeeded(card, why: text)
                done()
            case .move(.card(let id), _):
                if let card = model.brief?.cards.first(where: { $0.id == id }) { await model.move(card, to: text) }
            case .move(.decision(let id), _):
                if let decision = model.brief?.needsYou.first(where: { $0.decisionId == id }) { await model.move(decision, to: text) }
            case .rename(let from):
                await model.renameProject(from, to: text)
            case .space(let project, _):
                await model.setSpace(project, text)
            case .danger(let card):
                await model.markDanger(card, why: text)
            case .feedback(let route):
                await model.addFeedback(route.key ?? "", said: text)
            default:
                break
            }
        }
    }
}

/// Ask about something, or answer it in your words, from its screen: a card's goes to Pico with
/// the card as context (and the card goes); a decision's question goes to its chat, anything
/// else is the answer.
struct ReplySheet: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let route: Route
    let title: String
    /// It went: the card or decision is settled (not just asked about).
    let settled: () -> Void
    @State private var text = ""
    @State private var sending = false
    @FocusState private var focused: Bool

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 14) {
                Label(title, systemImage: "arrowshape.turn.up.left")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.muted)
                    .lineLimit(2)
                TextField(placeholder, text: $text, axis: .vertical)
                    .lineLimit(3...10)
                    .focused($focused)
                    .tint(Color.accentMark)
                    .padding(14)
                    .background(.raised, in: .rect(cornerRadius: 14))
                    .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
                    .accessibilityIdentifier("reply-field")
                    .suggestions(for: $text, edge: .bottom)
                Spacer(minLength: 0)
            }
            .padding(20)
            .background(.canvas)
            .navigationTitle(isDecision ? "Ask or Answer" : "Ask or Reply")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", systemImage: "xmark") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Send", systemImage: "arrow.up") { send() }
                        .disabled(sending || text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            }
            .onAppear { focused = true }
        }
        .presentationDetents([.medium, .large])
    }

    private var isDecision: Bool {
        if case .decision = route { true } else { false }
    }

    private var placeholder: LocalizedStringKey {
        isDecision ? "Ask about it, or say what to do instead" : "Ask about it, or say what to do"
    }

    private func send() {
        let text = text
        Task {
            sending = true
            defer { sending = false }
            switch route {
            case .card(let id):
                guard let card = model.brief?.cards.first(where: { $0.id == id }) else { return }
                if await model.reply(to: card, text) {
                    dismiss()
                    if !card.keep { settled() }
                }
            case .decision(let id):
                guard let decision = model.brief?.needsYou.first(where: { $0.decisionId == id }) else { return }
                switch await model.respond(to: decision, text) {
                case .asked: dismiss()
                case .answered:
                    dismiss()
                    settled()
                case .failed: break
                }
            default:
                break
            }
        }
    }
}
