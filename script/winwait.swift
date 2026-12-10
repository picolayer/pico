// winwait <owner> <min-width> <timeout-ms>: wait until a window of <owner> at least <min-width>
// points wide is on screen; print the time (ms since the epoch) it was first seen.
import CoreGraphics
import Foundation

let args = CommandLine.arguments
let owner = args[1], minWidth = Double(args[2]) ?? 0, timeout = Double(args[3]) ?? 10000
let start = Date()
while Date().timeIntervalSince(start) * 1000 < timeout {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for w in list where (w[kCGWindowOwnerName as String] as? String) == owner {
        let b = w[kCGWindowBounds as String] as? [String: Any] ?? [:]
        if (b["Width"] as? Double ?? 0) >= minWidth {
            print(Int(Date().timeIntervalSince1970 * 1000))
            exit(0)
        }
    }
    usleep(2000)
}
print("timeout")
exit(1)
