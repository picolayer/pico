// Settings → Contexts → Time Zone, as on the Mac: the zone Pico and its workers tell and read times
// in. The Mac's (it follows the Mac as you travel), or one of every zone there is, found by name.

import SwiftUI

struct TimeZoneView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var search = ""

    /// "America/Los_Angeles" as it's read: "America/Los Angeles".
    static func title(_ zone: String) -> String {
        zone.replacingOccurrences(of: "_", with: " ")
    }

    private var zones: [String] {
        let all = TimeZone.knownTimeZoneIdentifiers
        return search.isEmpty ? all : all.filter { Self.title($0).localizedStandardContains(search) }
    }

    private var macs: String {
        guard let mac = model.settings?.macTimeZone, !mac.isEmpty else { return String(localized: "This Mac's") }
        return String(localized: "This Mac's (\(Self.title(mac)))")
    }

    var body: some View {
        List {
            if search.isEmpty {
                Section {
                    row("", macs, id: "time-zone-mac")
                }
            }
            Section {
                ForEach(zones, id: \.self) { zone in
                    row(zone, Self.title(zone), id: "time-zone-\(zone)")
                }
            }
        }
        .searchable(text: $search, prompt: "City or region")
        .navigationTitle("Time Zone")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func row(_ zone: String, _ title: String, id: String) -> some View {
        Button {
            Task {
                await model.setTimeZone(zone)
                dismiss()
            }
        } label: {
            HStack {
                Text(title).foregroundStyle(.primary)
                Spacer()
                if model.settings?.timeZone == zone {
                    Image(systemName: "checkmark").foregroundStyle(.tint)
                }
            }
        }
        .accessibilityIdentifier(id)
    }
}

#Preview {
    NavigationStack { TimeZoneView() }
        .environment(AppModel.preview())
}
