use jiff::{tz::TimeZone, Timestamp, ZonedDateTime};

const LOCAL_LABEL_FORMAT: &str = "%b %-d, %-I:%M %p";

pub(crate) fn format_local_label(timestamp: Timestamp) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime(LOCAL_LABEL_FORMAT)
        .to_string()
}

pub(crate) fn format_utc_datetime(unix_secs: u64) -> String {
    i64::try_from(unix_secs)
        .ok()
        .and_then(|secs| Timestamp::from_second(secs).ok())
        .map(|ts| ts.to_string())
        .unwrap_or_else(|| "Unavailable".to_string())
}

pub(crate) fn now_label() -> String {
    ZonedDateTime::now()
        .strftime(LOCAL_LABEL_FORMAT)
        .to_string()
}

pub(crate) fn now_unix() -> u64 {
    Timestamp::now().as_second().max(0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_utc_datetime_matches_iso8601_utc() {
        assert_eq!(format_utc_datetime(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc_datetime(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(format_utc_datetime(u64::MAX), "Unavailable");
    }

    #[test]
    fn format_local_label_uses_unpadded_day_and_12h_clock() {
        let ts = "2026-01-05T15:04:05Z".parse::<Timestamp>().unwrap();
        let label = ts
            .to_zoned_datetime(TimeZone::UTC)
            .strftime(LOCAL_LABEL_FORMAT)
            .to_string();
        assert_eq!(label, "Jan 5, 3:04 PM");
        assert!(!format_local_label(ts).is_empty());
    }
}
