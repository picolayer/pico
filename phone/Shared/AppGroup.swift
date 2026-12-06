// What the app and its share extension share: one App Group. It's a folder both can write (what
// you shared, waiting for the Mac) and a keychain group both can read (the link to the Mac).

import Foundation

enum AppGroup {
    /// The group, as in both targets' entitlements. Xcode registers it for the team the first time
    /// it signs for an iPhone (Signing & Capabilities → App Groups).
    static let id = "group.com.picolayer.pico"

    /// The folder both can write. Nil in a build that isn't signed with the group.
    static var folder: URL? {
        FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: id)
    }
}
