// Pico in the Dynamic Island (docs/design/mascot.md): a Live Activity while work runs or something
// needs you. Its compact view is Pico in its pose on the left and a count on the right (3 running,
// 2 need you, 1 blocked, ✓ 4 done); the minimal view, Pico alone. While the app is open it moves
// it itself, as the brief changes; the rest of the time the Mac does, through Apple's push service
// (`crates/daemon/src/island.rs`, the same rules): it starts one when there's none, moves it, and
// ends it. The app tells the Mac Apple's addresses for that (`IslandToken`). As the Mac's menu bar
// Pico (`ui/src/lib/icons/tray.ts`).

import ActivityKit
import Foundation

/// What the island shows, from the brief and the connection; nil when there's nothing to show.
struct IslandState: Equatable, Sendable {
    var pose: PicoPose
    var label: String
    var count: Int
    /// When to look again (work done shows for ten minutes).
    var until: Date?
    /// What needs you most, for its colour: `urgent`, `decision` or `card` (the Mac island's points).
    var ahead: String?

    /// How long Pico shows work just finished.
    static let doneFor: TimeInterval = 10 * 60

    /// The most pressing first: what needs you, what's blocked, work going on (a worker at it, or
    /// the lead thinking about what you said), and work just finished. Nothing while idle, or while
    /// the Mac can't be reached (Pico then sleeps in an island already showing: `offline`).
    static func from(_ brief: Brief?, connected: Bool, now: Date = .now) -> IslandState? {
        guard connected, let brief else { return nil }
        // Good news (work finished) is worth knowing, but doesn't need you.
        let cards = brief.cards.filter { $0.tone != .done }
        let needs = brief.needsYou.count + cards.count
        if needs > 0 {
            let urgent = brief.needsYou.contains { $0.priority == .p0 } || cards.contains { $0.priority == .p0 || ($0.tone == .alert && !$0.keep) }
            let ahead = urgent ? "urgent" : brief.needsYou.isEmpty ? "card" : "decision"
            // Only what you haven't opened (on any device) lights up; what you've seen still counts.
            let unseen = brief.needsYou.contains { !brief.opened.contains("d\($0.decisionId)") } || cards.contains { !brief.opened.contains("c\($0.id)") }
            return IslandState(pose: .needs, label: needs == 1 ? "needs you" : "need you", count: needs, ahead: unseen ? ahead : nil)
        }
        if !brief.blocked.isEmpty { return IslandState(pose: .blocked, label: "blocked", count: brief.blocked.count) }
        let running = brief.inProgress.filter { $0.status == .running || $0.status == .starting }.count
        if running > 0 { return IslandState(pose: .working, label: "running", count: running) }
        if !brief.pending.isEmpty { return IslandState(pose: .working, label: "thinking", count: 0) }
        let recent = brief.done.filter { now.timeIntervalSince($0.lastActivityAt) < doneFor }
        if let last = recent.map(\.lastActivityAt).max() {
            return IslandState(pose: .done, label: "done", count: recent.count, until: last.addingTimeInterval(doneFor))
        }
        return nil
    }
}

extension IslandState {
    /// The app can't reach the Mac: Pico asleep, as in the Mac's menu bar when the daemon's away.
    static let offline = IslandState(pose: .asleep, label: String(localized: "Mac disconnected"), count: 0)

    /// How long what's shown holds without a word from the Mac or the app: past it, the
    /// activity is stale and shows Pico asleep, "Mac disconnected" (as the Mac's `ALIVE_FOR`).
    static let aliveFor: TimeInterval = 15 * 60
}

/// `POST /v1/devices/{id}/island`: where the Mac starts Pico's activity and moves it (both none:
/// the island is off). As `IslandRegistration` on the Mac.
struct IslandRegistration: Encodable, Equatable {
    var start: String?
    var activity: String?
    /// Which push service (`Notes.service`).
    var env: String
    /// The accent's shade Pico is drawn in.
    var colour: UInt32
    /// Which app: Pico, or Pico Dev (a developer build).
    var topic = Bundle.main.bundleIdentifier
}

/// Apple's addresses for Pico's activity, as they come: the one that starts it (push-to-start),
/// each running one's, and that one ending.
enum IslandToken: Equatable, Sendable {
    case start(String)
    case activity(id: String, token: String)
    case ended(id: String)
}

/// The Live Activity: started when there's something to show, updated as it changes, ended when
/// there's nothing.
@MainActor
final class Island {
    static let shared = Island()

    private var shown: IslandState?
    /// The colour it was last shown in: a new accent shows at once, not at the next change.
    private var shownColour: UInt32?
    private var spin: Double = 0
    /// When it was last shown: shown again, unchanged, before it goes stale.
    private var shownAt: Date?
    private var recheck: Task<Void, Never>?
    /// The activities whose tokens are followed (`follow`), by id.
    private static var followed: Set<String> = []

    /// Shows `state` in the accent's colour, or ends the activity (`nil`). `again` runs when it
    /// changes on its own (work done stops showing).
    func show(_ state: IslandState?, colour: UInt32, again: @escaping @MainActor @Sendable () -> Void) async {
        recheck?.cancel()
        if let until = state?.until {
            recheck = Task {
                try? await Task.sleep(for: .seconds(max(1, until.timeIntervalSinceNow)))
                guard !Task.isCancelled else { return }
                again()
            }
        }
        guard let state else {
            shown = nil
            shownColour = nil
            await Self.apply(nil)
            return
        }
        // The working arc moves a step each update.
        if state.pose == .working { spin = (spin + 45).truncatingRemainder(dividingBy: 360) }
        let fresh = shownAt.map { Date.now.timeIntervalSince($0) < IslandState.aliveFor / 2 } ?? false
        if state == shown, colour == shownColour, state.pose != .working, fresh { return }
        shown = state
        shownColour = colour
        shownAt = .now
        await Self.apply(ActivityContent(
            state: PicoActivityAttributes.ContentState(pose: state.pose, label: state.label, count: state.count, spin: spin, colour: colour, ahead: state.ahead),
            staleDate: .now.addingTimeInterval(IslandState.aliveFor)))
    }

    /// The Mac can't be reached: Pico sleeps in the island, if it's showing (one isn't started
    /// just to say so). The Mac's next push, or the app reaching it again, wakes it.
    func showOffline(colour: UInt32) async {
        recheck?.cancel()
        recheck = nil
        let state = IslandState.offline
        guard state != shown || colour != shownColour else { return }
        shown = state
        shownColour = colour
        await Self.apply(
            ActivityContent(
                state: PicoActivityAttributes.ContentState(pose: state.pose, label: state.label, count: 0, spin: 0, colour: colour),
                staleDate: nil),
            start: false)
    }

    /// Leaves the activity as it is, for the Mac to move (the app went to the background, or
    /// can't reach the Mac).
    func leave() {
        recheck?.cancel()
        recheck = nil
        shown = nil
        shownColour = nil
    }

    /// Starts, updates or ends (`nil`) Pico's activity: the one running, looked up here, where
    /// ActivityKit's calls run, rather than kept on the main actor. Only one runs: one the Mac
    /// started while the app started its own is ended.
    nonisolated private static func apply(_ content: ActivityContent<PicoActivityAttributes.ContentState>?, start: Bool = true) async {
        let running = Activity<PicoActivityAttributes>.activities.filter { $0.activityState == .active }
        guard let content else {
            for activity in Activity<PicoActivityAttributes>.activities { await activity.end(nil, dismissalPolicy: .immediate) }
            return
        }
        if let activity = running.first {
            await activity.update(content)
            for extra in running.dropFirst() { await extra.end(nil, dismissalPolicy: .immediate) }
        } else if start, ActivityAuthorizationInfo().areActivitiesEnabled {
            // `.token`: Apple gives it an address the Mac moves it at.
            _ = try? Activity.request(attributes: PicoActivityAttributes(), content: content, pushType: .token)
        }
    }

    /// Follows Apple's addresses for Pico's activity for as long as the app runs (`got` each as it
    /// comes): the push-to-start token, and each activity's own (the app's, or one the Mac
    /// started, for which Apple wakes the app).
    nonisolated static func follow(_ got: @escaping @Sendable (IslandToken) async -> Void) {
        Task.detached {
            for await data in Activity<PicoActivityAttributes>.pushToStartTokenUpdates {
                await got(.start(data.hex))
            }
        }
        Task.detached {
            for activity in Activity<PicoActivityAttributes>.activities { await followActivity(activity.id, got) }
            for await activity in Activity<PicoActivityAttributes>.activityUpdates {
                await followActivity(activity.id, got)
            }
        }
    }

    /// One activity's token as it comes and changes, and its end.
    nonisolated private static func followActivity(_ id: String, _ got: @escaping @Sendable (IslandToken) async -> Void) async {
        guard await MainActor.run(body: { followed.insert(id).inserted }) else { return }
        Task.detached {
            guard let activity = Activity<PicoActivityAttributes>.activities.first(where: { $0.id == id }) else { return }
            for await data in activity.pushTokenUpdates { await got(.activity(id: id, token: data.hex)) }
        }
        Task.detached {
            guard let activity = Activity<PicoActivityAttributes>.activities.first(where: { $0.id == id }) else { return }
            for await state in activity.activityStateUpdates where state == .ended || state == .dismissed {
                await got(.ended(id: id))
                _ = await MainActor.run { followed.remove(id) }
                return
            }
        }
    }
}

extension Data {
    /// As Apple's tokens are written: lowercase hex.
    var hex: String { map { String(format: "%02x", $0) }.joined() }
}
