// The app's state: the link to the Mac, what's in front of you (the brief), the conversation
// with pico, and everything you can do about them. Follows the Mac's live stream while the app
// is open, and reconnects on its own.

import Foundation
import Observation
import UIKit
import UserNotifications

/// Something you asked from the phone: on its way, being worked on, answered, or not sent. It
/// shows over the prompt until it settles (then it's in Chat), like the Mac's requests under its
/// prompt.
struct Request: Identifiable, Equatable {
    enum State: Equatable {
        /// Shared from another app while the Mac couldn't be reached: kept on the phone, it goes
        /// when the Mac answers.
        case queued
        case sending
        case sent(signal: Int)
        case answered(LeadMessage)
        case failed(String)
    }

    let id = UUID()
    var text: String
    var state: State
    var at = Date()
    /// Shared from another app (the share sheet): the share it is, kept until the Mac has it.
    var share: UUID?

    /// Not answered yet (or not sent): Chat shows it in its place until the reply comes.
    var pending: Bool {
        if case .answered = state { false } else { true }
    }
}

/// When "later" can be, like the Mac's menu (and Slack's reminders).
struct LaterTime: Identifiable {
    var label: String
    var at: Date
    var id: String { label }

    static func choices(from now: Date = .now, calendar: Calendar = .current) -> [LaterTime] {
        func at9(days: Int) -> Date {
            let day = calendar.date(byAdding: .day, value: days, to: now) ?? now
            return calendar.date(bySettingHour: 9, minute: 0, second: 0, of: day) ?? day
        }
        // Next Monday: a week on when it's Monday today (weekday 2 is Monday).
        let weekday = calendar.component(.weekday, from: now)
        let toMonday = (9 - weekday) % 7 == 0 ? 7 : (9 - weekday) % 7
        return [
            LaterTime(label: String(localized: "In 1 hour"), at: now.addingTimeInterval(3600)),
            LaterTime(label: String(localized: "In 3 hours"), at: now.addingTimeInterval(3 * 3600)),
            LaterTime(label: String(localized: "Tomorrow at 9:00"), at: at9(days: 1)),
            LaterTime(label: String(localized: "Monday at 9:00"), at: at9(days: toMonday)),
        ]
    }
}

@MainActor
@Observable
final class AppModel {
    enum Connection: Equatable {
        /// Not linked, or not started yet.
        case idle
        case connecting
        case live
        /// Can't reach the Mac; says why.
        case offline(String)
    }

    private(set) var link: MacLink?
    private(set) var connection: Connection = .idle
    /// What's in front of you; nil until the Mac first answers.
    private(set) var brief: Brief?
    /// What pico said, oldest first.
    private(set) var messages: [LeadMessage] = []
    /// What pico is doing right now.
    private(set) var activity: LeadActivity?
    /// What you asked from here, until it settles.
    private(set) var requests: [Request] = []
    private(set) var history: [HistoryItem]?
    /// Why the link ended on the Mac's side, to say so on the link screen.
    private(set) var unlinkedReason: String?
    /// Something that went wrong, to show once.
    var problem: String?
    /// Goes up each time something you did worked (for a haptic).
    private(set) var successes = 0
    /// Goes up when something asks for the prompt (`pico://ask`): the home screen focuses it.
    private(set) var wantsPrompt = 0
    /// A card or decision a notification was tapped for: the home screen opens it.
    var opening: Route?
    /// Whether notifications are allowed (nil until asked).
    private(set) var notifications: UNAuthorizationStatus?
    /// This iPhone's address at Apple's push service, and the last one the Mac took.
    private var pushToken: String?
    private var pushTokenSent: String?

    private var daemon: Daemon?
    private var following: Task<Void, Never>?
    /// Made-up data (previews, UI tests): never reaches for a Mac.
    private var sample = false

    init(link: MacLink? = LinkStore.load()) {
        self.link = link
    }

    var isLinked: Bool { link != nil }

    /// Open ready to type.
    func askForPrompt() {
        wantsPrompt += 1
    }

    /// Open decisions and cards together, for the tab's badge.
    var waitingCount: Int { (brief?.needsYou.count ?? 0) + (brief?.cards.count ?? 0) }

    // MARK: Linking

    func linked(_ link: MacLink) {
        LinkStore.save(link)
        self.link = link
        unlinkedReason = nil
        successes += 1
        start()
    }

    /// Unlink this phone: on the Mac too, when it can be reached.
    func unlink() async {
        if let daemon, let link {
            try? await daemon.post("v1/devices/\(link.deviceId)/unlink")
        }
        forget(reason: nil)
    }

    private func forget(reason: String?) {
        stop()
        LinkStore.clear()
        link = nil
        daemon = nil
        brief = nil
        messages = []
        requests = []
        history = nil
        activity = nil
        connection = .idle
        unlinkedReason = reason
    }

    // MARK: Following the Mac

    /// Follow the Mac's live stream (when the app comes to the front).
    func start() {
        guard link != nil, following == nil, !sample else { return }
        following = Task { [weak self] in
            await self?.follow()
        }
        Task { await setUpNotifications() }
        Task { await sendShares() }
    }

    // MARK: Notifications

    /// Linked: ask for notifications once, then get this iPhone's address for them (every
    /// launch, as Apple asks: it can change).
    func setUpNotifications(asking: Bool = true) async {
        guard link != nil, !sample else { return }
        let center = UNUserNotificationCenter.current()
        var status = await center.notificationSettings().authorizationStatus
        if status == .notDetermined, asking {
            _ = try? await center.requestAuthorization(options: [.alert, .sound])
            status = await center.notificationSettings().authorizationStatus
        }
        notifications = status
        switch status {
        case .authorized, .provisional, .ephemeral:
            UIApplication.shared.registerForRemoteNotifications()
        case .denied:
            // Turned off in Settings: the Mac stops sending.
            if pushTokenSent != nil || pushToken != nil {
                pushToken = nil
                await sendPushToken()
            }
        default:
            break
        }
    }

    /// Apple gave this iPhone its address for notifications: the Mac sends them there.
    func gotPushToken(_ token: Data) async {
        pushToken = token.map { String(format: "%02x", $0) }.joined()
        await sendPushToken()
    }

    private func sendPushToken() async {
        guard let link, pushToken != pushTokenSent else { return }
        struct Registration: Encodable {
            var token: String?
            var env: String
        }
        guard let daemon = await reach() else { return } // sent once the Mac answers (`apply`)
        do {
            try await daemon.post("v1/devices/\(link.deviceId)/push", Registration(token: pushToken, env: Notes.service))
            pushTokenSent = pushToken
        } catch {
            // Tried again when the Mac next answers.
        }
    }

    /// The Mac, now: the live connection's, or one reached just for this (the app woken in the
    /// background by a notification's button).
    private func reach() async -> Daemon? {
        if let daemon { return daemon }
        guard let link, let base = await Daemon.reachable(link.bases) else { return nil }
        return Daemon(base: base, token: link.token)
    }

    /// A button on a notification, pressed on the lock screen: done without opening the app.
    /// Says so in a notification when it can't be.
    func act(_ action: NoteAction, on item: NoteItem, text: String? = nil) async {
        struct Later: Encodable { var until: Date }
        struct Dismiss: Encodable { var why: String? }
        struct Ask: Encodable { var question: String }
        struct Say: Encodable { var text: String }
        guard let mac = link?.mac else { return }
        guard let daemon = await reach() else {
            await Notes.failed(String(localized: "Can't reach \(mac). Tailscale has to be on, on both."))
            return
        }
        let typed = text?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        do {
            switch (action, item) {
            case (.done, .card(let id)):
                try await daemon.post("v1/cards/\(id)/dismiss", Dismiss(why: nil))
            case (.inAnHour, _), (.tomorrow, _):
                let choices = LaterTime.choices()
                let until = action == .inAnHour ? choices[0].at : choices[2].at
                let path = switch item {
                case .card(let id): "v1/cards/\(id)/later"
                case .decision(let id): "v1/decisions/\(id)/later"
                }
                try await daemon.post(path, Later(until: until))
            case (.ask, .decision(let id)) where !typed.isEmpty:
                try await daemon.post("v1/decisions/\(id)/ask", Ask(question: typed))
            case (.tell, .card(let id)) where !typed.isEmpty:
                try await daemon.post("v1/messages", Say(text: "About c\(id): \(typed)"))
            default:
                return
            }
        } catch {
            await Notes.failed(error.localizedDescription)
        }
    }

    /// Stop following (when the app goes to the background).
    func stop() {
        following?.cancel()
        following = nil
        if connection == .live || connection == .connecting { connection = .idle }
    }

    /// Start over now, instead of waiting for the next try.
    func reconnect() {
        stop()
        start()
    }

    private func follow() async {
        var wait: Duration = .seconds(1)
        while !Task.isCancelled, let link {
            if connection != .live { connection = .connecting }
            if let base = await Daemon.reachable(link.bases) {
                if daemon?.base != base {
                    daemon = Daemon(base: base, token: link.token)
                    remember(base: base)
                }
                do {
                    for try await event in daemon!.events(after: messages.last?.id) {
                        if connection != .live {
                            connection = .live
                            // The Mac answers again: what you shared meanwhile goes now.
                            Task { await sendShares() }
                        }
                        wait = .seconds(1)
                        apply(event)
                    }
                    // The stream ended: the Mac restarting, or pico quitting.
                    if !Task.isCancelled { connection = .offline(String(localized: "\(link.mac) stopped answering.")) }
                } catch let error as DaemonError where error.isUnlinked {
                    forget(reason: String(localized: "This iPhone was unlinked on \(link.mac)."))
                    return
                } catch {
                    if Task.isCancelled { return }
                    connection = .offline(error.localizedDescription)
                }
            } else {
                connection = .offline(String(localized: "Can't reach \(link.mac). Tailscale has to be on, on both."))
            }
            try? await Task.sleep(for: wait)
            wait = min(wait * 2, .seconds(15))
        }
    }

    private func remember(base: URL) {
        guard var link else { return }
        let host = link.hosts.first { MacLink.base(host: $0, port: link.port) == base }
        guard host != link.lastHost else { return }
        link.lastHost = host
        self.link = link
        LinkStore.save(link)
    }

    private func apply(_ event: StreamEvent) {
        switch event {
        case .brief(let brief):
            self.brief = brief
            // Notifications about what's settled go; a token the Mac hasn't taken yet goes to it.
            let open = Set(brief.needsYou.map { "d\($0.decisionId)" } + brief.cards.map { "c\($0.id)" })
            Task {
                await Notes.clear(keeping: open)
                await sendPushToken()
            }
        case .message(let message):
            guard !messages.contains(where: { $0.id == message.id }) else { return }
            messages.append(message)
            messages.sort { $0.id < $1.id }
            // Answered: the request shows its reply until it settles.
            if let signal = message.signalId, let i = requests.firstIndex(where: { $0.state == .sent(signal: signal) }) {
                requests[i].state = .answered(message)
            }
        case .activity(let activity):
            self.activity = activity
        }
    }

    /// Fetch the brief now (pull to refresh).
    func refresh() async {
        guard let daemon else {
            reconnect()
            return
        }
        do {
            apply(.brief(try await daemon.get("v1/brief", as: Brief.self)))
        } catch let error as DaemonError where error.isUnlinked {
            forget(reason: String(localized: "This iPhone was unlinked on \(link?.mac ?? "your Mac")."))
        } catch {
            problem = error.localizedDescription
        }
    }

    // MARK: Doing things

    /// Run `work` against the Mac; says what went wrong if it fails.
    @discardableResult
    private func perform(_ what: String, _ work: (Daemon) async throws -> Void) async -> Bool {
        guard let daemon, connection == .live || connection == .connecting else {
            problem = String(localized: "Not connected to your Mac right now.")
            return false
        }
        do {
            try await work(daemon)
            successes += 1
            return true
        } catch let error as DaemonError where error.isUnlinked {
            forget(reason: String(localized: "This iPhone was unlinked on \(link?.mac ?? "your Mac")."))
            return false
        } catch {
            problem = "\(what): \(error.localizedDescription)"
            return false
        }
    }

    /// Tell pico something, or ask it.
    func say(_ text: String) async {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return }
        // Answered ones make way: what you just asked is what you're watching.
        requests.removeAll { !$0.pending }
        var item = Request(text: text, state: .sending)
        requests.append(item)
        if sample {
            await pretendToAnswer(item)
            return
        }
        guard let daemon else {
            item.state = .failed(String(localized: "Not connected to your Mac."))
            replace(item)
            return
        }
        struct Say: Encodable { var text: String }
        do {
            let ack = try await daemon.post("v1/messages", Say(text: text), as: Ack.self)
            successes += 1
            // The reply can come over the stream before this answer does.
            if let reply = messages.last(where: { $0.signalId == ack.signalId }) {
                item.state = .answered(reply)
            } else {
                item.state = .sent(signal: ack.signalId)
            }
            replace(item)
        } catch {
            item.state = .failed(error.localizedDescription)
            replace(item)
        }
    }

    private func replace(_ item: Request) {
        if let i = requests.firstIndex(where: { $0.id == item.id }) { requests[i] = item }
    }

    /// With made-up data: thinking a moment, then a made-up answer.
    private func pretendToAnswer(_ item: Request) async {
        var item = item
        let signal = 900 + requests.count
        item.state = .sent(signal: signal)
        replace(item)
        activity = LeadActivity(signalId: signal, kind: .thinking, detail: nil, since: .now)
        try? await Task.sleep(for: .seconds(1.5))
        let reply = LeadMessage(
            id: (messages.last?.id ?? 0) + 1,
            text: "On it: I've asked a worker to look into **\(item.text)** in storefront. It shows in Tasks as it goes.",
            createdAt: .now,
            signalId: signal,
            replyTo: item.text,
            visual: nil
        )
        activity = nil
        apply(.message(reply))
        successes += 1
    }

    /// Try a request that didn't go again.
    func retry(_ item: Request) async {
        if let id = item.share {
            await retryShare(id)
            return
        }
        requests.removeAll { $0.id == item.id }
        await say(item.text)
    }

    /// Done looking at a request: it goes (an answered one is in Chat). A share that wasn't sent
    /// is discarded: you closed it.
    func settle(_ item: Request) {
        requests.removeAll { $0.id == item.id }
        if let id = item.share { ShareQueue.shared?.remove(id) }
    }

    /// What pico is doing about a request right now, if it's on it.
    func activity(for item: Request) -> LeadActivity? {
        guard case .sent(let signal) = item.state, let activity, activity.signalId == signal else { return nil }
        return activity
    }

    // MARK: Shared from other apps

    private var sendingShares = false
    /// Asked again while sending (the Mac came back meanwhile): one more round after this one.
    private var sharesAgain = false

    /// What you shared from other apps (the share sheet), kept on this iPhone: each shows over
    /// the prompt like something you asked here. Those the share sheet sent show with their reply;
    /// the rest go to the Mac, oldest first, stopping while it can't be reached (so they stay in
    /// order). One the Mac said no to waits for Try Again.
    func sendShares() async {
        guard !sample, let link, let queue = ShareQueue.shared else { return }
        guard !sendingShares else {
            sharesAgain = true
            return
        }
        sendingShares = true
        defer {
            sendingShares = false
            if sharesAgain {
                sharesAgain = false
                Task { await sendShares() }
            }
        }
        for share in queue.all() {
            if let signal = share.signalId {
                queue.remove(share.id)
                // Sent from the share sheet a while ago: its reply is in Chat, not news.
                if share.createdAt.timeIntervalSinceNow > -3600 { show(share, .sent(signal: signal)) }
                continue
            }
            if let why = share.failure {
                show(share, .failed(why))
                continue
            }
            show(share, .sending)
            do {
                let signal = try await ShareSender.send(share, from: queue, to: link, client: "phone")
                queue.remove(share.id)
                show(share, .sent(signal: signal))
            } catch where error.waits {
                show(share, .queued)
                break
            } catch {
                var refused = share
                refused.failure = error.message
                try? queue.save(refused)
                show(share, .failed(error.message))
            }
        }
    }

    /// The request a share shows as, in `state` (answered, if its reply is here already).
    private func show(_ share: Share, _ state: Request.State) {
        var state = state
        if case .sent(let signal) = state, let reply = messages.last(where: { $0.signalId == signal }) {
            state = .answered(reply)
        }
        if let i = requests.firstIndex(where: { $0.share == share.id }) {
            requests[i].state = state
        } else {
            requests.append(Request(text: share.headline, state: state, at: share.createdAt, share: share.id))
            requests.sort { $0.at < $1.at }
        }
    }

    /// Send a share the Mac said no to again.
    private func retryShare(_ id: UUID) async {
        guard let queue = ShareQueue.shared, var share = queue.share(id) else { return }
        share.failure = nil
        try? queue.save(share)
        await sendShares()
    }

    func answer(_ decision: Decision, with option: String) async -> Bool {
        struct Answer: Encodable { var answer: String }
        let ok = await perform(String(localized: "Couldn't answer")) {
            try await $0.post("v1/decisions/\(decision.decisionId)/answer", Answer(answer: option))
        }
        if ok { brief?.needsYou.removeAll { $0.decisionId == decision.decisionId } }
        return ok
    }

    /// Ask about a decision before deciding; the answer comes with it.
    func ask(_ decision: Decision, _ question: String) async -> Bool {
        struct Ask: Encodable { var question: String }
        let question = question.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !question.isEmpty else { return false }
        return await perform(String(localized: "Couldn't ask")) {
            try await $0.post("v1/decisions/\(decision.decisionId)/ask", Ask(question: question))
        }
    }

    /// Done with a card.
    func done(_ card: Card) async {
        await putAway(card, why: nil)
    }

    /// Not needed, and why: pico learns from it.
    func notNeeded(_ card: Card, why: String) async {
        let why = why.trimmingCharacters(in: .whitespacesAndNewlines)
        await putAway(card, why: why.isEmpty ? nil : why)
    }

    private func putAway(_ card: Card, why: String?) async {
        struct Dismiss: Encodable { var why: String? }
        let before = brief
        brief?.cards.removeAll { $0.id == card.id }
        let ok = await perform(String(localized: "Couldn't put it away")) {
            try await $0.post("v1/cards/\(card.id)/dismiss", Dismiss(why: why))
        }
        if !ok, brief == before?.removing(card: card.id) { brief = before }
    }

    func later(_ card: Card, until: Date) async {
        struct Later: Encodable { var until: Date }
        brief?.cards.removeAll { $0.id == card.id }
        await perform(String(localized: "Couldn't put it off")) {
            self.apply(.brief(try await $0.post("v1/cards/\(card.id)/later", Later(until: until), as: Brief.self)))
        }
    }

    func later(_ decision: Decision, until: Date) async {
        struct Later: Encodable { var until: Date }
        brief?.needsYou.removeAll { $0.decisionId == decision.decisionId }
        await perform(String(localized: "Couldn't put it off")) {
            self.apply(.brief(try await $0.post("v1/decisions/\(decision.decisionId)/later", Later(until: until), as: Brief.self)))
        }
    }

    /// Bring back what you put off, now (or cancel scheduled work).
    func bringBack(_ item: LaterItem) async {
        await perform(String(localized: "Couldn't bring it back")) {
            self.apply(.brief(try await $0.post("v1/later/\(item.key)/cancel", as: Brief.self)))
        }
    }

    /// Start one of a card's next steps.
    func act(_ card: Card, step index: Int) async -> Bool {
        struct Act: Encodable { var index: Int }
        return await perform(String(localized: "Couldn't start it")) {
            try await $0.post("v1/cards/\(card.id)/act", Act(index: index))
        }
    }

    /// Send a card's drafted reply (as you changed it): it goes out from your Slack.
    func send(_ card: Card, text: String) async -> Bool {
        struct Send: Encodable { var text: String }
        let ok = await perform(String(localized: "Couldn't send it")) {
            try await $0.post("v1/cards/\(card.id)/send", Send(text: text))
        }
        if ok { brief?.cards.removeAll { $0.id == card.id } }
        return ok
    }

    func artifact(_ card: Card, _ index: Int) async throws -> ArtifactText {
        guard let daemon else { throw DaemonError(message: String(localized: "Not connected to your Mac.")) }
        return try await daemon.get("v1/cards/\(card.id)/artifacts/\(index)", as: ArtifactText.self)
    }

    func loadHistory() async {
        guard let daemon else { return }
        do {
            history = try await daemon.get("v1/history?limit=200", as: [HistoryItem].self)
        } catch {
            problem = error.localizedDescription
        }
    }

    /// Stop all work now: every task, at once.
    func stopAll() async {
        await perform(String(localized: "Couldn't stop the work")) {
            try await $0.post("v1/stop")
        }
    }
}

extension Brief {
    func removing(card id: Int) -> Brief {
        var b = self
        b.cards.removeAll { $0.id == id }
        return b
    }
}

// MARK: - Previews

extension AppModel {
    /// A model with something in it, for previews.
    static func preview(linked: Bool = true) -> AppModel {
        let model = AppModel(link: linked ? .sample : nil)
        model.sample = true
        if linked {
            model.brief = .sample
            model.messages = LeadMessage.samples
            model.history = HistoryItem.samples
            model.connection = .live
        }
        return model
    }
}

extension MacLink {
    static let sample = MacLink(hosts: ["100.101.1.2"], port: 7517, mac: "Studio Mac", deviceId: "p1", token: "mp_sample", lastHost: nil)
}
