// Settings, as on the Mac (its tabs here as pages): the Mac this iPhone is linked to and its
// Pico, how Pico looks here, how much usage is left, Slack, your contexts, what Pico learned,
// the projects' worktrees, what work may do without asking, notifications, developer mode, and unlinking.

import SwiftUI
import UserNotifications

/// Where Settings opens.
enum SettingsPage: String, Identifiable {
    case main, usage

    var id: Self { self }
}

/// A page of Settings.
enum SettingsRoute: Hashable {
    case appearance, usage, slack, contexts, agents, projects, learned, buttons, camera
}

struct SettingsView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL
    @State private var path: [SettingsRoute]
    @State private var unlinking = false

    /// Opened on `start` (Usage, from the gauge): back from it is Settings itself.
    init(start: SettingsPage = .main) {
        _path = State(initialValue: start == .usage ? [.usage] : [])
    }

    var body: some View {
        NavigationStack(path: $path) {
            Form {
                if let link = model.link {
                    Section("Mac") {
                        LabeledContent("Name", value: link.mac)
                        LabeledContent("Address", value: link.address)
                        LabeledContent("Status") {
                            HStack(spacing: 6) {
                                Circle()
                                    .fill(statusColor)
                                    .frame(width: 8, height: 8)
                                Text(statusText)
                            }
                        }
                        if let version = model.macVersion {
                            LabeledContent("Pico", value: version)
                        }
                        if case .offline = model.connection {
                            Button("Try Again") { model.reconnect() }
                        }
                    }
                    Section {
                        NavigationLink(value: SettingsRoute.appearance) {
                            Label("Appearance", systemImage: "paintpalette")
                        }
                        NavigationLink(value: SettingsRoute.usage) {
                            LabeledContent {
                                if let words = UsageRing.short(model.usage, shows: Appearance.shared.usageShows) { Text(words) }
                            } label: {
                                Label("Usage", systemImage: "gauge.with.dots.needle.33percent")
                            }
                        }
                        NavigationLink(value: SettingsRoute.slack) {
                            Label("Connectors", systemImage: "powerplug")
                        }
                        NavigationLink(value: SettingsRoute.contexts) {
                            Label("Contexts", systemImage: "square.stack.3d.up")
                        }
                        NavigationLink(value: SettingsRoute.agents) {
                            Label("Agents", systemImage: "cpu")
                        }
                        .accessibilityIdentifier("settings-agents")
                        NavigationLink(value: SettingsRoute.projects) {
                            Label("Projects", systemImage: "folder")
                        }
                        .accessibilityIdentifier("settings-projects")
                        NavigationLink(value: SettingsRoute.learned) {
                            Label("Learned", systemImage: "brain")
                        }
                        NavigationLink(value: SettingsRoute.camera) {
                            Label("Pico Camera", systemImage: "camera.viewfinder")
                        }
                        .accessibilityIdentifier("settings-camera")
                        NavigationLink(value: SettingsRoute.buttons) {
                            Label("Buttons and Shortcuts", systemImage: "button.programmable")
                        }
                        .accessibilityIdentifier("settings-buttons")
                    }
                    if let access = model.settings?.access {
                        Section {
                            Picker(selection: Binding(get: { access }, set: { new in Task { await model.setAccess(new) } })) {
                                ForEach(Access.allCases) { a in
                                    Text(a.title).tag(a)
                                }
                            } label: {
                                Label("Work may", systemImage: access.symbol)
                            }
                            .accessibilityIdentifier("settings-access")
                        } footer: {
                            Text(access.detail)
                        }
                    }
                    Section {
                        LabeledContent("Notifications", value: notificationsText)
                        switch model.notifications {
                        case .notDetermined:
                            Button("Turn On Notifications") {
                                Task { await model.setUpNotifications() }
                            }
                        case .denied:
                            Button("Turn On in Settings") {
                                if let url = URL(string: UIApplication.openNotificationSettingsURLString) {
                                    openURL(url)
                                }
                            }
                        default:
                            EmptyView()
                        }
                    } footer: {
                        Text("What needs you, when you're away from \(link.mac); urgent things always. Answer, put off or tell Pico from the lock screen.")
                    }
                    if let settings = model.settings {
                        Section {
                            Toggle("Developer Mode", isOn: Binding(get: { settings.developer }, set: { on in Task { await model.setDeveloper(on) } }))
                                .accessibilityIdentifier("developer-mode")
                            if settings.developer {
                                NavigationLink("Feedback on Cards") { FeedbackList() }
                            }
                        } footer: {
                            Text("Ids on everything (c95, d12, t58), here and on your Mac, and the heavy logs. For working on Pico itself.")
                        }
                    }
                    Section {
                        Button("Unlink This iPhone", role: .destructive) { unlinking = true }
                    } footer: {
                        Text("It stops reaching \(link.mac) at once. Link it again any time from Pico's Settings → Phone on your Mac.")
                    }
                }
                Section {
                    LabeledContent("Version", value: Bundle.main.version)
                } footer: {
                    Text("Pico reaches your Mac over Tailscale: both need it on, signed in to the same account. Updates come from TestFlight or the App Store.")
                }
            }
            .navigationTitle("Settings")
            .navigationBarTitleDisplayMode(.inline)
            .navigationDestination(for: SettingsRoute.self) { route in
                switch route {
                case .appearance: AppearanceView()
                case .usage: UsageView()
                case .slack: SlackView()
                case .contexts: ContextsView()
                case .agents: AgentsView()
                case .projects: ProjectsView()
                case .learned: LearnedView()
                case .buttons: ButtonsView()
                case .camera: CameraModesView()
                }
            }
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done", systemImage: "checkmark") { dismiss() }
                }
            }
            // Back from the Settings app: it may have changed.
            .task { await model.setUpNotifications(asking: false) }
            .task { await model.loadExtras() }
            .confirmationDialog("Unlink this iPhone?", isPresented: $unlinking, titleVisibility: .visible) {
                Button("Unlink", role: .destructive) {
                    Task {
                        await model.unlink()
                        dismiss()
                    }
                }
            }
        }
    }

    private var notificationsText: String {
        switch model.notifications {
        case .authorized, .provisional, .ephemeral: String(localized: "On")
        case .denied: String(localized: "Off")
        case .notDetermined: String(localized: "Not asked yet")
        default: "…"
        }
    }

    private var statusText: String {
        switch model.connection {
        case .live: String(localized: "Connected")
        case .connecting: String(localized: "Connecting…")
        case .offline: String(localized: "Can't reach it")
        case .idle: String(localized: "Not connected")
        }
    }

    private var statusColor: Color {
        switch model.connection {
        case .live: .green
        case .connecting: .yellow
        case .offline: .orange
        case .idle: .secondary
        }
    }
}

extension Bundle {
    var version: String {
        let short = object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "?"
        let build = object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "?"
        return "\(short) (\(build))"
    }
}

#Preview {
    SettingsView()
        .environment(AppModel.preview())
}

/// What you said about cards with Feedback…, as the Mac's Settings → Developer lists it: swipe to
/// mark it dealt with, or open again.
private struct FeedbackList: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        List {
            ForEach(model.feedback) { f in
                VStack(alignment: .leading, spacing: 4) {
                    Text(verbatim: f.said)
                    Text(verbatim: "\(f.about) · \(f.title)").font(.footnote).foregroundStyle(.secondary)
                    if let how = f.addressed { Text("Dealt with: \(how)").font(.footnote).foregroundStyle(.secondary) }
                }
                .opacity(f.addressedAt == nil ? 1 : 0.5)
                .swipeActions {
                    if f.addressedAt == nil {
                        Button("Dealt With", systemImage: "checkmark") { Task { await model.addressFeedback(f.id, how: "") } }.tint(.green)
                    } else {
                        Button("Open Again", systemImage: "arrow.uturn.backward") { Task { await model.addressFeedback(f.id, how: nil) } }
                    }
                }
            }
        }
        .overlay {
            if model.feedback.isEmpty {
                ContentUnavailableView("Nothing Yet", systemImage: "text.bubble", description: Text("Choose Feedback… on a card to say what's off about it; it stays up."))
            }
        }
        .navigationTitle("Feedback on Cards")
        .task { await model.loadFeedback() }
    }
}
