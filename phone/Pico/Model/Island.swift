// Pico in the Dynamic Island (docs/design/mascot.md): a Live Activity while work runs or something
// needs you. Its compact view is Pico in its pose on the left and a count on the right (3 running,
// 2 need you, 1 blocked, ✓ 4 done); the minimal view, Pico alone. The app updates it as the brief
// changes, so it moves while Pico is open or connected (Live Activity pushes from the Mac need the
// APNs key, not set up yet). As the Mac's menu bar Pico (`ui/src/lib/icons/tray.ts`).

import ActivityKit
import Foundation

/// What the island shows, from the brief and the connection; nil when there's nothing to show.
struct IslandState: Equatable, Sendable {
    var pose: PicoPose
    var label: String
    var count: Int
    /// When to look again (work done shows for ten minutes).
    var until: Date?

    /// How long Pico shows work just finished.
    static let doneFor: TimeInterval = 10 * 60

    /// The most pressing first: what needs you, what's blocked, work going on (a worker at it, or
    /// the lead thinking about what you said), and work just finished. Nothing while idle, or while
    /// the Mac can't be reached (the island isn't the place to say so).
    static func from(_ brief: Brief?, connected: Bool, now: Date = .now) -> IslandState? {
        guard connected, let brief else { return nil }
        let needs = brief.needsYou.count + brief.cards.count
        if needs > 0 { return IslandState(pose: .needs, label: needs == 1 ? "needs you" : "need you", count: needs) }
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

/// The Live Activity: started when there's something to show, updated as it changes, ended when
/// there's nothing.
@MainActor
final class Island {
    static let shared = Island()

    private var shown: IslandState?
    private var spin: Double = 0
    private var recheck: Task<Void, Never>?

    /// Shows `state` in the accent's colour, or ends the activity (`nil`).
    func show(_ state: IslandState?, colour: UInt32, brief: @escaping @MainActor @Sendable () -> IslandState?) async {
        recheck?.cancel()
        if let until = state?.until {
            recheck = Task { [weak self] in
                try? await Task.sleep(for: .seconds(max(1, until.timeIntervalSinceNow)))
                guard !Task.isCancelled else { return }
                await self?.show(brief(), colour: colour, brief: brief)
            }
        }
        guard let state else {
            shown = nil
            await Self.apply(nil)
            return
        }
        // The working arc moves a step each update.
        if state.pose == .working { spin = (spin + 45).truncatingRemainder(dividingBy: 360) }
        if state == shown, state.pose != .working { return }
        shown = state
        await Self.apply(ActivityContent(
            state: PicoActivityAttributes.ContentState(pose: state.pose, label: state.label, count: state.count, spin: spin, colour: colour),
            staleDate: state.until))
    }

    /// Starts, updates or ends (`nil`) Pico's activity: the one running, looked up here, where
    /// ActivityKit's calls run, rather than kept on the main actor.
    nonisolated private static func apply(_ content: ActivityContent<PicoActivityAttributes.ContentState>?) async {
        let running = Activity<PicoActivityAttributes>.activities
        guard let content else {
            for activity in running { await activity.end(nil, dismissalPolicy: .immediate) }
            return
        }
        if let activity = running.first(where: { $0.activityState == .active }) {
            await activity.update(content)
        } else if ActivityAuthorizationInfo().areActivitiesEnabled {
            _ = try? Activity.request(attributes: PicoActivityAttributes(), content: content)
        }
    }
}
