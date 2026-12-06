// Sends what you shared to pico on the Mac: its images first (`POST /v1/attachments`), then the
// message naming them (`POST /v1/messages`) with the share's id as its `Idempotency-Key`. Sent
// from the share sheet and again from the app (the first answer lost), the Mac takes it once.

import Foundation

enum ShareFailure: Error, Equatable, Sendable {
    /// The Mac can't be reached, or didn't answer in time: it stays queued, for later.
    case unreachable(String)
    /// The Mac said no, and why. 401: this iPhone was unlinked there.
    case refused(status: Int, message: String)

    var message: String {
        switch self {
        case .unreachable(let why): why
        case .refused(_, let message): message
        }
    }

    /// Worth sending again on its own later: the Mac didn't say no to it.
    var waits: Bool {
        switch self {
        case .unreachable: true
        // Unlinked: it goes once this iPhone is linked again. 5xx: the Mac's trouble, not the share's.
        case .refused(let status, _): status == 401 || status >= 500
        }
    }
}

enum ShareSender {
    /// Send `share` (its images from `queue`) to the Mac `link` points to; the signal it became.
    @concurrent
    static func send(_ share: Share, from queue: ShareQueue?, to link: MacLink, client: String) async throws(ShareFailure) -> Int {
        guard let base = await MacLink.reachable(link.bases) else {
            throw .unreachable(String(localized: "Can't reach \(link.mac). Tailscale has to be on, on both."))
        }
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 30
        config.httpAdditionalHeaders = ["X-Pico-Client": client, "Authorization": "Bearer \(link.token)"]
        let session = URLSession(configuration: config)

        var attachments: [String] = []
        for name in share.images {
            guard let queue, let data = try? Data(contentsOf: queue.image(name)) else {
                throw .refused(status: 0, message: String(localized: "An image it was sharing is gone from this iPhone."))
            }
            var parts = URLComponents(url: base.appending(path: "v1/attachments"), resolvingAgainstBaseURL: false)!
            parts.queryItems = [URLQueryItem(name: "name", value: name)]
            var req = URLRequest(url: parts.url!)
            req.httpMethod = "POST"
            req.setValue(mime(of: name), forHTTPHeaderField: "Content-Type")
            req.httpBody = data
            req.timeoutInterval = 60
            let kept: Kept = try await call(session, req, mac: link.mac)
            attachments.append(kept.id)
        }

        var req = URLRequest(url: base.appending(path: "v1/messages"))
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.setValue(share.id.uuidString, forHTTPHeaderField: "Idempotency-Key")
        req.httpBody = try? JSONEncoder().encode(Say(text: share.message, attachments: attachments))
        let ack: Ack = try await call(session, req, mac: link.mac)
        return ack.signalId
    }

    private struct Say: Encodable {
        var text: String
        var attachments: [String]
    }

    private struct Kept: Decodable {
        var id: String
    }

    private struct Ack: Decodable {
        var signalId: Int

        enum CodingKeys: String, CodingKey { case signalId = "signal_id" }
    }

    private struct ErrorBody: Decodable {
        var error: String
    }

    private static func call<T: Decodable>(_ session: URLSession, _ req: URLRequest, mac: String) async throws(ShareFailure) -> T {
        let data: Data
        let resp: URLResponse
        do {
            (data, resp) = try await session.data(for: req)
        } catch {
            throw .unreachable(String(localized: "Lost \(mac) while sending: \(error.localizedDescription)"))
        }
        guard let http = resp as? HTTPURLResponse else { throw .unreachable(String(localized: "\(mac) didn't answer.")) }
        guard (200..<300).contains(http.statusCode) else {
            let said = (try? JSONDecoder().decode(ErrorBody.self, from: data))?.error
                ?? HTTPURLResponse.localizedString(forStatusCode: http.statusCode)
            throw .refused(status: http.statusCode, message: said.prefix(1).uppercased() + said.dropFirst())
        }
        guard let value = try? JSONDecoder().decode(T.self, from: data) else {
            throw .refused(status: http.statusCode, message: String(localized: "\(mac) answered something this iPhone doesn't understand. Update pico on both."))
        }
        return value
    }

    static func mime(of name: String) -> String {
        switch (name as NSString).pathExtension.lowercased() {
        case "png": "image/png"
        case "jpg", "jpeg": "image/jpeg"
        case "gif": "image/gif"
        case "webp": "image/webp"
        default: "application/octet-stream"
        }
    }
}
