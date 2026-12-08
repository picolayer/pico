// The app once linked, laid out like the Mac's panel: the prompt first (at the bottom, in reach
// of your thumb), what you just asked right over it, and cards, tasks, history and chat a tap
// apart at the top.

import SwiftUI
import UIKit

enum HomeTab: String, CaseIterable, Identifiable {
    case cards, tasks, history, chat

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .cards: "Cards"
        case .tasks: "Tasks"
        case .history: "History"
        case .chat: "Chat"
        }
    }
}

/// Where a row takes you.
enum Route: Hashable {
    case card(Int)
    case decision(Int)
    case task(Int)
    /// Something from history, by its key (`c5`, `d12`).
    case history(String)
}

struct MainView: View {
    @Environment(AppModel.self) private var model
    @SceneStorage("home.tab") private var tab = HomeTab.cards
    /// What you're typing: kept across launches (the scene's), and when the app is quit (put by
    /// when it goes to the background, brought back when there's none). A sent one goes.
    @SceneStorage("home.draft") private var draft = ""
    @Environment(\.scenePhase) private var phase
    static let draftKey = "home.draft"
    @FocusState private var typing: Bool
    @State private var settings: SettingsPage?
    @State private var path: [Route] = []
    /// A task looked at without leaving what you're reading (`t24`, a request's chip).
    @State private var peek: PeekedTask?
    /// Focus the prompt once the sheet over it has closed.
    @State private var typeOnceClosed = false
    /// Made-up data started from the same place, once.
    @State private var startedFresh = false

    var body: some View {
        NavigationStack(path: $path) {
            page
                .connectionBanner()
                .toolbarVisibility(.hidden, for: .navigationBar)
                .safeAreaBar(edge: .top) { header }
                // An inset, not a bar: in `safeAreaBar` the field never hears that it should let go
                // of the keyboard, so it stayed up after sending.
                .safeAreaInset(edge: .bottom) { prompt }
                .navigationDestination(for: Route.self) { route in
                    switch route {
                    case .card(let id): CardDetailView(id: id)
                    case .decision(let id): DecisionDetailView(id: id)
                    case .task(let id): TaskDetailView(id: id)
                    case .history(let key): HistoryDetailView(key: key)
                    }
                }
        }
        .sheet(item: $settings, onDismiss: sheetClosed) { page in SettingsView(start: page) }
        .sheet(item: $peek, onDismiss: sheetClosed) { task in
            TaskPeek(id: task.id) { path.append(.task($0)) }
        }
        .onChange(of: phase) { _, now in
            if now != .active { UserDefaults.standard.set(draft, forKey: Self.draftKey) }
        }
        .onAppear {
            if model.sample {
                // Made-up data (UI tests): the same start each time, whatever the last run left
                // (once: it appears again when the camera over it closes).
                guard !startedFresh else { return }
                startedFresh = true
                tab = .cards
                draft = ""
            } else if draft.isEmpty, let kept = UserDefaults.standard.string(forKey: Self.draftKey) {
                draft = kept
            }
        }
        // `t24` in what Pico says shows the task; a Slack link opens in the Slack app.
        .environment(\.openURL, OpenURLAction { url in
            if let route = Route(url) {
                open(route)
                return .handled
            }
            guard url.host()?.hasSuffix(".slack.com") == true else { return .systemAction }
            Task { await openInSlack(url) }
            return .handled
        })
        // How much usage is left, looked at again every minute while connected.
        .task(id: model.connection == .live) {
            while model.connection == .live, !Task.isCancelled {
                await model.loadUsage()
                try? await Task.sleep(for: .seconds(60))
            }
        }
        .sensoryFeedback(.success, trigger: model.successes)
        // `pico://ask` (a shortcut, the Action button), what the camera took waiting in the
        // prompt: back here from wherever you were (Settings, a card), straight to typing.
        .onChange(of: model.wantsPrompt) { home(typing: true) }
        // What you asked with the camera: back here, to see it answered.
        .onChange(of: model.wantsHome) { home(typing: false) }
        // A notification tapped: straight to what it's about.
        .onChange(of: model.opening, initial: true) { _, route in
            guard let route else { return }
            settings = nil
            path = [route]
            model.opening = nil
        }
        // A card answering what you just asked: it opens, unless you're doing something else
        // (reading, typing, in Settings); then it's the request's chip.
        .onChange(of: model.answering) { _, route in
            guard let route else { return }
            model.answering = nil
            if path.isEmpty, settings == nil, peek == nil, !typing { path = [route] }
        }
        .alert("Something went wrong", isPresented: problem) {
            if let again = model.tryAgain {
                Button("Try Again") { Task { await again() } }
            }
            Button("OK", role: .cancel) {}
        } message: {
            Text(model.problem ?? "")
        }
    }

    /// Back to the home screen from wherever you are: Settings and a task you were looking at
    /// close, a card you'd opened goes back. Then the prompt, focused, if `typing` (once a sheet
    /// has gone: a field under a closing sheet doesn't take focus).
    private func home(typing focus: Bool) {
        let covered = settings != nil || peek != nil
        settings = nil
        peek = nil
        path = []
        guard focus else { return }
        if covered {
            typeOnceClosed = true
        } else {
            typing = true
        }
    }

    /// A sheet closed: the prompt, if that's what it was closed for.
    private func sheetClosed() {
        guard typeOnceClosed else { return }
        typeOnceClosed = false
        typing = true
    }

    private var page: some View {
        Group {
            switch tab {
            case .cards: CardsView()
            case .tasks: TasksView()
            case .history: HistoryView()
            case .chat: ChatView()
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(.canvas)
        .scrollDismissesKeyboard(.interactively)
        .dismissesKeyboard($typing)
    }

    // MARK: The tabs

    private var header: some View {
        tabs
            .dismissesKeyboard($typing)
    }

    private var tabs: some View {
        HStack(spacing: 12) {
            ScrollView(.horizontal) {
                HStack(spacing: 18) {
                    ForEach(HomeTab.allCases) { item in
                        TabButton(title: item.title, count: count(item), selected: tab == item) {
                            tab = item
                        }
                        .accessibilityIdentifier("tab-\(item.rawValue)")
                    }
                }
                .padding(.horizontal, 20)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            Button {
                settings = .main
            } label: {
                Image(systemName: "gearshape")
                    .font(.body.weight(.medium))
                    .frame(width: 22, height: 22)
            }
            .buttonStyle(.glass)
            .buttonBorderShape(.circle)
            .overlay {
                UsageRing(usage: model.usage, shows: Appearance.shared.usageShows).padding(-3)
            }
            .overlay(alignment: .topTrailing) {
                if case .offline = model.connection {
                    Circle().fill(.orange).frame(width: 9, height: 9).offset(x: 1, y: -1)
                }
            }
            .contextMenu {
                Button("Usage", systemImage: "gauge.with.dots.needle.33percent") { settings = .usage }
            }
            .accessibilityLabel("Settings")
            .accessibilityValue(UsageRing.spoken(model.usage, shows: Appearance.shared.usageShows).map { Text($0) } ?? Text(""))
            .accessibilityAction(named: "Usage") { settings = .usage }
            .padding(.trailing, 16)
        }
        .padding(.vertical, 4)
    }

    private func count(_ item: HomeTab) -> Int? {
        guard let brief = model.brief else { return nil }
        let n = switch item {
        case .cards: brief.needsYou.count + brief.cards.count
        case .tasks: brief.inProgress.count + brief.blocked.count
        case .history, .chat: 0
        }
        return n > 0 ? n : nil
    }

    // MARK: The prompt

    private var prompt: some View {
        GlassEffectContainer(spacing: 10) {
            VStack(spacing: 10) {
                // A reply you sent waits a few seconds on the Mac before it goes: Undo, until then.
                ForEach(model.brief?.sending ?? []) { card in
                    SendingPill(card: card) { Task { await model.undoSend(card) } }
                }
                // Chat shows what you asked in its place already.
                if tab != .chat {
                    RequestsView(open: open) { tab = .chat }
                }
                if let route = model.replyingTo, let title = title(route) {
                    ReplyPill(title: title) { model.replyingTo = nil }
                }
                LinksStrip(text: draft)
                AttachmentsStrip()
                Composer(
                    text: $draft,
                    placeholder: model.replyingTo == nil ? Placeholder.now() : String(localized: "Ask about it, or say what to do instead…"),
                    focus: $typing,
                    busy: model.attaching,
                    sendsEmpty: !model.attachments.isEmpty && model.replyingTo == nil,
                    leading: { AddMenu() },
                    trailing: { AccessMenu() },
                    send: send
                )
                .suggestions(for: $draft)
                .onChange(of: draft) { old, new in
                    if !new.isEmpty, new != old { model.attention.typed() }
                }
            }
        }
        .padding(.horizontal, 12)
        .padding(.bottom, 6)
        .animation(.smooth, value: model.requests)
        .animation(.smooth, value: model.attachments)
        .animation(.smooth, value: LinksStrip.links(in: draft))
        .animation(.smooth, value: model.replyingTo)
        .animation(.smooth, value: model.brief?.sending)
    }

    private func send() {
        let text = draft
        draft = ""
        let to = model.replyingTo
        model.replyingTo = nil
        // Your writing time: to the card or decision it replies to (a message: once it's sent).
        switch to {
        case .card(let id): model.attention.wrote(AttentionTarget(cardId: id))
        case .decision(let id):
            let taskId = model.brief?.needsYou.first { $0.decisionId == id }?.taskId
            model.attention.wrote(AttentionTarget(taskId: taskId, decisionId: id))
        default: break
        }
        Task {
            switch to {
            case .card(let id):
                if let card = model.brief?.cards.first(where: { $0.id == id }) {
                    _ = await model.reply(to: card, text)
                } else {
                    await model.say(text)
                }
            case .decision(let id):
                if let decision = model.brief?.needsYou.first(where: { $0.decisionId == id }) {
                    // A question about it: its chat has the answer.
                    if await model.respond(to: decision, text) == .asked { path = [.decision(id)] }
                } else {
                    await model.say(text)
                }
            default:
                await model.say(text)
            }
        }
    }

    /// What the prompt is replying to, by its title.
    private func title(_ route: Route) -> String? {
        switch route {
        case .card(let id): model.brief?.cards.first { $0.id == id }?.title
        case .decision(let id): model.brief?.needsYou.first { $0.decisionId == id }?.headline
        default: nil
        }
    }

    /// Show `route`: a task over what you're reading, anything else in full.
    private func open(_ route: Route) {
        settings = nil
        if case .task(let id) = route {
            peek = PeekedTask(id: id)
        } else {
            path.append(route)
        }
    }

    /// A Slack link in the Slack app (a DM, a message), or in the browser without it.
    private func openInSlack(_ url: URL) async {
        if let app = await model.slackApp(url), await UIApplication.shared.open(app) { return }
        await UIApplication.shared.open(url)
    }

    private var problem: Binding<Bool> {
        Binding(get: { model.problem != nil }, set: { if !$0 { model.problem = nil } })
    }
}

/// A task shown over what you're reading.
struct PeekedTask: Identifiable {
    let id: Int
}

/// A reply you sent, on its way: who to, how long until it goes, and Undo.
struct SendingPill: View {
    let card: Card
    let undo: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Image(systemName: "paperplane")
                .foregroundStyle(.dim)
            TimelineView(.periodic(from: .now, by: 1)) { context in
                Text(Self.line(card, at: context.date))
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(.ink)
                    .monospacedDigit()
                    .lineLimit(1)
            }
            Spacer(minLength: 0)
            Button("Undo", action: undo)
                .font(.footnote.weight(.semibold))
                .tint(Color.accentMark)
                .buttonStyle(.borderless)
                .padding(.horizontal, 8)
                .frame(minHeight: 24)
                .accessibilityLabel("Undo sending to \(card.reply?.recipient ?? card.title)")
        }
        .padding(.leading, 14)
        .padding(.trailing, 6)
        .padding(.vertical, 6)
        .glassEffect(in: .capsule)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("sending-pill")
    }

    /// "Sending to Anna in #eng in 4 s", then "Sending to Anna in #eng…" once it's due.
    static func line(_ card: Card, at now: Date) -> String {
        let to = card.reply?.recipient ?? card.title
        let left = Int((card.reply?.sendsAt?.timeIntervalSince(now) ?? 0).rounded(.up))
        return left > 0 ? String(localized: "Sending to \(to) in \(left) s") : String(localized: "Sending to \(to)…")
    }
}

/// The prompt replies to this: what you type goes to it. ✕ stops replying.
struct ReplyPill: View {
    let title: String
    let stop: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Image(systemName: "arrow.turn.down.right")
                .foregroundStyle(.dim)
            Text(title)
                .font(.footnote.weight(.semibold))
                .foregroundStyle(.ink)
                .lineLimit(1)
            Spacer(minLength: 0)
            Button(action: stop) {
                Image(systemName: "xmark")
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.dim)
                    .frame(width: 24, height: 24)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Stop replying")
        }
        .padding(.leading, 14)
        .padding(.trailing, 6)
        .padding(.vertical, 6)
        .glassEffect(in: .capsule)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("reply-pill")
    }
}

extension Route {
    /// `pico://task/24`, `pico://card/5`, `pico://decision/12`: a link in what Pico says.
    init?(_ url: URL) {
        guard url.scheme == "pico", let id = Int(url.lastPathComponent) else { return nil }
        switch url.host() {
        case "task": self = .task(id)
        case "card": self = .card(id)
        case "decision": self = .decision(id)
        default: return nil
        }
    }
}

/// One of the tabs: its name, and how many are in it.
private struct TabButton: View {
    let title: LocalizedStringKey
    let count: Int?
    let selected: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(alignment: .firstTextBaseline, spacing: 5) {
                Text(title)
                    .font(.headline)
                    .foregroundStyle(selected ? .ink : .dim)
                if let count {
                    Text(count, format: .number)
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(selected ? .muted : .dim)
                }
            }
            .padding(.vertical, 10)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? [.isSelected, .isButton] : .isButton)
        .sensoryFeedback(.selection, trigger: selected) { _, now in now }
    }
}

/// Says so when the Mac can't be reached, with a way to try again now.
struct ConnectionBanner: ViewModifier {
    @Environment(AppModel.self) private var model

    func body(content: Content) -> some View {
        content.safeAreaInset(edge: .top, spacing: 0) {
            if case .offline(let why) = model.connection, model.brief != nil {
                HStack(spacing: 10) {
                    Image(systemName: "wifi.exclamationmark")
                        .foregroundStyle(.orange)
                    Text(why)
                        .font(.footnote)
                        .foregroundStyle(.muted)
                        .lineLimit(2)
                    Spacer(minLength: 0)
                    Button("Retry") { model.reconnect() }
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(.ink)
                }
                .padding(.horizontal, 20)
                .padding(.vertical, 10)
                .background(.canvas)
                .overlay(alignment: .bottom) { Rectangle().fill(.hairline).frame(height: 1) }
                .transition(.opacity)
            }
        }
        .animation(.smooth, value: model.connection)
    }
}

/// What a screen shows before the Mac first answers: connecting, or why it can't.
struct ConnectingView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        switch model.connection {
        case .offline(let why):
            ContentUnavailableView {
                Label("Can't Reach \(model.link?.mac ?? "Your Mac")", systemImage: "wifi.exclamationmark")
            } description: {
                Text(why)
            } actions: {
                Button("Try Again") { model.reconnect() }
                    .buttonStyle(OutlineButtonStyle())
            }
        default:
            VStack(spacing: 12) {
                ProgressView()
                Text("Connecting to \(model.link?.mac ?? "your Mac")…")
                    .foregroundStyle(.muted)
            }
        }
    }
}

extension View {
    func connectionBanner() -> some View {
        modifier(ConnectionBanner())
    }
}

#Preview {
    MainView()
        .environment(AppModel.preview())
}
