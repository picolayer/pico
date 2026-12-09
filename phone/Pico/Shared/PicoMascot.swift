// Pico, the mascot: the ring with a face, as a 24×24 sprite in a pose (as the Mac's
// `ui/src/lib/icons/art.ts` `picoSprite`), and Pico in the Dynamic Island. Shared by the app and
// its Live Activity (`PicoActivity`), which can't see the app's own types: colours travel as hex.

import ActivityKit
import SwiftUI

/// What Pico is doing, as the brief says.
enum PicoPose: String, Codable, Hashable, Sendable, CaseIterable {
    case idle, working, needs, blocked, done, asleep
}

/// Pico's cells, for a pose and a colour.
enum PicoSprite {
    struct Cell: Equatable {
        var x: Int
        var y: Int
        var colour: UInt32
        var opacity: Double
    }

    /// Pico in `pose`, in `colour` (its ring steps a little darker row by row; its eyes are the
    /// colour's palest). `spin` turns the working arc, in degrees.
    static func cells(_ pose: PicoPose, colour c: UInt32, spin: Double = 0) -> [Cell] {
        var cells: [Cell] = []
        let mid = 11.5
        let hole = mix(0x050C0A, c, 0.06)
        func rowColour(_ y: Int) -> UInt32 { mix(c, darker(c, 0.25), Double(min(7, y / 3)) / 7) }
        for y in 0..<24 {
            for x in 0..<24 {
                let d = hypot(Double(x) - mid, Double(y) - mid)
                if d <= 8.4 {
                    cells.append(Cell(x: x, y: y, colour: hole, opacity: 1))
                } else if d <= 10.7 {
                    let a = (atan2(Double(y) - mid, Double(x) - mid) * 180 / .pi + 450).truncatingRemainder(dividingBy: 360)
                    var col = rowColour(y), op = 1.0
                    if pose == .asleep { col = darker(c, 0.62) }
                    if pose == .working {
                        let r = (a - spin + 360).truncatingRemainder(dividingBy: 360)
                        if r > 250 { col = darker(c, 0.67) } else if r > 210 { op = 0.55 }
                    }
                    if pose == .blocked, a >= 26, a <= 60 { continue }
                    cells.append(Cell(x: x, y: y, colour: col, opacity: op))
                }
            }
        }
        let limb = pose == .asleep ? darker(c, 0.62) : darker(c, 0.22)
        for (x, y) in [(0, 13), (23, 13), (0, 14), (23, 14), (7, 23), (8, 23), (15, 23), (16, 23)] {
            cells.append(Cell(x: x, y: y, colour: limb, opacity: 1))
        }
        let eye = mix(c, 0xFFFFFF, 0.9)
        func put(_ points: [(Int, Int)], _ colour: UInt32 = eye) {
            cells += points.map { Cell(x: $0.0, y: $0.1, colour: colour, opacity: 1) }
        }
        switch pose {
        case .idle:
            put([(8, 9), (8, 10), (8, 11), (9, 9), (9, 10), (9, 11), (14, 9), (14, 10), (14, 11), (15, 9), (15, 10), (15, 11)])
            put([(10, 14), (13, 14), (11, 15), (12, 15)])
        case .working:
            put([(9, 10), (10, 10), (9, 11), (10, 11), (15, 10), (16, 10), (15, 11), (16, 11)])
            put([(11, 15), (12, 15), (13, 15)])
        case .needs:
            put([(7, 8), (8, 8), (9, 8), (7, 9), (8, 9), (9, 9), (7, 10), (8, 10), (9, 10),
                 (14, 8), (15, 8), (16, 8), (14, 9), (15, 9), (16, 9), (14, 10), (15, 10), (16, 10)])
            put([(11, 14), (12, 14), (11, 15), (12, 15)])
        case .done:
            put([(7, 11), (8, 10), (9, 10), (10, 11), (13, 11), (14, 10), (15, 10), (16, 11)])
            put([(9, 14), (14, 14), (10, 15), (11, 15), (12, 15), (13, 15)])
        case .asleep:
            let dim = mix(darker(c, 0.1), 0xFFFFFF, 0.2)
            put([(7, 11), (8, 11), (9, 11), (14, 11), (15, 11), (16, 11)], dim)
            put([(11, 15), (12, 15)], dim)
        case .blocked:
            put([(7, 8), (8, 9), (9, 10), (8, 11), (7, 12), (16, 8), (15, 9), (14, 10), (15, 11), (16, 12)])
            put([(9, 15), (10, 14), (11, 15), (12, 15), (13, 14), (14, 15)])
        }
        return cells
    }

    /// `a` mixed `t` of the way to `b`.
    static func mix(_ a: UInt32, _ b: UInt32, _ t: Double) -> UInt32 {
        func ch(_ v: UInt32, _ shift: UInt32) -> Double { Double((v >> shift) & 0xFF) }
        func one(_ shift: UInt32) -> UInt32 { UInt32((ch(a, shift) * (1 - t) + ch(b, shift) * t).rounded()) << shift }
        return one(16) | one(8) | one(0)
    }

    static func darker(_ c: UInt32, _ t: Double) -> UInt32 { mix(c, 0x000000, t) }
}

/// Pico, drawn: every cell a square, on whole pixels where it can.
struct PicoView: View {
    var pose: PicoPose
    /// The accent's bright shade.
    var colour: UInt32
    var spin: Double = 0

    var body: some View {
        Canvas { ctx, size in
            let s = min(size.width, size.height) / 24
            for cell in PicoSprite.cells(pose, colour: colour, spin: spin) {
                let rect = CGRect(x: CGFloat(cell.x) * s, y: CGFloat(cell.y) * s, width: s + 0.02, height: s + 0.02)
                ctx.fill(Path(rect), with: .color(Color(hex: cell.colour).opacity(cell.opacity)))
            }
        }
        .aspectRatio(1, contentMode: .fit)
        .accessibilityLabel("Pico")
    }
}

extension Color {
    init(hex: UInt32) {
        self.init(.sRGB, red: Double((hex >> 16) & 0xFF) / 255, green: Double((hex >> 8) & 0xFF) / 255, blue: Double(hex & 0xFF) / 255)
    }
}

// ── Pico in the Dynamic Island ───────────────────────────────────────────────────────────────────

/// Pico's Live Activity: what it shows, which the app updates as the brief changes.
struct PicoActivityAttributes: ActivityAttributes {
    struct ContentState: Codable, Hashable, Sendable {
        var pose: PicoPose
        /// What the count is of: "running", "need you", "blocked", "done".
        var label: String
        var count: Int
        /// The working arc's angle: a step each update (iOS doesn't loop animations here).
        var spin: Double
        /// The accent's bright shade.
        var colour: UInt32
        /// What needs you most: `urgent`, `decision` or `card`, for the count's colour (the Mac
        /// island's points of light); nil otherwise.
        var ahead: String? = nil
    }
}

extension PicoActivityAttributes.ContentState {
    /// The count's colour: what needs you most in its neon (red urgent, pink a decision, amber a
    /// card), as the Mac's island; else the accent.
    var countColour: UInt32 {
        guard pose == .needs else { return colour }
        switch ahead {
        case "urgent": return 0xFF3B5C
        case "decision": return 0xFF3DF0
        case "card": return 0xFFB224
        default: return colour
        }
    }

    /// The count as the island's right side shows it: "3", "✓ 4" when done, "zz" asleep (the
    /// Mac can't be reached).
    var shortCount: String {
        switch pose {
        case .done: "✓ \(count)"
        case .asleep: "zz"
        default: "\(count)"
        }
    }
    /// As shown: what the Mac last sent, or Pico asleep, "Mac disconnected", once it's stale (the
    /// Mac stopped sending: Pico quit there, or the Mac slept or lost its network).
    func shown(stale: Bool) -> Self {
        guard stale else { return self }
        var s = self
        s.pose = .asleep
        s.label = String(localized: "Mac disconnected")
        s.count = 0
        s.ahead = nil
        return s
    }

    /// The whole line: "3 running", "2 need you".
    var line: String { count > 0 ? "\(count) \(label)" : label }
}

/// The compact view's right side: the count, in the accent (dimmed asleep, as Pico is).
struct IslandCount: View {
    var state: PicoActivityAttributes.ContentState

    var body: some View {
        Text(state.shortCount)
            .font(.system(.body, design: .rounded).weight(.semibold))
            .monospacedDigit()
            .foregroundStyle(Color(hex: state.countColour).opacity(state.pose == .asleep ? 0.5 : 1))
    }
}

/// On the Lock Screen, and expanded: Pico, and what's going on.
struct IslandSummary: View {
    var state: PicoActivityAttributes.ContentState

    var body: some View {
        HStack(spacing: 12) {
            PicoView(pose: state.pose, colour: state.colour, spin: state.spin)
                .frame(width: 40, height: 40)
            VStack(alignment: .leading, spacing: 2) {
                Text("Pico")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.white.opacity(0.6))
                Text(state.line)
                    .font(.headline)
                    .foregroundStyle(.white)
            }
            Spacer(minLength: 0)
        }
    }
}
