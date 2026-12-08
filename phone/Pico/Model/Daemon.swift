// Talking to Pico on the Mac: its HTTP API and its live stream (server-sent events), over
// Tailscale, with this phone's own token.

import Foundation

struct DaemonError: LocalizedError, Sendable {
    var message: String
    /// The HTTP status, when the Mac answered.
    var status: Int?

    var errorDescription: String? { message }

    /// The Mac doesn't know this phone any more (it was unlinked there).
    var isUnlinked: Bool { status == 401 }
}

/// What the live stream brings.
enum StreamEvent: Sendable {
    case brief(Brief)
    case message(LeadMessage)
    case activity(LeadActivity?)
}

/// Splits a server-sent event stream into events, a byte at a time (blank lines end an event,
/// which `AsyncBytes.lines` would drop).
struct SSEParser {
    private var line: [UInt8] = []
    private var event = ""
    private var data: [String] = []

    mutating func feed(_ byte: UInt8) -> (event: String, data: String)? {
        guard byte == UInt8(ascii: "\n") else {
            line.append(byte)
            return nil
        }
        var text = String(decoding: line, as: UTF8.self)
        line.removeAll(keepingCapacity: true)
        if text.hasSuffix("\r") { text.removeLast() }
        if text.isEmpty {
            defer {
                event = ""
                data = []
            }
            return data.isEmpty ? nil : (event.isEmpty ? "message" : event, data.joined(separator: "\n"))
        }
        if text.hasPrefix(":") { return nil } // a keep-alive comment
        let field: Substring
        var value: Substring
        if let colon = text.firstIndex(of: ":") {
            field = text[..<colon]
            value = text[text.index(after: colon)...]
            if value.hasPrefix(" ") { value = value.dropFirst() }
        } else {
            field = text[...]
            value = ""
        }
        switch field {
        case "event": event = String(value)
        case "data": data.append(String(value))
        default: break
        }
        return nil
    }
}

final class Daemon: Sendable {
    let base: URL
    private let token: String
    private let session: URLSession

    init(base: URL, token: String) {
        self.base = base
        self.token = token
        let config = URLSessionConfiguration.default
        config.timeoutIntervalForRequest = 20
        config.waitsForConnectivity = false
        config.httpAdditionalHeaders = ["X-Pico-Client": "phone"]
        session = URLSession(configuration: config)
    }

    // MARK: Finding the Mac, and linking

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

    /// Trade the code the Mac showed for this phone's own token.
    static func link(_ code: LinkCode, name: String, model: String) async throws -> MacLink {
        let bases = code.hosts.compactMap { MacLink.base(host: $0, port: code.port) }
        guard let base = await reachable(bases) else {
            throw DaemonError(message: "Can't reach \(code.mac). Check that Tailscale is on, on both, and signed in to the same account.")
        }
        struct Body: Encodable {
            var code: String
            var name: String
            var model: String
        }
        var req = URLRequest(url: base.appending(path: "v1/link"))
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        // Pico Dev links as a phone of its own: its name says which.
        #if DEBUG
        let name = "\(name) (Pico Dev)"
        #endif
        req.httpBody = try Wire.encoder.encode(Body(code: code.code, name: name, model: model))
        let (data, resp) = try await URLSession.shared.data(for: req)
        try Daemon.check(data, resp)
        let linked = try Wire.decoder.decode(LinkResponse.self, from: data)
        let host = code.hosts.first { MacLink.base(host: $0, port: code.port) == base }
        return MacLink(hosts: code.hosts, port: code.port, mac: linked.mac, deviceId: linked.deviceId, token: linked.token, lastHost: host)
    }

    // MARK: Requests

    private func request(_ method: String, _ path: String, body: Data? = nil) -> URLRequest {
        var req = URLRequest(url: URL(string: path, relativeTo: base)!)
        req.httpMethod = method
        req.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        if let body {
            req.httpBody = body
            req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }
        return req
    }

    private static func check(_ data: Data, _ resp: URLResponse) throws {
        guard let http = resp as? HTTPURLResponse else { throw DaemonError(message: "The Mac didn't answer.") }
        guard (200..<300).contains(http.statusCode) else {
            let message = (try? Wire.decoder.decode(ErrorBody.self, from: data))?.error
                ?? String(data: data, encoding: .utf8).flatMap { $0.isEmpty ? nil : $0 }
                ?? HTTPURLResponse.localizedString(forStatusCode: http.statusCode)
            throw DaemonError(message: message.prefix(1).uppercased() + message.dropFirst(), status: http.statusCode)
        }
    }

    private func send(_ req: URLRequest) async throws -> Data {
        let (data, resp): (Data, URLResponse)
        do {
            (data, resp) = try await session.data(for: req)
        } catch let error as URLError where error.code != .cancelled {
            throw DaemonError(message: "Can't reach your Mac: \(error.localizedDescription)")
        }
        try Daemon.check(data, resp)
        return data
    }

    func get<T: Decodable>(_ path: String, as type: T.Type = T.self) async throws -> T {
        try Wire.decoder.decode(T.self, from: await send(request("GET", path)))
    }

    func post<T: Decodable>(_ path: String, _ body: (some Encodable)? = nil as Empty?, as type: T.Type) async throws -> T {
        let data = try body.map { try Wire.encoder.encode($0) }
        return try Wire.decoder.decode(T.self, from: await send(request("POST", path, body: data)))
    }

    /// For calls whose answer the phone doesn't need.
    func post(_ path: String, _ body: (some Encodable)? = nil as Empty?) async throws {
        let data = try body.map { try Wire.encoder.encode($0) }
        _ = try await send(request("POST", path, body: data))
    }

    func put<T: Decodable>(_ path: String, _ body: some Encodable, as type: T.Type) async throws -> T {
        let data = try Wire.encoder.encode(body)
        return try Wire.decoder.decode(T.self, from: await send(request("PUT", path, body: data)))
    }

    /// A file, as the body (`POST /v1/attachments?name=`): it's kept on the Mac.
    func upload(_ data: Data, name: String, type: String) async throws -> Attachment {
        var components = URLComponents()
        components.path = "v1/attachments"
        components.queryItems = [URLQueryItem(name: "name", value: name)]
        var req = request("POST", components.string ?? "v1/attachments")
        req.httpBody = data
        req.setValue(type, forHTTPHeaderField: "Content-Type")
        req.timeoutInterval = 120
        return try Wire.decoder.decode(Attachment.self, from: await send(req))
    }

    // MARK: The live stream

    /// `GET /v1/events`: the brief now and whenever it changes, new messages (after `after`), and
    /// what the lead is doing. Ends when the connection drops; throws when it can't start.
    func events(after: Int?) -> AsyncThrowingStream<StreamEvent, any Error> {
        var path = "v1/events"
        if let after { path += "?after=\(after)" }
        var req = request("GET", path)
        req.setValue("text/event-stream", forHTTPHeaderField: "Accept")
        // The Mac sends a keep-alive every 15 seconds: a minute of nothing means it's gone.
        req.timeoutInterval = 60
        let session = session
        let stream = req
        return AsyncThrowingStream { continuation in
            let task = Task {
                do {
                    let (bytes, resp) = try await session.bytes(for: stream)
                    if let http = resp as? HTTPURLResponse, http.statusCode != 200 {
                        var data = Data()
                        for try await b in bytes.prefix(4096) { data.append(b) }
                        try Daemon.check(data, resp)
                    }
                    var parser = SSEParser()
                    for try await byte in bytes {
                        guard let (name, data) = parser.feed(byte) else { continue }
                        let json = Data(data.utf8)
                        switch name {
                        case "brief": continuation.yield(.brief(try Wire.decoder.decode(Brief.self, from: json)))
                        case "message": continuation.yield(.message(try Wire.decoder.decode(LeadMessage.self, from: json)))
                        case "activity": continuation.yield(.activity(try Wire.decoder.decode(LeadActivity?.self, from: json)))
                        default: break
                        }
                    }
                    continuation.finish()
                } catch let error as URLError where error.code != .cancelled {
                    continuation.finish(throwing: DaemonError(message: "Lost the connection to your Mac: \(error.localizedDescription)"))
                } catch {
                    continuation.finish(throwing: error)
                }
            }
            continuation.onTermination = { _ in task.cancel() }
        }
    }
}

/// No body.
struct Empty: Codable, Sendable {}
