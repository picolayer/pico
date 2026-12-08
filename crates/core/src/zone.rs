//! The time zone the lead and its workers give and read times in (Settings → Time zone). Unset,
//! it's this Mac's, and follows the Mac when you travel; set, it stays put wherever the Mac is.
//! Either way the lead is told the time in it, not in UTC.

use chrono::{DateTime, FixedOffset};
use pico_protocol::Time;
use pico_store::Store;

const KEY: &str = "time_zone";

/// A time zone by its IANA name (`Europe/Kyiv`), from macOS's own database.
#[derive(Debug, Clone)]
pub struct Zone {
    name: String,
    tz: jiff::tz::TimeZone,
}

impl Zone {
    /// This Mac's (UTC when it can't be told).
    pub fn mac() -> Zone {
        let tz = jiff::tz::TimeZone::try_system().unwrap_or(jiff::tz::TimeZone::UTC);
        let name = tz.iana_name().unwrap_or("UTC").to_string();
        Zone { name, tz }
    }

    /// The zone called `name`; None when there's none by that name.
    pub fn named(name: &str) -> Option<Zone> {
        let name = name.trim();
        let tz = jiff::tz::TimeZone::get(name).ok()?;
        Some(Zone { name: tz.iana_name().unwrap_or(name).to_string(), tz })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// `t` on this zone's clock.
    pub fn at(&self, t: Time) -> DateTime<FixedOffset> {
        let seconds = jiff::Timestamp::from_second(t.timestamp()).map_or(0, |ts| self.tz.to_offset(ts).seconds());
        let utc = FixedOffset::east_opt(0).expect("0 is an offset");
        t.with_timezone(&FixedOffset::east_opt(seconds).unwrap_or(utc))
    }

    /// For the lead's NOW: "Tuesday 2026-12-08 04:30 Europe/Kyiv (+02:00)".
    pub fn now(&self, t: Time) -> String {
        let at = self.at(t);
        format!("{} {} ({})", at.format("%A %Y-%m-%d %H:%M"), self.name, at.format("%:z"))
    }

    /// A time the lead is shown: "2026-12-08 09:00 +02:00".
    pub fn time(&self, t: Time) -> String {
        self.at(t).format("%Y-%m-%d %H:%M %:z").to_string()
    }
}

/// The zone you set in Settings; None: you didn't, so it's the Mac's.
pub async fn chosen(store: &Store) -> pico_store::Result<Option<String>> {
    Ok(store.meta(KEY).await?.filter(|z| !z.trim().is_empty()))
}

/// The zone to work in: yours, or the Mac's.
pub async fn load(store: &Store) -> pico_store::Result<Zone> {
    Ok(chosen(store).await?.as_deref().and_then(Zone::named).unwrap_or_else(Zone::mac))
}

/// Keep `zone` from now on; None (or a name that isn't a zone): follow the Mac again. Says what
/// was kept.
pub async fn save(store: &Store, zone: Option<&str>) -> pico_store::Result<Option<String>> {
    let zone = zone.and_then(Zone::named).map(|z| z.name);
    store.set_meta(KEY, zone.as_deref().unwrap_or("")).await?;
    Ok(zone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;

    #[test]
    fn a_time_is_told_on_the_zone_s_clock_with_its_offset() {
        let kyiv = Zone::named("Europe/Kyiv").unwrap();
        let winter = chrono::Utc.with_ymd_and_hms(2026, 12, 8, 2, 30, 0).unwrap();
        assert_eq!(kyiv.now(winter), "Tuesday 2026-12-08 04:30 Europe/Kyiv (+02:00)");
        let summer = chrono::Utc.with_ymd_and_hms(2026, 7, 1, 9, 0, 0).unwrap();
        assert_eq!(kyiv.time(summer), "2026-07-01 12:00 +03:00", "summer time");
        let la = Zone::named(" America/Los_Angeles ").unwrap();
        assert_eq!(la.time(winter), "2026-12-07 18:30 -08:00", "the day before");
    }

    #[test]
    fn only_real_zones_are_named() {
        assert!(Zone::named("Mars/Olympus_Mons").is_none());
        assert!(Zone::named("").is_none());
        assert_eq!(
            Zone::named("UTC").unwrap().time(chrono::Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()),
            "2026-01-01 00:00 +00:00"
        );
    }
}
