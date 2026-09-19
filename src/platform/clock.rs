//! Wall-clock adapter; animation timing remains monotonic and independent.
use chrono::{DateTime, FixedOffset};
pub fn now() -> DateTime<FixedOffset> {
    #[cfg(target_os = "android")]
    {
        // Android owns its timezone database; querying Java also observes live
        // timezone changes without relying on desktop zoneinfo paths.
        if let Ok(text) = super::android::system_time()
            && let Ok(time) = DateTime::parse_from_rfc3339(&text)
        {
            return time;
        }
        chrono::Utc::now().fixed_offset()
    }
    #[cfg(not(target_os = "android"))]
    chrono::Local::now().fixed_offset()
}
