// What the phone does besides following the brief: the shield and developer mode, usage, a
// thing from history in full, @mentions and link previews, files attached to a message, and
// the rest of a card's and a decision's actions (a reaction, quarantine, projects, a reply in
// your words). Each mirrors the Mac's (`ui/src/lib/pico.svelte.ts`); docs/features.md lists them.

import Foundation

/// A file on its way to the Mac with the next message.
struct PendingAttachment: Identifiable, Equatable, Sendable {
    enum State: Equatable, Sendable {
        case uploading
        case ready(Attachment)
        case failed(String)

        var isReady: Bool {
            if case .ready = self { true } else { false }
        }
    }

    let id = UUID()
    var name: String
    var type: String
    var size: Int
    /// A small picture of it (a photo's), JPEG.
    var thumbnail: Data?
    /// What the prompt calls it, when not its name ("Pasted text, 84 lines").
    var label: String?
    var state: State = .uploading
    /// A copy on this iPhone, to look at before it goes (Quick Look).
    var local: URL?

    /// What the prompt shows for it.
    var title: String { label ?? name }

    var uploaded: Attachment? {
        if case .ready(let a) = state { a } else { nil }
    }

    var isImage: Bool { type.hasPrefix("image/") }

    /// `data` written where Quick Look can open it, under its own name.
    static func keep(_ data: Data, name: String, id: UUID) -> URL? {
        let folder = FileManager.default.temporaryDirectory.appending(path: "attachments/\(id.uuidString)")
        let url = folder.appending(path: name.isEmpty ? "file" : name)
        do {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            try data.write(to: url)
            return url
        } catch {
            return nil
        }
    }
}

/// Text pasted into the prompt that's long (a log, a document) goes with the message as a file
/// the lead reads instead (as on the Mac: `longPaste` in `ui/src/lib/pico.svelte.ts`).
enum LongPaste {
    static let maxLines = 20
    static let maxChars = 2000

    static func lines(_ text: String) -> Int {
        var t = Substring(text)
        while t.hasSuffix("\n") { t = t.dropLast() }
        return t.split(separator: "\n", omittingEmptySubsequences: false).count
    }

    static func isLong(_ text: String) -> Bool { text.count > maxChars || lines(text) > maxLines }

    /// When the prompt went from `old` to `new` by one long insertion (a paste: typing adds a
    /// little at a time): the prompt without it, and what was pasted.
    static func split(old: String, new: String) -> (kept: String, pasted: String)? {
        guard new.count > old.count else { return nil }
        let a = Array(old), b = Array(new)
        var start = 0
        while start < a.count, a[start] == b[start] { start += 1 }
        var end = 0
        while end < a.count - start, a[a.count - 1 - end] == b[b.count - 1 - end] { end += 1 }
        // Only an insertion: everything that was there still is, around it.
        guard start + end == a.count else { return nil }
        let pasted = String(b[start..<(b.count - end)])
        return isLong(pasted) ? (old, pasted) : nil
    }
}

/// How an answer in your words went.
enum Response: Equatable {
    /// It was a question: it went to the decision's chat, and the decision stays.
    case asked
    case answered
    case failed
}

extension AppModel {
    // MARK: Reaching the Mac

    /// `work` against the Mac, for a screen that says what went wrong itself; `made` with
    /// made-up data.
    func call<T: Sendable>(made: @autoclosure () -> T, _ work: (Daemon) async throws -> T) async throws -> T {
        if sample { return made() }
        guard let daemon else { throw DaemonError(message: String(localized: "Not connected to your Mac.")) }
        return try await work(daemon)
    }

    /// GET `path`; nil, and nothing said, when the Mac can't be reached (it's looked at again).
    func quietly<T: Decodable & Sendable>(_ path: String, as type: T.Type) async -> T? {
        guard !sample, let daemon else { return nil }
        return try? await daemon.get(path, as: T.self)
    }

    /// What the Mac keeps besides the brief, looked at again (on connecting, opening Settings).
    func loadExtras() async {
        guard !sample else { return }
        async let settings = quietly("v1/settings", as: PicoSettings.self)
        async let usage = quietly("v1/agents/usage", as: AgentsUsage.self)
        async let health = quietly("v1/health", as: Health.self)
        async let modes: Void = loadCameraModes()
        async let people = quietly("v1/people", as: [Person].self)
        if let s = await settings { self.settings = s }
        if let p = await people { People.shared.all = p }
        if let u = await usage { self.usage = u }
        if let h = await health { macVersion = h.version }
        await modes
    }

    /// `url` as the Slack app opens it (a message, a channel, a DM with someone), when it's a
    /// Slack link: the workspace's id is asked once.
    func slackApp(_ url: URL) async -> URL? {
        guard url.host()?.hasSuffix(".slack.com") == true else { return nil }
        if slackTeam == nil { slackTeam = (try? await slack())?.teamId }
        return slackTeam.flatMap { SlackLink.app(url, team: $0) }
    }

    // MARK: The shield and developer mode

    /// How much work may do without asking you, from now on (work already running too).
    func setAccess(_ access: Access) async {
        guard let now = settings, now.access != access else { return }
        await change(to: now.with { $0.access = access }, String(localized: "Couldn't change what work may do"))
    }

    /// Ids on everything (`c95`, `d12`, `t58`), here and on the Mac.
    func setDeveloper(_ on: Bool) async {
        guard let now = settings, now.developer != on else { return }
        await change(to: now.with { $0.developer = on }, String(localized: "Couldn't change developer mode"))
    }

    /// The time zone Pico and its workers tell and read times in; empty: the Mac's.
    func setTimeZone(_ zone: String) async {
        guard let now = settings, now.timeZone != zone else { return }
        await change(to: now.with { $0.timeZone = zone }, String(localized: "Couldn't change the time zone"))
    }

    /// How long what you send or decide waits before it counts, and for what.
    func setHold(_ hold: Hold) async {
        guard let now = settings, now.hold != hold else { return }
        await change(to: now.with { $0.hold = hold }, String(localized: "Couldn't change what waits to be taken back"))
    }

    /// Whether work that waited for usage resumes on its own when usage is back.
    func setAutoResume(_ on: Bool) async {
        guard let now = settings, now.autoResume != on else { return }
        await change(to: now.with { $0.autoResume = on }, String(localized: "Couldn't change resuming on its own"))
    }

    /// Usage kept back for critical work.
    func setReserve(_ reserve: Reserve) async {
        guard let now = settings, now.reserve != reserve else { return }
        await change(to: now.with { $0.reserve = reserve }, String(localized: "Couldn't change the reserved usage"))
    }

    /// Keep `agent` to `projects` (none: any project).
    func setAgentProjects(_ agent: String, _ projects: [String]) async {
        guard let now = settings else { return }
        var all = (now.agentProjects ?? []).filter { $0.agent != agent }
        if !projects.isEmpty { all.append(AgentProjects(agent: agent, projects: projects)) }
        guard all != now.agentProjects else { return }
        await change(to: now.with { $0.agentProjects = all }, String(localized: "Couldn't keep \(agent) to those projects"))
    }

    /// Run the lead (`lead`) or the workers on `choice`; anything unset is the default.
    func setModels(lead: Bool, _ choice: ModelChoice) async {
        guard let now = settings else { return }
        var models = now.models ?? Models()
        if lead { models.lead = choice } else { models.workers = choice }
        guard models != now.models else { return }
        await change(to: now.with { $0.models = models }, String(localized: "Couldn't change what Pico runs on"))
    }

    // MARK: Projects: worktrees

    /// Keep `setup` for its project (the others as they were); whether it was kept.
    @discardableResult
    func setProjectSetup(_ setup: ProjectSetup) async -> Bool {
        guard let now = settings else { return false }
        let key = setup.project.trimmingCharacters(in: .whitespaces).lowercased()
        let all = (now.projectSetups ?? []).filter { $0.project.trimmingCharacters(in: .whitespaces).lowercased() != key } + [setup]
        return await change(to: now.with { $0.projectSetups = all }, String(localized: "Couldn't keep \(setup.project)'s setup"))
    }

    /// Keep what you changed about someone (their name, handle and photo stay Slack's).
    @discardableResult
    func setPerson(_ person: Person) async -> Bool {
        await perform(String(localized: "Couldn't keep what you changed about \(person.name)")) { daemon in
            let saved = try await daemon.put("v1/people/\(person.id)", person, as: Person.self)
            People.shared.all = People.shared.all.map { $0.id == saved.id ? saved : $0 }
        }
    }

    /// Give `project` a colour or an icon ("": back to its own; nil: as it was).
    func setProjectLook(_ project: String, color: String? = nil, icon: String? = nil) async {
        guard let now = settings else { return }
        let all = ProjectLooks.shared.changed(
            project,
            color: color.map { $0.isEmpty ? nil : $0 },
            icon: icon.map { $0.isEmpty ? nil : $0 }
        )
        await change(to: now.with { $0.projectLooks = all }, String(localized: "Couldn't keep \(project)'s look"))
    }

    /// Forget a project's setup: its work gets worktrees, with nothing to copy or run.
    func removeProjectSetup(_ project: String) async {
        guard let now = settings else { return }
        let all = (now.projectSetups ?? []).filter { $0.project != project }
        await change(to: now.with { $0.projectSetups = all }, String(localized: "Couldn't remove \(project)'s setup"))
    }

    /// The worktrees Pico made for work, as they are on disk (none from an older Mac).
    func loadWorktrees() async {
        if sample {
            if worktrees == nil { worktrees = WorktreeInfo.samples }
            return
        }
        if let list = await quietly("v1/worktrees", as: [WorktreeInfo].self) { worktrees = list }
    }

    /// Remove `w`'s worktree; `force` even with work not committed (it's lost). The Mac says no
    /// while its work is going, or to work not committed without `force`.
    @discardableResult
    func removeWorktree(_ w: WorktreeInfo, force: Bool) async -> Bool {
        struct Remove: Encodable { var force: Bool }
        let ok = await perform(String(localized: "Couldn't remove t\(w.taskId)'s worktree")) {
            self.worktrees = try await $0.post("v1/worktrees/\(w.taskId)/remove", Remove(force: force), as: [WorktreeInfo].self)
        }
        if ok, sample { worktrees?.removeAll { $0.taskId == w.taskId } }
        return ok
    }

    @discardableResult
    private func change(to next: PicoSettings, _ failed: String) async -> Bool {
        let before = settings
        settings = next
        let ok = await perform(failed) { self.settings = try await $0.put("v1/settings", next, as: PicoSettings.self) }
        if !ok { settings = before }
        return ok
    }

    /// Developer mode is on: ids show.
    var developer: Bool { settings?.developer == true }

    // MARK: Usage

    func loadUsage() async {
        if let usage = await quietly("v1/agents/usage", as: AgentsUsage.self) { self.usage = usage }
    }

    /// Where the tokens and the time went over the last `days` days.
    func loadSpend(days: Int) async {
        if sample {
            spend = .sample
            return
        }
        if let spend = await quietly("v1/spend?days=\(days)&top=20", as: SpendReport.self) { self.spend = spend }
    }

    // MARK: History

    /// One thing from history, in full.
    func historyDetail(_ key: String) async throws -> HistoryDetail {
        try await call(made: HistoryDetail.sample(key, in: history ?? [])) {
            try await $0.get("v1/history/\(key.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? key)", as: HistoryDetail.self)
        }
    }

    // MARK: Typing: @mentions, links, files

    /// What `query` could complete to: people, projects, channels, files on the Mac.
    func suggest(_ query: String) async -> [Suggestion] {
        if sample {
            return Suggestion.samples.filter { query.isEmpty || $0.label.localizedCaseInsensitiveContains(query) || $0.value.localizedCaseInsensitiveContains(query) }
        }
        var c = URLComponents()
        c.path = "v1/suggest"
        c.queryItems = [URLQueryItem(name: "q", value: query)]
        return await quietly(c.string ?? "v1/suggest", as: [Suggestion].self) ?? []
    }

    /// Look up what `url` is (its page's title and site), once.
    func preview(_ url: String) async {
        guard !previews.keys.contains(url) else { return }
        previews[url] = .some(nil)
        if sample {
            previews[url] = LinkPreview.sample(url)
            return
        }
        var c = URLComponents()
        c.path = "v1/preview"
        c.queryItems = [URLQueryItem(name: "url", value: url)]
        previews[url] = (await quietly(c.string ?? "v1/preview", as: LinkPreview?.self)) ?? nil
    }

    /// Attach a file to the next message: it goes to the Mac now, so sending doesn't wait. The
    /// upload, to wait for: whether it reached the Mac.
    @discardableResult
    func attach(_ data: Data, name: String, type: String, thumbnail: Data? = nil, label: String? = nil) -> Task<Bool, Never> {
        var item = PendingAttachment(name: name, type: type, size: data.count, thumbnail: thumbnail, label: label)
        item.local = PendingAttachment.keep(data, name: name, id: item.id)
        attachments.append(item)
        return Task {
            let state: PendingAttachment.State
            do {
                let n = attachments.count
                let kept = try await call(made: Attachment(id: "a\(n)", name: name, path: "/attachments/\(name)", mime: type, size: data.count)) {
                    try await $0.upload(data, name: name, type: type)
                }
                state = .ready(kept)
            } catch {
                state = .failed(error.localizedDescription)
            }
            if let i = attachments.firstIndex(where: { $0.id == item.id }) { attachments[i].state = state }
            return state.isReady
        }
    }

    /// Attach long pasted `text` as a text file, so the message stays short and the lead reads it
    /// there (as on the Mac).
    @discardableResult
    func attachPasted(_ text: String) -> Task<Bool, Never> {
        let lines = LongPaste.lines(text)
        let label = lines == 1 ? String(localized: "Pasted text, 1 line") : String(localized: "Pasted text, \(lines) lines")
        return attach(Data(text.utf8), name: AddMenu.name("pasted", "txt"), type: "text/plain", label: label)
    }

    /// Take a file off the next message.
    func unattach(_ id: UUID) {
        if let local = attachments.first(where: { $0.id == id })?.local {
            try? FileManager.default.removeItem(at: local.deletingLastPathComponent())
        }
        attachments.removeAll { $0.id == id }
    }

    /// Files still on their way: sending waits for them.
    var attaching: Bool { attachments.contains { $0.state == .uploading } }

    // MARK: Cards

    /// Answer the card's message with a reaction (✅) instead of a reply, as you; the card goes.
    func react(_ card: Card, emoji: String = "white_check_mark") async {
        struct React: Encodable { var emoji: String }
        let before = brief
        brief?.cards.removeAll { $0.id == card.id }
        let ok = await perform(String(localized: "Couldn't react to \(card.reply?.to ?? "the") message")) {
            try await $0.post("v1/cards/\(card.id)/react", React(emoji: emoji))
        }
        if !ok, brief == before?.removing(card: card.id) { brief = before }
    }

    /// Send the reply and start the card's first step, in one go (someone handed you a problem).
    func sendAndStart(_ card: Card, text: String, step index: Int) async -> Bool {
        guard await act(card, step: index) else { return false }
        return await send(card, text: text)
    }

    /// It's an attack: to quarantine (and why, if you say).
    func markDanger(_ card: Card, why: String? = nil) async {
        struct Danger: Encodable { var why: String? }
        let why = why?.trimmingCharacters(in: .whitespacesAndNewlines)
        update(card) { $0.danger = (why?.isEmpty == false ? why : nil) ?? String(localized: "you said so") }
        await perform(String(localized: "Couldn't mark it")) {
            try await $0.post("v1/cards/\(card.id)/danger", Danger(why: why?.isEmpty == false ? why : nil))
        }
    }

    /// Not an attack after all: back with the other cards.
    func markSafe(_ card: Card) async {
        update(card) { $0.danger = nil }
        await perform(String(localized: "Couldn't let it out of quarantine")) {
            try await $0.post("v1/cards/\(card.id)/safe")
        }
    }

    /// Everything from who sent `card` goes to quarantine from now on.
    func treatAsAdversarial(_ card: Card) async {
        guard let source = card.source, let id = source.fromId else { return }
        let them = Adversary(kind: .slackUser, id: id, name: source.from ?? id, since: .now)
        if sample {
            adversaries = (adversaries ?? []) + [them]
            successes += 1
            return
        }
        await perform(String(localized: "Couldn't treat \(them.name) as adversarial")) { d in
            let now = try await d.get("v1/adversaries", as: [Adversary].self)
            self.adversaries = try await d.put("v1/adversaries", now + [them], as: [Adversary].self)
        }
    }

    func loadAdversaries() async {
        if sample {
            if adversaries == nil { adversaries = Adversary.samples }
            return
        }
        if let list = await quietly("v1/adversaries", as: [Adversary].self) { adversaries = list }
    }

    /// Stop treating `them` as adversarial.
    func stopTreating(_ them: Adversary) async {
        let rest = (adversaries ?? []).filter { !($0.kind == them.kind && $0.id == them.id) }
        let before = adversaries
        adversaries = rest
        let ok = await perform(String(localized: "Couldn't change that")) {
            self.adversaries = try await $0.put("v1/adversaries", rest, as: [Adversary].self)
        }
        if !ok { adversaries = before }
    }

    /// Ask about a card, or answer it in your words: it goes to Pico with the card as context
    /// (as on the Mac: `Re c5 "title": …`), and the card goes, unless Pico keeps it up.
    func reply(to card: Card, _ text: String) async -> Bool {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return false }
        let sent = await say("Re c\(card.id) \"\(card.title)\": \(text)", showing: text, about: card.title)
        if sent, !card.keep { await putAway(card, why: nil) }
        return sent
    }

    private func update(_ card: Card, _ change: (inout Card) -> Void) {
        guard let i = brief?.cards.firstIndex(where: { $0.id == card.id }) else { return }
        change(&brief!.cards[i])
    }

    // MARK: Decisions

    /// Answer `decision` in your words. A question about it isn't the answer: it goes to the
    /// decision's chat, and the decision stays.
    func respond(to decision: Decision, _ text: String) async -> Response {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return .failed }
        if decision.kind.type == "silent_worker" || Self.isQuestion(text) {
            return await ask(decision, text) ? .asked : .failed
        }
        return await answer(decision, with: text) ? .answered : .failed
    }

    /// Whether `text`, said to a decision, asks about it rather than answering it ("do the second
    /// one" answers; "why the second?" asks).
    nonisolated static func isQuestion(_ text: String) -> Bool {
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if t.hasSuffix("?") { return true }
        let first = t.lowercased().split(whereSeparator: { !$0.isLetter }).first.map(String.init) ?? ""
        if ["what", "why", "how", "who", "whose", "when", "where", "which", "explain"].contains(first) { return true }
        return t.lowercased().hasPrefix("tell me")
    }

    // MARK: Projects

    /// The projects on what's showing, to move things between.
    var projects: [String] {
        guard let brief else { return [] }
        return Set(brief.needsYou.compactMap(\.project) + brief.cards.compactMap(\.project)).sorted { $0.localizedCompare($1) == .orderedAscending }
    }

    /// What those projects are part of.
    var spaces: [String] {
        guard let brief else { return [] }
        return Set(brief.needsYou.compactMap(\.space) + brief.cards.compactMap(\.space)).sorted { $0.localizedCompare($1) == .orderedAscending }
    }

    /// Put a card in another project: Pico learns where things from its source belong.
    func move(_ card: Card, to project: String) async {
        struct Move: Encodable { var project: String }
        let to = project.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !to.isEmpty, to != card.project else { return }
        update(card) { $0.project = to }
        await perform(String(localized: "Couldn't move it to \(to)")) {
            let moved = try await $0.post("v1/cards/\(card.id)/project", Move(project: to), as: Card.self)
            self.update(card) { $0 = moved }
        }
    }

    func move(_ decision: Decision, to project: String) async {
        struct Move: Encodable { var project: String }
        let to = project.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !to.isEmpty, to != decision.project else { return }
        if let i = brief?.needsYou.firstIndex(where: { $0.decisionId == decision.decisionId }) { brief?.needsYou[i].project = to }
        await perform(String(localized: "Couldn't move it to \(to)")) {
            self.apply(.brief(try await $0.post("v1/decisions/\(decision.decisionId)/project", Move(project: to), as: Brief.self)))
        }
    }

    /// Call project `from` `to` from now on, everywhere.
    func renameProject(_ from: String, to: String) async {
        struct Rename: Encodable { var from: String; var to: String }
        let name = to.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, name != from else { return }
        rename(from, name)
        await perform(String(localized: "Couldn't rename \(from)")) {
            self.apply(.brief(try await $0.post("v1/projects/rename", Rename(from: from, to: name), as: Brief.self)))
        }
    }

    /// Put `project` in `space` (what it's part of); empty takes it out.
    func setSpace(_ project: String, _ space: String) async {
        struct Space: Encodable { var project: String; var space: String }
        let space = space.trimmingCharacters(in: .whitespacesAndNewlines)
        if sample, var b = brief {
            for i in b.cards.indices where b.cards[i].project == project { b.cards[i].space = space.isEmpty ? nil : space }
            for i in b.needsYou.indices where b.needsYou[i].project == project { b.needsYou[i].space = space.isEmpty ? nil : space }
            brief = b
        }
        await perform(String(localized: "Couldn't put \(project) in \(space.isEmpty ? String(localized: "no space") : space)")) {
            self.apply(.brief(try await $0.put("v1/projects/space", Space(project: project, space: space), as: Brief.self)))
        }
    }

    private func rename(_ from: String, _ to: String) {
        guard var b = brief else { return }
        for i in b.cards.indices where b.cards[i].project == from { b.cards[i].project = to }
        for i in b.needsYou.indices where b.needsYou[i].project == from { b.needsYou[i].project = to }
        brief = b
    }

    // MARK: Settings: contexts, what Pico learned, Slack

    func contexts() async throws -> [LifeContext] {
        try await call(made: LifeContext.samples) { try await $0.get("v1/contexts", as: [LifeContext].self) }
    }

    func save(contexts: [LifeContext]) async throws -> [LifeContext] {
        try await call(made: contexts) { try await $0.put("v1/contexts", contexts, as: [LifeContext].self) }
    }

    func learned() async throws -> [Learned] {
        try await call(made: Learned.samples) { try await $0.get("v1/learned", as: [Learned].self) }
    }

    func save(learned rules: [Learned]) async throws -> [Learned] {
        try await call(made: rules) { try await $0.put("v1/learned", rules, as: [Learned].self) }
    }

    func slack() async throws -> SlackStatus {
        try await call(made: SlackStatus.sample) { try await $0.get("v1/slack", as: SlackStatus.self) }
    }

    func slackGroups() async throws -> [SlackGroup] {
        try await call(made: SlackGroup.samples) { try await $0.get("v1/slack/groups", as: [SlackGroup].self) }
    }

    /// Mentions of these groups come to you as mentions of you.
    func follow(groups ids: [String]) async throws -> [SlackGroup] {
        struct Follow: Encodable { var groups: [String] }
        return try await call(made: SlackGroup.samples.map { var g = $0; g.followed = ids.contains(g.id); return g }) {
            try await $0.put("v1/slack/groups", Follow(groups: ids), as: [SlackGroup].self)
        }
    }

    /// Every message from these channels comes to Pico too.
    func follow(channels: [String]) async throws -> SlackStatus {
        struct Channels: Encodable { var channels: [String] }
        return try await call(made: SlackStatus.sample.with { $0.channels = channels }) {
            try await $0.put("v1/slack/channels", Channels(channels: channels), as: SlackStatus.self)
        }
    }

    func slackStyle() async throws -> WritingStyle? {
        try await call(made: WritingStyle.sample) { try await $0.get("v1/slack/style", as: WritingStyle?.self) }
    }

    /// Read your recent messages again and learn how you write.
    func learnSlackStyle() async throws -> WritingStyle {
        try await call(made: WritingStyle.sample.with { $0.learnedAt = .now }) {
            try await $0.post("v1/slack/style", as: WritingStyle.self)
        }
    }

    func connectSlack(userToken: String, appToken: String) async throws -> SlackStatus {
        struct Connect: Encodable { var userToken: String; var appToken: String }
        let body = Connect(userToken: userToken.trimmingCharacters(in: .whitespacesAndNewlines), appToken: appToken.trimmingCharacters(in: .whitespacesAndNewlines))
        return try await call(made: SlackStatus.sample) { try await $0.post("v1/slack/connect", body, as: SlackStatus.self) }
    }

    func disconnectSlack() async throws -> SlackStatus {
        try await call(made: SlackStatus(configured: false, connected: false)) { try await $0.post("v1/slack/disconnect", as: SlackStatus.self) }
    }

    /// The Slack app's manifest, to paste into Slack when you make Pico's app.
    func slackManifest() async throws -> String {
        try await call(made: "{\n  \"display_information\": { \"name\": \"Pico\" }\n}") { d in
            let json = try await d.get("v1/slack/manifest", as: JSONValue.self)
            let data = try JSONEncoder.pretty.encode(json)
            return String(decoding: data, as: UTF8.self)
        }
    }
}

extension PicoSettings {
    func with(_ change: (inout PicoSettings) -> Void) -> PicoSettings {
        var copy = self
        change(&copy)
        return copy
    }
}

extension SlackStatus {
    init(configured: Bool, connected: Bool) {
        self.init(configured: configured, connected: connected, team: nil, teamId: nil, user: nil, lastEvent: nil, error: nil)
    }

    func with(_ change: (inout SlackStatus) -> Void) -> SlackStatus {
        var copy = self
        change(&copy)
        return copy
    }
}

extension WritingStyle {
    func with(_ change: (inout WritingStyle) -> Void) -> WritingStyle {
        var copy = self
        change(&copy)
        return copy
    }
}

/// Any JSON, kept as it came (the Slack manifest).
indirect enum JSONValue: Codable, Sendable, Hashable {
    case null
    case bool(Bool)
    case number(Double)
    case string(String)
    case array([JSONValue])
    case object([String: JSONValue])

    init(from decoder: any Decoder) throws {
        let c = try decoder.singleValueContainer()
        if c.decodeNil() {
            self = .null
        } else if let b = try? c.decode(Bool.self) {
            self = .bool(b)
        } else if let n = try? c.decode(Double.self) {
            self = .number(n)
        } else if let s = try? c.decode(String.self) {
            self = .string(s)
        } else if let a = try? c.decode([JSONValue].self) {
            self = .array(a)
        } else {
            self = .object(try c.decode([String: JSONValue].self))
        }
    }

    func encode(to encoder: any Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self {
        case .null: try c.encodeNil()
        case .bool(let b): try c.encode(b)
        case .number(let n): n.rounded() == n && abs(n) < 1e15 ? try c.encode(Int(n)) : try c.encode(n)
        case .string(let s): try c.encode(s)
        case .array(let a): try c.encode(a)
        case .object(let o): try c.encode(o)
        }
    }
}

extension JSONEncoder {
    static let pretty: JSONEncoder = {
        let e = JSONEncoder()
        e.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        return e
    }()
}
