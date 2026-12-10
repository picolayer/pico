// Settings → Appearance: the theme, the home screen's layout, the accent, the app icon (the Mac's
// styles, in the accent or a colour of their own), and Pico in the Dynamic Island. Kept on this
// iPhone.

import SwiftUI

struct AppearanceView: View {
    @Bindable private var look = Appearance.shared
    @Bindable private var inbox = InboxSettings.shared
    @Environment(AppModel.self) private var model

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
                Picker("Layout", selection: $look.layout) {
                    ForEach(HomeLayout.allCases) { Text($0.title).tag($0) }
                }
                .pickerStyle(.segmented)
                .listRowBackground(Color.clear)
                .listRowInsets(EdgeInsets())
                .accessibilityIdentifier("layout")
            } header: {
                Text("Layout")
            } footer: {
                Text("Tabs: Inbox, Tasks, History and Chat. Now and Threads: what needs you now, and each thread of work from what started it to how it ended.")
            }
            Section {
                HStack(spacing: 0) {
                    ForEach(Accent.allCases) { accent in
                        Button {
                            look.accent = accent
                            // Pico in the island (and the Mac's) in the new colour now.
                            model.showIsland()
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
                Text("What's running, what's suggested, the caret, and the app icon (unless it has a colour of its own).")
            }
            Section {
                Picker("Levels", selection: Binding(
                    get: { inbox.priorities.count },
                    set: { inbox.priorities = Priorities(count: $0, icons: Priorities.defaultIcons($0)) }
                )) {
                    ForEach([2, 3, 4], id: \.self) { Text("\($0)").tag($0) }
                }
                .pickerStyle(.segmented)
                .accessibilityIdentifier("priority-levels")
                ForEach(Array(inbox.priorities.names.enumerated()), id: \.offset) { i, name in
                    Menu {
                        ForEach(PriorityIcon.allCases) { icon in
                            Button {
                                inbox.priorities.icons[i] = icon
                            } label: {
                                if inbox.priorities.icon(i) == icon { Label(icon.title, systemImage: "checkmark") } else { Text(icon.title) }
                            }
                        }
                    } label: {
                        HStack {
                            Text(name).foregroundStyle(.ink)
                            Spacer()
                            PriorityMark(icon: inbox.priorities.icon(i))
                            Text(inbox.priorities.icon(i).title).foregroundStyle(.dim)
                            Image(systemName: "chevron.up.chevron.down").font(.caption).foregroundStyle(.dim)
                        }
                    }
                    .accessibilityLabel("\(name)'s icon: \(inbox.priorities.icon(i).title)")
                }
            } header: {
                Text("Priorities")
            } footer: {
                Text("Pico weighs everything on four levels; with fewer, the lower ones show together.")
            }
            Section {
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 72), spacing: 12)], spacing: 14) {
                    ForEach(IconStyle.allCases) { style in
                        Button {
                            look.icon = IconChoice(style: style, colour: look.icon.colour)
                            Task { await look.applyIcon() }
                        } label: {
                            VStack(spacing: 6) {
                                IconArt(name: style.name(style.colour(look.icon.colour, accent: look.accent)))
                                    .frame(width: 60, height: 60)
                                    .overlay {
                                        if look.icon.style == style {
                                            RoundedRectangle(cornerRadius: 17).strokeBorder(.ink, lineWidth: 2).padding(-4)
                                        }
                                    }
                                Text(style.title)
                                    .font(.caption.weight(look.icon.style == style ? .semibold : .regular))
                                    .foregroundStyle(.ink)
                                    .lineLimit(1)
                                    .minimumScaleFactor(0.8)
                            }
                            .frame(maxWidth: .infinity)
                            .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(style.title)
                        .accessibilityAddTraits(look.icon.style == style ? .isSelected : [])
                        .accessibilityIdentifier("icon-\(style.rawValue)")
                    }
                }
                .padding(.vertical, 8)
                if !look.icon.style.colours.isEmpty {
                    IconColours(look: look)
                }
            } header: {
                Text("App Icon")
            } footer: {
                Text("The home screen's: in the accent, or a colour of its own.")
            }
            Section {
                Toggle("Pico in the Dynamic Island", isOn: $look.island)
                    .accessibilityIdentifier("island")
                    .onChange(of: look.island) { model.showIsland() }
            } footer: {
                Text("Pico shows what's going on while work runs or something needs you: working, needs you, blocked, done.")
            }
        }
        .navigationTitle("Appearance")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// The app icon's colour: the accent (followed), or one of the style's own.
private struct IconColours: View {
    @Bindable var look: Appearance

    var body: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 6) {
                chip(nil, colours: [look.accent.color], label: "The accent")
                Divider().frame(height: 22)
                ForEach(look.icon.style.colours) { colour in
                    chip(colour, colours: colour.swatch, label: colour.rawValue.capitalized)
                }
            }
            .padding(.vertical, 4)
        }
        .scrollIndicators(.hidden)
        .accessibilityIdentifier("icon-colours")
    }

    private func chip(_ colour: IconColour?, colours: [Color], label: String) -> some View {
        let chosen = look.icon.colour == colour
        return Button {
            look.icon.colour = colour
            Task { await look.applyIcon() }
        } label: {
            Circle()
                .fill(LinearGradient(colors: colours, startPoint: .topLeading, endPoint: .bottomTrailing))
                .overlay(Circle().strokeBorder(.hairlineStrong, lineWidth: 1))
                .frame(width: 26, height: 26)
                .overlay {
                    if chosen { Circle().strokeBorder(.ink, lineWidth: 2).padding(-4) }
                }
                .frame(width: 40, height: 40)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .accessibilityAddTraits(chosen ? .isSelected : [])
    }
}

/// A picture of the app icon: its preview (`Assets.xcassets/Icons`, drawn with the icon sets).
struct IconArt: View {
    let name: String

    var body: some View {
        Image("Icons/\(name)")
            .resizable()
            .interpolation(.high)
            .aspectRatio(1, contentMode: .fit)
            .clipShape(.rect(cornerRadius: 13.5, style: .continuous))
            .accessibilityHidden(true)
    }
}

#Preview {
    NavigationStack { AppearanceView() }.environment(AppModel.preview())
}
