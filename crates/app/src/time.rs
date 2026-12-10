//! How long ago, in the fewest characters: "now", "4m", "2h", "3d".

/// `at` relative to `now`, both in milliseconds since the Unix epoch.
pub fn ago(at: i64, now: i64) -> String {
    let s = (now - at).max(0) / 1000;
    match s {
        0..60 => "now".into(),
        60..3600 => format!("{}m", s / 60),
        3600..86_400 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86_400),
    }
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::ago;

    #[test]
    fn the_fewest_characters_that_say_how_long() {
        let now = 10_000_000_000;
        assert_eq!(ago(now - 5_000, now), "now");
        assert_eq!(ago(now - 4 * 60_000, now), "4m");
        assert_eq!(ago(now - 2 * 3_600_000, now), "2h");
        assert_eq!(ago(now - 3 * 86_400_000, now), "3d");
        assert_eq!(ago(now + 5_000, now), "now", "a clock a little ahead isn't the future");
    }
}
