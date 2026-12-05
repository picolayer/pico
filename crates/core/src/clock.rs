use chrono::Utc;
use monism_protocol::Time;

/// Where "now" comes from. The daemon uses [`SystemClock`]; tests move a `FakeClock` (feature
/// `testkit`) by hand so timeouts, batching and aging are exact.
pub trait Clock: Send + Sync {
    fn now(&self) -> Time;

    /// How far the user's clock is from UTC at `at` (this machine's time zone), so "tomorrow at
    /// 6pm" means their 6pm.
    fn offset(&self, at: Time) -> chrono::FixedOffset {
        *at.with_timezone(&chrono::Local).offset()
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Time {
        Utc::now()
    }
}

#[cfg(feature = "testkit")]
pub use fake::FakeClock;

#[cfg(feature = "testkit")]
mod fake {
    use super::Clock;
    use monism_protocol::Time;
    use std::sync::{Arc, Mutex, PoisonError};

    #[derive(Clone)]
    pub struct FakeClock(Arc<Mutex<Time>>);

    impl FakeClock {
        pub fn at(t: Time) -> FakeClock {
            FakeClock(Arc::new(Mutex::new(t)))
        }

        pub fn advance(&self, d: chrono::TimeDelta) {
            *self.0.lock().unwrap_or_else(PoisonError::into_inner) += d;
        }

        pub fn advance_minutes(&self, m: i64) {
            self.advance(chrono::TimeDelta::minutes(m));
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Time {
            *self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// Tests live in UTC, whatever the machine running them says.
        fn offset(&self, _: Time) -> chrono::FixedOffset {
            chrono::FixedOffset::east_opt(0).expect("zero is an offset")
        }
    }
}
