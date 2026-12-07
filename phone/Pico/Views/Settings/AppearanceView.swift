// Settings → Appearance: the theme, the accent, and the app icon's look, as on the Mac (whose
// Dock icon takes the same looks). Kept on this iPhone.

import SwiftUI

struct AppearanceView: View {
    @Bindable private var look = Appearance.shared

    var body: some View {
        Form {
            Section("Theme") {
                Picker("Theme", selection: $look.theme) {
                    ForEach(Theme.allCases) { Text($0.title).tag($0) }
                }
                .pickerStyle(.segmented)
                .listRowBackground(Color.clear)
                .listRowInsets(EdgeInsets())
                .accessibilityIdentifier("theme")
            }
            Section {
                HStack(spacing: 0) {
                    ForEach(Accent.allCases) { accent in
                        Button {
                            look.accent = accent
                            Task { await look.applyIcon() }
                        } label: {
                            Circle()
                                .fill(accent.color)
                                .frame(width: 28, height: 28)
                                .overlay {
                                    if look.accent == accent {
                                        Circle().strokeBorder(.ink, lineWidth: 2).padding(-5)
                                    }
                                }
                                .frame(maxWidth: .infinity, minHeight: 44)
                                .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(accent.title)
                        .accessibilityAddTraits(look.accent == accent ? .isSelected : [])
                    }
                }
            } header: {
                Text("Accent")
            } footer: {
                Text("What's running, what's suggested, the caret, and the ring of the app icon.")
            }
            Section {
                HStack(spacing: 14) {
                    ForEach(IconStyle.allCases) { style in
                        Button {
                            look.iconStyle = style
                            Task { await look.applyIcon() }
                        } label: {
                            VStack(spacing: 8) {
                                IconArt(style: style, accent: look.accent)
                                    .frame(width: 64, height: 64)
                                    .overlay {
                                        if look.iconStyle == style {
                                            RoundedRectangle(cornerRadius: 18).strokeBorder(.ink, lineWidth: 2).padding(-4)
                                        }
                                    }
                                Text(style.title)
                                    .font(.footnote.weight(look.iconStyle == style ? .semibold : .regular))
                                    .foregroundStyle(.ink)
                            }
                            .frame(maxWidth: .infinity)
                            .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityAddTraits(look.iconStyle == style ? .isSelected : [])
                        .accessibilityIdentifier("icon-\(style.rawValue)")
                    }
                }
                .padding(.vertical, 8)
            } header: {
                Text("App Icon")
            } footer: {
                Text("The home screen's; its ring takes the accent.")
            }
        }
        .navigationTitle("Appearance")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// A picture of the app icon in a look: its face and the ring in the accent.
struct IconArt: View {
    let style: IconStyle
    let accent: Accent

    var body: some View {
        GeometryReader { geo in
            let side = min(geo.size.width, geo.size.height)
            ZStack {
                RoundedRectangle(cornerRadius: side * 0.225)
                    .fill(face)
                    .overlay(RoundedRectangle(cornerRadius: side * 0.225).strokeBorder(edge, lineWidth: 1))
                Circle()
                    .strokeBorder(ring, lineWidth: side * 0.11)
                    .frame(width: side * 0.62, height: side * 0.62)
                    .shadow(color: ring.opacity(style == .light ? 0.3 : 0.55), radius: side * 0.05)
            }
            .frame(width: side, height: side)
        }
        .aspectRatio(1, contentMode: .fit)
        .accessibilityHidden(true)
    }

    private var face: LinearGradient {
        let stops: [Color] = switch style {
        case .graphite: [Color(uiColor: UIColor(hex: 0x5A5D66)), Color(uiColor: UIColor(hex: 0x24262B)), Color(uiColor: UIColor(hex: 0x050506))]
        case .black: [Color(uiColor: UIColor(hex: 0x15161B)), Color(uiColor: UIColor(hex: 0x060607)), .black]
        case .light: [.white, Color(uiColor: UIColor(hex: 0xF1F2F5)), Color(uiColor: UIColor(hex: 0xE3E5EA))]
        }
        return LinearGradient(colors: stops, startPoint: .top, endPoint: .bottom)
    }

    private var edge: Color {
        style == .light ? .black.opacity(0.1) : .white.opacity(0.15)
    }

    /// The dark theme's shade on a dark face, the light one's on white.
    private var ring: Color {
        let (dark, light) = accent.shades
        return Color(uiColor: UIColor(hex: style == .light ? light : dark))
    }
}

#Preview {
    NavigationStack { AppearanceView() }
}
