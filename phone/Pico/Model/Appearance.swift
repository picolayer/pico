// How Pico looks on this iPhone (Settings → Appearance), as on the Mac: the theme, the accent
// (Pico's colour for marks: what's running, what's suggested, the caret) and the app icon. Kept
// on the phone; the Mac keeps its own.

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
}

/// The app icon's look, as the Mac's Dock icon: grey falling to black, black, or white.
enum IconStyle: String, CaseIterable, Identifiable, Sendable {
    case graphite, black, light

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .graphite: "Graphite"
        case .black: "Black"
        case .light: "Light"
        }
    }

    /// The alternate icon for this look in `accent` (`AppIcon-graphite-blue`); nil for the one
    /// the app ships with (black and teal).
    func iconName(_ accent: Accent) -> String? {
        self == .black && accent == .teal ? nil : "AppIcon-\(rawValue)-\(accent.rawValue)"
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
        didSet { defaults.set(accent.rawValue, forKey: Keys.accent) }
    }

    var iconStyle: IconStyle {
        didSet { defaults.set(iconStyle.rawValue, forKey: Keys.icon) }
    }

    private enum Keys {
        static let theme = "appearance.theme"
        static let accent = "appearance.accent"
        static let icon = "appearance.icon"
    }

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        theme = defaults.string(forKey: Keys.theme).flatMap(Theme.init) ?? .system
        accent = defaults.string(forKey: Keys.accent).flatMap(Accent.init) ?? .teal
        iconStyle = defaults.string(forKey: Keys.icon).flatMap(IconStyle.init) ?? .black
    }

    /// The home screen's icon in the look and accent chosen. iOS says so in an alert of its own.
    func applyIcon() async {
        let name = iconStyle.iconName(accent)
        let app = UIApplication.shared
        guard app.supportsAlternateIcons, app.alternateIconName != name else { return }
        try? await app.setAlternateIconName(name)
    }
}
