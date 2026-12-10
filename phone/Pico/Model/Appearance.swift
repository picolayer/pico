// How Pico looks on this iPhone (Settings → Appearance), as on the Mac: the theme, the accent
// (Pico's colour for marks: what's running, what's suggested, the caret) and the app icon. Kept
// on the phone; the Mac keeps its own.

import AppIntents
import Observation
import SwiftUI
import UIKit

enum Theme: String, CaseIterable, Identifiable, Sendable {
    case system, light, dark

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .system: "System"
        case .light: "Light"
        case .dark: "Dark"
        }
    }

    var scheme: ColorScheme? {
        switch self {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }
}

/// The Mac's accents (`ui/src/lib/pico.svelte.ts` `ACCENTS`): the dark theme's shade, then the
/// light one's.
enum Accent: String, CaseIterable, Identifiable, Sendable {
    case teal, blue, violet, pink, orange, lime

    var id: Self { self }

    var shades: (dark: UInt32, light: UInt32) {
        switch self {
        case .teal: (0x00F0C8, 0x0E9682)
        case .blue: (0x4DB8FF, 0x2563D6)
        case .violet: (0xA78BFA, 0x6D4FD8)
        case .pink: (0xFF5CC8, 0xC4258F)
        case .orange: (0xFFA84D, 0xC26A00)
        case .lime: (0xB8F548, 0x4D7C0F)
        }
    }

    var color: Color {
        let (dark, light) = shades
        return Color(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
    }

    var title: String { rawValue.capitalized }

    /// The build's own, until you choose one: Pico's teal, or blue for a developer build (Pico
    /// Dev), as the Mac's.
    static var own: Accent {
        #if DEBUG
        .blue
        #else
        .teal
        #endif
    }
}

/// The app icon's style (Settings → Appearance → App icon), as the Mac's (`ui/src/lib/icons/art.ts`,
/// which draws them all; `ui/scripts/app-icons.ts` makes this app's icon sets and previews from it).
enum IconStyle: String, CaseIterable, Identifiable, Sendable {
    case soft3d = "soft-3d", ring, ring3d = "ring-3d", bevel, pixel, white3d = "white-3d", neon, metal, halftone, crt,
         eclipse, blueprint, blueprint3d = "blueprint-3d", pico

    var id: Self { self }

    var title: String {
        switch self {
        case .soft3d: "Soft 3D"
        case .ring: "Classic"
        case .ring3d: "3D"
        case .bevel: "Bevel"
        case .pixel: "Pixel"
        case .white3d: "White 3D"
        case .neon: "Neon tube"
        case .metal: "Metal"
        case .halftone: "Halftone"
        case .crt: "CRT"
        case .eclipse: "Eclipse"
        case .blueprint: "Blueprint"
        case .blueprint3d: "Blueprint 3D"
        case .pico: "Pico"
        }
    }

    /// The colours it takes: none for the ones with their own (the metal, the blueprints).
    var colours: [IconColour] {
        let accents = Accent.allCases.map(IconColour.init)
        switch self {
        case .soft3d: return accents + [.white, .aurora, .sunset, .ocean]
        case .white3d: return accents + [.sunset, .aurora, .ocean]
        case .metal, .blueprint, .blueprint3d: return []
        default: return accents
        }
    }

    /// The colour it's drawn in: the one chosen (nil: the accent), or the accent if it can't take
    /// that, or its first; nil for a style with its own colours (the Mac's `iconColour`).
    func colour(_ chosen: IconColour?, accent: Accent) -> IconColour? {
        guard !colours.isEmpty else { return nil }
        let want = chosen ?? IconColour(accent)
        return colours.contains(want) ? want : colours.contains(IconColour(accent)) ? IconColour(accent) : colours[0]
    }

    /// The icon's name, as its icon set and preview are named: `soft-3d-teal`, `metal`.
    func name(_ colour: IconColour?) -> String {
        colour.map { "\(rawValue)-\($0.rawValue)" } ?? rawValue
    }
}

/// A colour an app icon can take: an accent, white, or a gradient.
enum IconColour: String, CaseIterable, Identifiable, Sendable {
    case teal, blue, violet, pink, orange, lime, white, sunset, aurora, ocean

    var id: Self { self }

    init(_ accent: Accent) { self = IconColour(rawValue: accent.rawValue)! }

    /// How it shows in the picker: the accent's bright shade, white, or a gradient's colours.
    var swatch: [Color] {
        let hex: [UInt32] = switch self {
        case .teal, .blue, .violet, .pink, .orange, .lime: [Accent(rawValue: rawValue)!.shades.dark]
        case .white: [0xFFFFFF]
        case .sunset: [0x9B7BFF, 0xF06FC0, 0xFF9A5C]
        case .aurora: [0x2FF0CF, 0x3FA9E8, 0x7B5CF0]
        case .ocean: [0x7CF2D6, 0x27B8C9, 0x2D63E0]
        }
        return hex.map { Color(uiColor: UIColor(hex: $0)) }
    }
}

/// The app icon chosen: a style, and its colour (nil follows the accent).
struct IconChoice: Equatable, Sendable {
    var style: IconStyle
    var colour: IconColour?

    /// The icon a build has unless you choose another: Pico's (soft 3D in the accent), or a
    /// developer build's blueprint (as the Mac's built outside its release).
    static var own: IconChoice {
        #if DEBUG
        IconChoice(style: .blueprint3d, colour: nil)
        #else
        IconChoice(style: .soft3d, colour: nil)
        #endif
    }

    /// The icon set iOS shows for the icon `name` (nil: the app's own). A Debug build's own is the
    /// blueprint 3D's set (`project.yml`), and Pico's is then the `AppIcon` set.
    static func alternate(_ name: String, debug: Bool) -> String? {
        switch (name, debug) {
        case ("soft-3d-teal", false), ("blueprint-3d", true): nil
        case ("soft-3d-teal", true): "AppIcon"
        default: "AppIcon-\(name)"
        }
    }
}

/// What the usage around the gear says: how much is used (the default), or how much is left.
enum UsageShows: String, CaseIterable, Identifiable, Sendable {
    case used, left

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .used: "% used"
        case .left: "% left"
        }
    }
}

/// How the home screen is laid out: the tabs (Inbox, Tasks, History, Chat), or Now and Threads
/// (what needs you now, and every thread of work from start to end).
enum HomeLayout: String, CaseIterable, Identifiable, Sendable {
    case tabs, threads

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .tabs: "Tabs"
        case .threads: "Now and Threads"
        }
    }

    /// The tabs it shows, in order.
    var tabs: [HomeTab] {
        switch self {
        case .tabs: [.cards, .tasks, .history, .chat]
        case .threads: [.cards, .threads]
        }
    }
}

@MainActor
@Observable
final class Appearance {
    static let shared = Appearance()

    private let defaults: UserDefaults

    var theme: Theme {
        didSet { defaults.set(theme.rawValue, forKey: Keys.theme) }
    }

    var accent: Accent {
        didSet {
            // The build's own isn't kept as a choice: it stays the build's own.
            if accent == .own { defaults.removeObject(forKey: Keys.accent) } else { defaults.set(accent.rawValue, forKey: Keys.accent) }
            tellCamera()
        }
    }

    /// The lock screen's camera draws Pico in your accent too, with the camera's modes: it can't
    /// read the app's settings, so it's told (`PicoCaptureContext`).
    func tellCamera() {
        let context = PicoCaptureContext(colour: accent.shades.dark, modes: CameraModes.saved().map(\.forLockScreen))
        Task { try? await PicoCaptureIntent.updateAppContext(context) }
    }

    /// The app icon chosen, or the build's own.
    var icon: IconChoice {
        didSet {
            defaults.set(icon.style.rawValue, forKey: Keys.icon)
            defaults.set(icon.colour?.rawValue ?? "accent", forKey: Keys.iconColour)
        }
    }

    /// The usage around the gear: how much is used, or left (Settings → Usage).
    var usageShows: UsageShows {
        didSet { defaults.set(usageShows.rawValue, forKey: Keys.usageShows) }
    }

    /// Pico in the Dynamic Island while work runs or something needs you.
    var island: Bool {
        didSet { defaults.set(island, forKey: Keys.island) }
    }

    /// The home screen's layout: the tabs, or Now and Threads.
    var layout: HomeLayout {
        didSet { defaults.set(layout.rawValue, forKey: Keys.layout) }
    }

    private enum Keys {
        static let theme = "appearance.theme"
        static let accent = "appearance.accent"
        static let icon = "appearance.icon"
        static let iconColour = "appearance.icon.colour"
        static let island = "appearance.island"
        static let usageShows = "usage.shows"
        static let layout = "appearance.layout"
    }

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        theme = defaults.string(forKey: Keys.theme).flatMap(Theme.init) ?? .system
        accent = defaults.string(forKey: Keys.accent).flatMap(Accent.init) ?? .own
        icon = defaults.string(forKey: Keys.icon).flatMap(IconStyle.init).map {
            IconChoice(style: $0, colour: defaults.string(forKey: Keys.iconColour).flatMap(IconColour.init))
        } ?? .own
        island = defaults.object(forKey: Keys.island) as? Bool ?? true
        usageShows = defaults.string(forKey: Keys.usageShows).flatMap(UsageShows.init) ?? .used
        layout = defaults.string(forKey: Keys.layout).flatMap(HomeLayout.init) ?? .tabs
    }

    /// The name of the icon shown: the style chosen, in its colour.
    var iconName: String {
        icon.style.name(icon.style.colour(icon.colour, accent: accent))
    }

    /// The home screen's icon, as chosen. iOS says so in an alert of its own.
    func applyIcon() async {
        #if DEBUG
        let name = IconChoice.alternate(iconName, debug: true)
        #else
        let name = IconChoice.alternate(iconName, debug: false)
        #endif
        let app = UIApplication.shared
        guard app.supportsAlternateIcons, app.alternateIconName != name else { return }
        try? await app.setAlternateIconName(name)
    }
}
