// pico's notification extension: sees each notification that may ring before it shows, even with
// pico closed, and rings the alarm for the urgent ones (Ring). The notification shows either way.

import UserNotifications

final class NotificationService: UNNotificationServiceExtension {
    private var delivery: Delivery?

    override func didReceive(
        _ request: UNNotificationRequest,
        withContentHandler contentHandler: @escaping (UNNotificationContent) -> Void
    ) {
        let delivery = Delivery(content: request.content, handler: contentHandler)
        self.delivery = delivery
        guard Ring.wanted(request.content.userInfo) else {
            delivery.finish()
            return
        }
        let title = request.content.title
        let about = request.content.userInfo["about"] as? String
        Task {
            await Ring.start(title: title, about: about)
            delivery.finish()
        }
    }

    /// Out of time (about 30 seconds): show it as it is.
    override func serviceExtensionTimeWillExpire() {
        delivery?.finish()
    }
}

/// Hands the notification back to the system exactly once, from whichever finishes first.
private final class Delivery: @unchecked Sendable {
    private let lock = NSLock()
    private var handler: ((UNNotificationContent) -> Void)?
    private let content: UNNotificationContent

    init(content: UNNotificationContent, handler: @escaping (UNNotificationContent) -> Void) {
        self.content = content
        self.handler = handler
    }

    func finish() {
        let handler = lock.withLock {
            defer { self.handler = nil }
            return self.handler
        }
        handler?(content)
    }
}
