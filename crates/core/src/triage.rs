//! Priority by fixed rules, never by a model. What a signal is about decides it.

use monism_protocol::{Priority, ReportStatus, SignalKind, SlackWhy, Time};

pub fn priority_of(kind: &SignalKind) -> Priority {
    match kind {
        SignalKind::Stop => Priority::P0,
        SignalKind::UserMessage { .. }
        | SignalKind::DecisionAnswered { .. }
        | SignalKind::CardAction { .. }
        | SignalKind::PermissionRequest { .. }
        | SignalKind::WorkerExited { .. }
        | SignalKind::WorkerSilent { .. }
        | SignalKind::Renewed { .. }
        | SignalKind::Scheduled { .. } => Priority::P1,
        SignalKind::WorkerNoReport { .. } | SignalKind::Noticed { .. } => Priority::P2,
        // A person waiting on you; the lead can raise it (a production fire) on the card.
        SignalKind::SlackMessage { message } => match message.why {
            SlackWhy::Dm | SlackWhy::Mention => Priority::P1,
            SlackWhy::Thread | SlackWhy::Channel | SlackWhy::Mine => Priority::P2,
        },
        SignalKind::WorkerReport { report } => match report.status {
            ReportStatus::NeedsDecision | ReportStatus::Blocked => Priority::P1,
            ReportStatus::Done | ReportStatus::InProgress => Priority::P2,
        },
    }
}

/// A waiting signal moves up one level per `aging_minutes`, so nothing starves.
pub fn effective_priority(base: Priority, received_at: Time, now: Time, aging_minutes: u32) -> Priority {
    if aging_minutes == 0 {
        return base;
    }
    let waited = (now - received_at).num_minutes().max(0);
    (0..waited / i64::from(aging_minutes)).take(3).fold(base, |p, _| p.raised())
}

/// A user message that means "stop everything".
pub fn is_stop_command(text: &str) -> bool {
    matches!(text.trim().trim_end_matches(['!', '.']).to_lowercase().as_str(), "stop" | "stop all" | "stop everything")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeDelta, TimeZone, Utc};

    #[test]
    fn aging_raises_one_level_per_window() {
        let t = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(effective_priority(Priority::P3, t, t + TimeDelta::minutes(29), 30), Priority::P3);
        assert_eq!(effective_priority(Priority::P3, t, t + TimeDelta::minutes(30), 30), Priority::P2);
        assert_eq!(effective_priority(Priority::P3, t, t + TimeDelta::minutes(95), 30), Priority::P0);
        assert_eq!(effective_priority(Priority::P3, t, t + TimeDelta::days(365), 30), Priority::P0);
        assert_eq!(effective_priority(Priority::P3, t, t + TimeDelta::days(1), 0), Priority::P3, "0 turns aging off");
    }

    #[test]
    fn stop_is_recognised_only_on_its_own() {
        assert!(is_stop_command("stop"));
        assert!(is_stop_command("  STOP! "));
        assert!(is_stop_command("stop everything"));
        assert!(!is_stop_command("stop the flaky test from failing"));
    }
}
