// The Mac this iPhone is linked to, its notifications, what rings, and unlinking.

import AlarmKit
import SwiftUI
import UserNotifications

struct SettingsView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL
    @State private var unlinking = false
    /// What trying the ring did.
    @State private var tried: Bool?

    var body: some View {
        @Bindable var model = model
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
                        Text("What needs you, when you're away from \(link.mac); urgent things always. Answer, put off or tell pico from the lock screen.")
                    }
                    Section {
                        Toggle("Ring for Urgent Problems", isOn: $model.ring.on)
                        if model.ring.on {
                            Picker("Rings For", selection: $model.ring.upTo) {
                                Text("Production Down (P0)").tag("P0")
                                Text("Also People Waiting (P1)").tag("P1")
                            }
                            LabeledContent("Alarms", value: alarmsText)
                            switch model.alarms {
                            case .notDetermined:
                                Button("Allow Alarms") {
                                    Task { await model.allowAlarms() }
                                }
                            case .denied:
                                Button("Turn On in Settings") {
                                    if let url = URL(string: UIApplication.openSettingsURLString) {
                                        openURL(url)
                                    }
                                }
                            default:
                                Button(tried == false ? "Couldn't Ring: Try Again" : "Ring Now to Try It") {
                                    Task { tried = await model.tryRinging() }
                                }
                            }
                            LabeledContent("Critical Alerts", value: criticalText)
                        }
                    } header: {
                        Text("Urgent alerts")
                    } footer: {
                        Text(ringFooter)
                    }
                    Section {
                        Button("Unlink This iPhone", role: .destructive) { unlinking = true }
                    } footer: {
                        Text("It stops reaching \(link.mac) at once. Link it again any time from pico's Settings → Phone on your Mac.")
                    }
                }
                Section {
                    LabeledContent("Version", value: Bundle.main.version)
                } footer: {
                    Text("pico reaches your Mac over Tailscale: both need it on, signed in to the same account.")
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

    private var alarmsText: String {
        switch model.alarms {
        case .authorized: String(localized: "Allowed")
        case .denied: String(localized: "Off")
        case .notDetermined: String(localized: "Not asked yet")
        @unknown default: "…"
        }
    }

    private var criticalText: String {
        switch model.critical {
        case .enabled: String(localized: "On")
        case .disabled: String(localized: "Off")
        // Not in this build: Apple grants the entitlement on request.
        default: String(localized: "Needs Apple's approval")
        }
    }

    private var ringFooter: String {
        guard model.ring.on else {
            return String(localized: "Urgent problems still get through Focus as notifications, without ringing.")
        }
        let how = model.alarms == .authorized
            ? String(localized: "rings like an alarm, through silent mode and Focus, until you stop it")
            : String(localized: "gets through Focus as a notification; allow alarms to have it ring through silent mode")
        let what = model.ring.upTo == "P1"
            ? String(localized: "Production or customers hurting, or someone waiting on you,")
            : String(localized: "Production or customers hurting")
        return String(localized: "\(what) \(how). It comes back at each reminder (every 15 minutes for P0) until you tap I'm on it, on the alarm or the notification.")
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
