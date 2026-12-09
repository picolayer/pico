// Each project's colour and icon (Settings → Projects), the same as on the Mac: the Mac keeps
// them, by name. A name this iPhone doesn't know shows as the default.

import SwiftUI

/// How a project looks: a colour and an icon from the apps' shared palette and set.
struct ProjectLook: Codable, Hashable, Sendable {
    /// The project, as cards name it.
    var project: String
    var color: String?
    var icon: String?
}

/// The looks the Mac keeps; set as settings come (AppModel), read by every project chip.
@MainActor @Observable
final class ProjectLooks {
    static let shared = ProjectLooks()
    var all: [ProjectLook] = []

    /// The palette, by the names the Mac uses (`ui/src/lib/looks.svelte.ts`).
    static let colors: [(value: String, title: LocalizedStringResource, hex: UInt32)] = [
        ("gray", "Gray", 0x95A2B3),
        ("red", "Red", 0xEB5757),
        ("orange", "Orange", 0xF2994A),
        ("yellow", "Yellow", 0xE2B93B),
        ("green", "Green", 0x4CB782),
        ("teal", "Teal", 0x26B5CE),
        ("blue", "Blue", 0x4EA7FC),
        ("indigo", "Indigo", 0x7C83EA),
        ("purple", "Purple", 0xB07AE6),
        ("pink", "Pink", 0xE255A1),
    ]

    /// The icons, by the Mac's names, as SF Symbols.
    static let icons: [(value: String, title: LocalizedStringResource, symbol: String)] = [
        ("box", "Box", "shippingbox"),
        ("code", "Code", "chevron.left.forwardslash.chevron.right"),
        ("terminal", "Terminal", "terminal"),
        ("bug", "Bug", "ladybug"),
        ("server", "Server", "server.rack"),
        ("database", "Database", "cylinder"),
        ("cloud", "Cloud", "cloud"),
        ("globe", "Globe", "globe"),
        ("phone", "Phone", "iphone"),
        ("cpu", "Chip", "cpu"),
        ("layers", "Layers", "square.3.layers.3d"),
        ("chart", "Chart", "chart.bar"),
        ("book", "Book", "book"),
        ("flask", "Flask", "flask"),
        ("briefcase", "Briefcase", "briefcase"),
        ("users", "People", "person.2"),
        ("house", "House", "house"),
        ("camera", "Camera", "camera"),
        ("shield", "Shield", "shield"),
        ("wrench", "Wrench", "wrench.and.screwdriver"),
        ("send", "Paper Plane", "paperplane"),
        ("zap", "Bolt", "bolt"),
        ("leaf", "Leaf", "leaf"),
        ("heart", "Heart", "heart"),
        ("star", "Star", "star"),
    ]

    /// What you picked for `project`, if anything.
    func look(_ project: String?) -> ProjectLook? {
        guard let project else { return nil }
        let key = project.trimmingCharacters(in: .whitespaces).lowercased()
        return all.first { $0.project.trimmingCharacters(in: .whitespaces).lowercased() == key }
    }

    /// The picked colour's hex, if one was picked.
    func hex(_ project: String) -> UInt32? {
        guard let picked = look(project)?.color else { return nil }
        return Self.colors.first { $0.value == picked }?.hex
    }

    /// The picked icon's SF Symbol, if one was picked.
    func symbol(_ project: String?) -> String? {
        guard let picked = look(project)?.icon else { return nil }
        return Self.icons.first { $0.value == picked }?.symbol
    }

    /// The look `project` has after `change` (nil: as it was; "": back to its own), and the rest.
    func changed(_ project: String, color: String?? = nil, icon: String?? = nil) -> [ProjectLook] {
        let key = project.trimmingCharacters(in: .whitespaces).lowercased()
        let before = look(project)
        var next = ProjectLook(project: project, color: before?.color, icon: before?.icon)
        if let color { next.color = color }
        if let icon { next.icon = icon }
        let rest = all.filter { $0.project.trimmingCharacters(in: .whitespaces).lowercased() != key }
        return next.color == nil && next.icon == nil ? rest : rest + [next]
    }
}
