//! UTC timestamps without a date crate. Civil-from-days conversion after H. Hinnant,
//! "chrono-Compatible Low-Level Date Algorithms" (published algorithm, proleptic Gregorian).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// (year, month 1..=12, day 1..=31) of a day count since 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m as u32, d as u32)
}

fn parts(t: SystemTime) -> (i64, u32, u32, u64, u64, u64, u32) {
    let d = t.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    let s = d.as_secs();
    let (y, mo, da) = civil_from_days((s / 86_400) as i64);
    let r = s % 86_400;
    (y, mo, da, r / 3600, r / 60 % 60, r % 60, d.subsec_millis())
}

/// `yyyymmddThhmmss` (UTC), the run-id stamp.
pub fn compact(t: SystemTime) -> String {
    let (y, mo, d, h, mi, s, _) = parts(t);
    format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}")
}

/// `yyyy-mm-ddThh:mm:ss.mmmZ` (UTC, fixed width so text order is time order).
pub fn rfc3339_ms(t: SystemTime) -> String {
    let (y, mo, d, h, mi, s, ms) = parts(t);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms:03}Z")
}

/// [`rfc3339_ms`] of now.
pub fn now() -> String {
    rfc3339_ms(SystemTime::now())
}

/// `yyyy-mm-ddThh:mm:ss.nnnnnnnnnZ` (UTC with nanoseconds, fixed width): the run service's submission order.
pub fn rfc3339_ns(t: SystemTime) -> String {
    let (y, mo, d, h, mi, s, _) = parts(t);
    let ns = t.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).subsec_nanos();
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ns:09}Z")
}

/// Seconds since 1970 of a UTC time as [`rfc3339_ms`] and [`rfc3339_ns`] write it; `None` for any other text. Days from
/// the civil date by the inverse of [`civil_from_days`] (the same published algorithm).
pub fn parse_utc(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let marks = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')];
    if !s.is_ascii() || b.len() < 20 || b[b.len() - 1] != b'Z' || marks.iter().any(|&(i, c)| b[i] != c) {
        return None;
    }
    let int = |a: usize, z: usize| s[a..z].parse::<u32>().ok();
    let (y, m, d) = (i64::from(int(0, 4)?), i64::from(int(5, 7)?), i64::from(int(8, 10)?));
    let (h, mi, sec) = (int(11, 13)?, int(14, 16)?, s[17..s.len() - 1].parse::<f64>().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || h > 23 || mi > 59 || !(0.0..61.0).contains(&sec) {
        return None;
    }
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days as f64 * 86_400.0 + f64::from(h) * 3600.0 + f64::from(mi) * 60.0 + sec)
}

#[cfg(test)]
mod parse_tests {
    use super::*;

    /// F-1458 (ADR 1596): the inverse of the two writers; other texts are refused.
    #[test]
    fn utc_times_are_read_back() {
        for s in [0u64, 951_782_400, 951_868_799, 1_798_243_200, 4_102_444_800] {
            let t = UNIX_EPOCH + Duration::from_millis(s * 1000 + 125);
            for text in [rfc3339_ms(t), rfc3339_ns(t)] {
                let got = parse_utc(&text).unwrap();
                assert!((got - (s as f64 + 0.125)).abs() < 1e-6, "{text}: {got}");
            }
        }
        for bad in [
            "",
            "2026-12-26",
            "2026-13-26T00:00:00Z",
            "2026-12-26T00:00:00",
            "2026-12-26 00:00:00Z",
        ] {
            assert_eq!(parse_utc(bad), None, "{bad}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        let at = |s: u64| rfc3339_ms(UNIX_EPOCH + Duration::from_secs(s));
        assert_eq!(at(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00.000Z");
        assert_eq!(at(951_868_800), "2000-03-01T00:00:00.000Z");
        assert_eq!(at(1_709_164_800), "2024-02-29T00:00:00.000Z");
        assert_eq!(at(1_700_000_000), "2023-11-14T22:13:20.000Z");
        assert_eq!(
            compact(UNIX_EPOCH + Duration::from_millis(1_700_000_000_999)),
            "20231114T221320"
        );
    }

    #[test]
    fn days_step_one_calendar_day_at_a_time() {
        // Every day from 1970 to about 2243 follows its predecessor in the calendar.
        let mut prev = civil_from_days(0);
        for z in 1..100_000 {
            let cur = civil_from_days(z);
            let next_day = (prev.0, prev.1, prev.2 + 1);
            let next_month = (prev.0, prev.1 + 1, 1);
            let next_year = (prev.0 + 1, 1, 1);
            assert!(
                cur == next_day || cur == next_month || cur == next_year,
                "day {z}: {prev:?} -> {cur:?}"
            );
            assert!(cur.2 <= 31 && (cur.1 != 2 || cur.2 <= 29), "{cur:?}");
            prev = cur;
        }
    }
}
