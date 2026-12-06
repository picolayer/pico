// Linking this iPhone to a Mac: the code the Mac shows, and the link kept in the Keychain.

import Foundation
import Security

/// What the Mac's code says: `pico://link?v=1&host=100.101.1.2&host=mac.example.ts.net&port=7517&code=…&mac=…`.
struct LinkCode: Equatable, Sendable {
    /// Where the Mac is on the tailnet, in the order to try.
    var hosts: [String]
    var port: Int
    /// One-time: traded for this phone's own token.
    var code: String
    /// The Mac's name.
    var mac: String

    init?(_ text: String) {
        guard let parts = URLComponents(string: text.trimmingCharacters(in: .whitespacesAndNewlines)),
              parts.scheme?.lowercased() == "pico", parts.host?.lowercased() == "link"
        else { return nil }
        let items = parts.queryItems ?? []
        let value = { (name: String) in items.first { $0.name == name }?.value }
        let hosts = items.filter { $0.name == "host" }.compactMap(\.value).filter { !$0.isEmpty }
        guard !hosts.isEmpty,
              let code = value("code"), !code.isEmpty,
              let port = value("port").flatMap(Int.init), (1...65535).contains(port)
        else { return nil }
        self.hosts = hosts
        self.port = port
        self.code = code
        self.mac = value("mac").flatMap { $0.isEmpty ? nil : $0 } ?? "your Mac"
    }
}

/// This phone's link to a Mac: where it is and the token it gave this phone.
struct MacLink: Codable, Equatable, Sendable {
    var hosts: [String]
    var port: Int
    var mac: String
    var deviceId: String
    var token: String
    /// The host that answered last: tried first next time.
    var lastHost: String?

    /// Base URLs to try, the one that worked last first.
    var bases: [URL] {
        var order = hosts
        if let last = lastHost, let i = order.firstIndex(of: last) {
            order.remove(at: i)
            order.insert(last, at: 0)
        }
        return order.compactMap { MacLink.base(host: $0, port: port) }
    }

    /// Where it's reached, as people write it: `100.101.1.2:7517`, `[::1]:7600`.
    var address: String {
        let host = lastHost ?? hosts.first ?? "?"
        return host.contains(":") ? "[\(host)]:\(port)" : "\(host):\(port)"
    }

    static func base(host: String, port: Int) -> URL? {
        // IPv6 literals go in brackets.
        let h = host.contains(":") && !host.hasPrefix("[") ? "[\(host)]" : host
        return URL(string: "http://\(h):\(port)")
    }
}

/// The link, kept in the Keychain: only on this device, readable once it's been unlocked after
/// a restart (so the app can reconnect in the background later). It's kept in the App Group's
/// keychain group, so the share extension can send to the Mac too.
enum LinkStore {
    private static let service = "com.picolayer.link"
    private static let account = "mac"

    private static func match(group: String?) -> [String: Any] {
        var query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        if let group { query[kSecAttrAccessGroup as String] = group }
        return query
    }

    /// The link and the keychain group it's in. With no group: in any this app can read.
    private static func read(group: String?) -> (link: MacLink, group: String?)? {
        var query = match(group: group)
        query[kSecReturnData as String] = true
        query[kSecReturnAttributes as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var item: CFTypeRef?
        guard SecItemCopyMatching(query as CFDictionary, &item) == errSecSuccess,
              let found = item as? [String: Any],
              let data = found[kSecValueData as String] as? Data,
              let link = try? JSONDecoder().decode(MacLink.self, from: data)
        else { return nil }
        return (link, found[kSecAttrAccessGroup as String] as? String)
    }

    static func load() -> MacLink? {
        if let shared = read(group: AppGroup.id) { return shared.link }
        guard let own = read(group: nil) else { return nil }
        // Kept before the share extension came, in the app's own group: moved to the shared one.
        if own.group != AppGroup.id, write(own.link, group: AppGroup.id), let old = own.group {
            SecItemDelete(match(group: old) as CFDictionary)
        }
        return own.link
    }

    @discardableResult
    static func save(_ link: MacLink) -> Bool {
        // A build without the App Group (unsigned) keeps it in the app's own group.
        write(link, group: AppGroup.id) || write(link, group: nil)
    }

    private static func write(_ link: MacLink, group: String?) -> Bool {
        guard let data = try? JSONEncoder().encode(link) else { return false }
        let update: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
        ]
        let status = SecItemUpdate(match(group: group) as CFDictionary, update as CFDictionary)
        if status == errSecItemNotFound {
            return SecItemAdd(match(group: group).merging(update) { $1 } as CFDictionary, nil) == errSecSuccess
        }
        return status == errSecSuccess
    }

    /// Forget the link, wherever it's kept.
    static func clear() {
        SecItemDelete(match(group: AppGroup.id) as CFDictionary)
        SecItemDelete(match(group: nil) as CFDictionary)
    }
}

extension MacLink {
    /// The first of `bases` that answers, quickly.
    static func reachable(_ bases: [URL]) async -> URL? {
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 4
        let session = URLSession(configuration: config)
        for base in bases {
            var req = URLRequest(url: base.appending(path: "v1/health"))
            req.timeoutInterval = 4
            if let (_, resp) = try? await session.data(for: req), (resp as? HTTPURLResponse)?.statusCode == 200 {
                return base
            }
        }
        return nil
    }
}
