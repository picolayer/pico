// Pico's look, as on the Mac (`ui/src/app.css`, `docs/ui.md`): black, white and greys do the
// work; colour is for meaning only (marks, chips, a status point). Light and dark from the same
// names, following the phone's appearance.

import SwiftUI
import UIKit

private enum Palette {
    static let canvas = dynamic(light: 0xFFFFFF, dark: 0x000000)
    static let raised = dynamic(light: 0xF3F4F7, dark: 0x0D0D10)
    static let hairline = dynamic(light: 0xE4E6EB, dark: 0x1A1B20)
    static let hairlineStrong = dynamic(light: 0xD0D4DC, dark: 0x2A2C33)
    static let ink = dynamic(light: 0x1B1E23, dark: 0xF4F4F6)
    static let muted = dynamic(light: 0x5A616D, dark: 0x9B9CA6)
    static let dim = dynamic(light: 0x8A909B, dark: 0x5E5F69)
    // The island's points of light: amber for cards, pink for decisions.
    static let amber = dynamic(light: 0xC26A00, dark: 0xFFB547)
    static let decision = dynamic(light: 0xC4258F, dark: 0xFF5CC8)
    // Claude's own orange, for a Claude artifact's mark.
    static let claude = dynamic(light: 0xC15F3C, dark: 0xD97757)

    static func dynamic(light: UInt32, dark: UInt32) -> Color {
        Color(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
    }
}

extension ShapeStyle where Self == Color {
    /// The page: black in dark mode, white in light.
    static var canvas: Color { Palette.canvas }
    /// A little off the page: fields, pressed rows.
    static var raised: Color { Palette.raised }
    /// Lines that separate things, barely there.
    static var hairline: Color { Palette.hairline }
    /// Edges you're meant to see: chips, fields, options.
    static var hairlineStrong: Color { Palette.hairlineStrong }
    static var ink: Color { Palette.ink }
    static var muted: Color { Palette.muted }
    static var dim: Color { Palette.dim }
    /// Pico's accent (teal unless you chose another, Settings → Appearance), for marks only
    /// (running, suggested, the caret): not the app's tint, which is black or white for buttons
    /// and links. A view that shows it follows a change at once.
    @MainActor static var accentMark: Color { Appearance.shared.accent.color }
    static var amber: Color { Palette.amber }
    static var decision: Color { Palette.decision }
    static var claude: Color { Palette.claude }
}

extension UIColor {
    convenience init(hex: UInt32) {
        self.init(
            red: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255,
            alpha: 1
        )
    }
}

/// A group's name over its rows: "Decide 2", with its point of colour.
struct GroupHeader: View {
    let title: Text
    var count: Int?
    var color: Color?

    init(title: LocalizedStringKey, count: Int? = nil, color: Color? = nil) {
        self.init(text: Text(title), count: count, color: color)
    }

    /// A name made up as it goes (a day), not one to translate.
    init(text: Text, count: Int? = nil, color: Color? = nil) {
        self.title = text
        self.count = count
        self.color = color
    }

    var body: some View {
        HStack(spacing: 7) {
            if let color {
                Circle().fill(color).frame(width: 6, height: 6)
            }
            title
                .foregroundStyle(.muted)
            if let count {
                Text(count, format: .number)
                    .foregroundStyle(.dim)
            }
        }
        .font(.footnote.weight(.semibold))
        .textCase(nil)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }
}

/// The project a card is about, after its space (`Amplified › monorepo`), in the project's own
/// colour: the same colour as on the Mac, so you learn to spot it.
struct ProjectChip: View {
    let name: String?
    var space: String?

    var body: some View {
        let hue = Self.color(name ?? space ?? "")
        HStack(spacing: 4) {
            if let space {
                Text(space).opacity(0.75)
                if name != nil { Text("›").opacity(0.5) }
            }
            if let name {
                if let symbol = ProjectLooks.shared.symbol(name) {
                    Image(systemName: symbol).font(.caption2.weight(.semibold)).accessibilityHidden(true)
                }
                Text(name)
            }
        }
        .lineLimit(1)
        .font(.caption.weight(.medium))
        .foregroundStyle(hue)
        .padding(.horizontal, 9)
        .frame(minHeight: 22)
        .background(hue.opacity(0.14), in: .capsule)
        .accessibilityElement(children: .combine)
    }

    private static let hues: [UInt32] = [0x7AA2F7, 0xBB9AF7, 0xE0AF68, 0x7DCFFF, 0xF7768E, 0x9ECE6A, 0xFF9E64, 0xC099FF]

    /// The Mac's `projectColor`: the colour picked for it, else a hash of the name picks one of
    /// eight hues. Darker in light mode, so it reads on white.
    @MainActor
    static func color(_ name: String) -> Color {
        var h: UInt32 = 0
        for unit in name.utf16 { h = h &* 31 &+ UInt32(unit) }
        let hex = ProjectLooks.shared.hex(name) ?? hues[Int(h % UInt32(hues.count))]
        return Color(uiColor: UIColor { traits in
            let c = UIColor(hex: hex)
            guard traits.userInterfaceStyle != .dark else { return c }
            var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
            c.getRed(&r, green: &g, blue: &b, alpha: &a)
            return UIColor(red: r * 0.6, green: g * 0.6, blue: b * 0.6, alpha: a)
        })
    }
}

/// A pull request or issue the card is about, as a quiet outlined pill; its icon and colour say
/// where it is (open, a draft, merged, closed; done, not planned), as GitHub last said.
struct RefChip: View {
    let text: String
    var symbol: String?
    var tint: Color?

    var body: some View {
        HStack(spacing: 4) {
            if let symbol { Image(systemName: symbol).imageScale(.small).foregroundStyle(tint ?? .muted) }
            Text(text).lineLimit(1)
        }
        .font(.caption.weight(.medium))
        .foregroundStyle(.muted)
        .padding(.horizontal, 8)
        .frame(minHeight: 22)
        .overlay(Capsule().strokeBorder(.hairlineStrong, lineWidth: 1))
    }
}

extension RefChip {
    init(_ ref: WorkRef) {
        self.init(text: ref.id, symbol: ref.symbol, tint: ref.tint)
    }
}

/// An id, for working on Pico (developer mode): `c95`, `d12`, `t58`.
struct DevId: View {
    @Environment(AppModel.self) private var model
    let id: String

    var body: some View {
        if model.developer {
            Text(id)
                .font(.caption2.monospaced())
                .foregroundStyle(.dim)
                .textSelection(.enabled)
                .accessibilityLabel("Id \(id)")
        }
    }
}

/// The one filled control on a screen (Send): ink on the page's colour.
struct PrimaryButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.body.weight(.semibold))
            .foregroundStyle(.canvas)
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(.ink, in: .capsule)
            .opacity(enabled ? (configuration.isPressed ? 0.75 : 1) : 0.35)
            .animation(.snappy(duration: 0.15), value: configuration.isPressed)
    }
}

/// Every other button that isn't a toolbar's: an outline, filled faintly while pressed.
struct OutlineButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(.ink)
            .padding(.horizontal, 16)
            .frame(minHeight: 40)
            .background(configuration.isPressed ? Color.raised : .clear, in: .capsule)
            .overlay(Capsule().strokeBorder(.hairlineStrong, lineWidth: 1))
            .opacity(enabled ? 1 : 0.4)
    }
}

/// A tappable block (an option, a step, a file): an outlined rounded box that fills faintly while
/// pressed.
struct BlockButtonStyle: ButtonStyle {
    var strong = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(14)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(configuration.isPressed ? Color.raised : .clear, in: .rect(cornerRadius: 14))
            .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(strong ? Color.hairlineStrong : .hairline, lineWidth: 1))
            .contentShape(.rect(cornerRadius: 14))
    }
}

extension View {
    /// While you're typing, a tap here puts the keyboard away (what you typed stays); taps still
    /// reach what's under them.
    func dismissesKeyboard(_ focus: FocusState<Bool>.Binding) -> some View {
        simultaneousGesture(
            TapGesture().onEnded { focus.wrappedValue = false },
            including: focus.wrappedValue ? .all : .subviews
        )
    }

    /// A list in Pico's look: plain, on the page, thin lines, no chevrons.
    func picoList() -> some View {
        listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(.canvas)
            .listRowSeparatorTint(.hairline)
            .listSectionSeparator(.hidden)
            .navigationLinkIndicatorVisibility(.hidden)
    }

    /// A list row on the page, with room on both sides.
    func picoRow() -> some View {
        listRowBackground(Color.canvas)
            .listRowInsets(EdgeInsets(top: 12, leading: 20, bottom: 12, trailing: 20))
    }
}

#Preview {
    VStack(alignment: .leading, spacing: 16) {
        GroupHeader(title: "Decide", count: 2, color: .decision)
        HStack {
            ProjectChip(name: "storefront", space: "Amplified")
            ProjectChip(name: "pico")
            RefChip(text: "#518", symbol: "arrow.triangle.pull")
        }
        Button("Send") {}.buttonStyle(PrimaryButtonStyle())
        Button("Retry") {}.buttonStyle(OutlineButtonStyle())
    }
    .padding()
    .background(.canvas)
}
