// The Mac this iPhone is linked to, its notifications, and unlinking.

import SwiftUI
import UserNotifications

struct SettingsView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL
    @State private var unlinking = false

    var body: some View {
        NavigationStack {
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
                        if case .offline = model.connection {
                            Button("Try Again") { model.reconnect() }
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
                        Text("What needs you, when you're away from \(link.mac); urgent things always. Answer, put off or tell monism from the lock screen.")
                    }
                    Section {
                        Button("Unlink This iPhone", role: .destructive) { unlinking = true }
                    } footer: {
                        Text("It stops reaching \(link.mac) at once. Link it again any time from monism's Settings → Phone on your Mac.")
                    }
                }
                Section {
                    LabeledContent("Version", value: Bundle.main.version)
                } footer: {
                    Text("monism reaches your Mac over Tailscale: both need it on, signed in to the same account.")
                }
            }
            .navigationTitle("Settings")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done", systemImage: "checkmark") { dismiss() }
                }
            }
            // Back from the Settings app: it may have changed.
            .task { await model.setUpNotifications(asking: false) }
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
