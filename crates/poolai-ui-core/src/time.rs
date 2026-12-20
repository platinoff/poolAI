//! Central UTC time helpers on `jiff` — chrono migration band 1 (2026-12-19).
//!
//! chrono is unmaintained (RUSTSEC-2026-0543); poolAI migrates to `jiff`
//! band by band (see `docs/development/HANDOFF_NEW_SESSION.md`). This module
//! is the single place new code should take timestamps from, so later bands
//! only swap field types to [`UtcTimestamp`] and call sites to these helpers.
//!
//! Wire-format contract (byte-identical to the chrono output it replaces):
//! - [`format_rfc3339`] == chrono `DateTime<Utc>::to_rfc3339()`:
//!   `2026-06-13T12:00:00.123+00:00` (fraction grouped to 3/6/9 digits,
//!   omitted when zero, `+00:00` suffix — NOT jiff's default `Z`).
//! - [`format_rfc3339_secs_z`] == chrono
//!   `to_rfc3339_opts(SecondsFormat::Secs, true)`: `2026-06-13T12:00:00Z`.
//! - [`serde_rfc3339_z`] == chrono's serde impl for `DateTime<Utc>`:
//!   `2026-06-13T12:00:00.100Z` (note `.100`: chrono pads the fraction to
//!   3/6/9 digits, jiff's own serde trims to `.1` — hence this module).
//!   Use `#[serde(with = "poolai_ui_core::time::serde_rfc3339_z")]` on
//!   migrated fields; do NOT derive serde on the raw `Timestamp` if the
//!   field was previously a chrono `DateTime<Utc>` on the wire.

use jiff::Timestamp;

/// UTC timestamp type replacing chrono `DateTime<Utc>` during migration.
pub type UtcTimestamp = Timestamp;

/// Signed duration replacing chrono `Duration` (`from_secs`/`from_mins`/
/// `from_hours`/`from_millis`; `UtcTimestamp ± SignedDuration` and
/// `duration_since` mirror chrono arithmetic, panicking on overflow).
pub use jiff::SignedDuration;

/// Current UTC time (chrono `Utc::now()`).
pub fn now() -> UtcTimestamp {
    Timestamp::now()
}

/// Current unix time in whole seconds (chrono `Utc::now().timestamp()`).
pub fn now_unix_secs() -> i64 {
    Timestamp::now().as_second()
}

/// Parse an RFC3339 timestamp with any offset, normalized to UTC
/// (chrono `DateTime::parse_from_rfc3339(..).with_timezone(&Utc)`).
pub fn parse_rfc3339(raw: &str) -> Option<UtcTimestamp> {
    raw.trim().parse::<Timestamp>().ok()
}

/// Timestamp from unix seconds (chrono `DateTime::from_timestamp(secs, 0)`).
pub fn from_unix_secs(secs: i64) -> Option<UtcTimestamp> {
    Timestamp::from_second(secs).ok()
}

/// Timestamp from unix nanoseconds (exact bridge while chrono-typed call
/// sites remain in later migration bands).
pub fn from_unix_nanos(nanos: i128) -> Option<UtcTimestamp> {
    Timestamp::from_nanosecond(nanos).ok()
}

/// Parse a naive civil datetime with `format`, interpreted as UTC (chrono
/// `DateTime::parse_from_str(.., format).with_timezone(&Utc)` on a naive
/// value, e.g. Azure `"%Y-%m-%d %H:%M:%S%.f"` expiry strings).
pub fn parse_naive_utc(format: &str, raw: &str) -> Option<UtcTimestamp> {
    let civil = jiff::civil::DateTime::strptime(format, raw.trim()).ok()?;
    jiff::tz::Offset::UTC.to_timestamp(civil).ok()
}

/// Chrono `SecondsFormat::AutoSi` fraction: `.mmm`, `.mmmmmm` or
/// `.mmmmmmmmm`, omitted entirely when the sub-second part is zero.
fn fraction_autosi(ts: UtcTimestamp) -> String {
    let nanos = ts.subsec_nanosecond();
    if nanos == 0 {
        String::new()
    } else if nanos % 1_000_000 == 0 {
        format!(".{:03}", nanos / 1_000_000)
    } else if nanos % 1_000 == 0 {
        format!(".{:06}", nanos / 1_000)
    } else {
        format!(".{nanos:09}")
    }
}

/// Byte-identical to chrono `DateTime<Utc>::to_rfc3339()`.
pub fn format_rfc3339(ts: UtcTimestamp) -> String {
    format!(
        "{}{}+00:00",
        ts.strftime("%Y-%m-%dT%H:%M:%S"),
        fraction_autosi(ts)
    )
}

/// Byte-identical to chrono `to_rfc3339_opts(SecondsFormat::Secs, true)`
/// and to chrono serde output for whole-second timestamps.
pub fn format_rfc3339_secs_z(ts: UtcTimestamp) -> String {
    ts.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Byte-identical to chrono serde serialization of `DateTime<Utc>`.
pub fn format_serde_rfc3339_z(ts: UtcTimestamp) -> String {
    format!(
        "{}{}Z",
        ts.strftime("%Y-%m-%dT%H:%M:%S"),
        fraction_autosi(ts)
    )
}

/// Dashboard display `YYYY-MM-DD HH:MM:SS UTC` (chrono
/// `format("%Y-%m-%d %H:%M:%S UTC")`).
pub fn format_utc_display(ts: UtcTimestamp) -> String {
    ts.strftime("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// Byte-identical to chrono `DateTime<Utc>` `Display`:
/// `2026-06-13 12:00:00.100 UTC` (fraction grouped to 3/6/9 digits,
/// omitted when zero). Used where error/log text embedded `{timestamp}`.
pub fn format_chrono_display(ts: UtcTimestamp) -> String {
    format!(
        "{}{} UTC",
        ts.strftime("%Y-%m-%d %H:%M:%S"),
        fraction_autosi(ts)
    )
}

/// Clock `HH:MM:SS` in UTC (chrono `format("%H:%M:%S")` on a UTC value).
pub fn format_hms_utc(ts: UtcTimestamp) -> String {
    ts.strftime("%H:%M:%S").to_string()
}

/// Serde module replicating chrono `DateTime<Utc>` wire format exactly.
/// See the module docs for why jiff's own serde is not byte-identical.
pub mod serde_rfc3339_z {
    use super::{format_serde_rfc3339_z, parse_rfc3339, UtcTimestamp};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(ts: &UtcTimestamp, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(&format_serde_rfc3339_z(*ts))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<UtcTimestamp, D::Error> {
        let raw = String::deserialize(de)?;
        parse_rfc3339(&raw)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid RFC3339 timestamp: {raw}")))
    }

    /// `Option<UtcTimestamp>` variant for `#[serde(with = "...::option")]`.
    pub mod option {
        use super::super::{format_serde_rfc3339_z, parse_rfc3339, UtcTimestamp};
        use serde::{Deserialize, Deserializer, Serializer};

        pub fn serialize<S: Serializer>(
            ts: &Option<UtcTimestamp>,
            ser: S,
        ) -> Result<S::Ok, S::Error> {
            match ts {
                Some(ts) => ser.serialize_some(&format_serde_rfc3339_z(*ts)),
                None => ser.serialize_none(),
            }
        }

        pub fn deserialize<'de, D: Deserializer<'de>>(
            de: D,
        ) -> Result<Option<UtcTimestamp>, D::Error> {
            let raw = Option::<String>::deserialize(de)?;
            match raw {
                None => Ok(None),
                Some(raw) => parse_rfc3339(&raw).map(Some).ok_or_else(|| {
                    serde::de::Error::custom(format!("invalid RFC3339 timestamp: {raw}"))
                }),
            }
        }
    }

    /// `Option<HashMap<String, UtcTimestamp>>` variant (raid
    /// `remote_versions` wire map) for `#[serde(with = "...::option_map")]`.
    pub mod option_map {
        use super::super::{format_serde_rfc3339_z, parse_rfc3339, UtcTimestamp};
        use serde::{Deserialize, Deserializer, Serializer};
        use std::collections::HashMap;

        pub fn serialize<S: Serializer>(
            map: &Option<HashMap<String, UtcTimestamp>>,
            ser: S,
        ) -> Result<S::Ok, S::Error> {
            match map {
                Some(map) => {
                    let raw: HashMap<&String, String> = map
                        .iter()
                        .map(|(k, v)| (k, format_serde_rfc3339_z(*v)))
                        .collect();
                    ser.serialize_some(&raw)
                }
                None => ser.serialize_none(),
            }
        }

        pub fn deserialize<'de, D: Deserializer<'de>>(
            de: D,
        ) -> Result<Option<HashMap<String, UtcTimestamp>>, D::Error> {
            let raw = Option::<HashMap<String, String>>::deserialize(de)?;
            match raw {
                None => Ok(None),
                Some(raw) => raw
                    .into_iter()
                    .map(|(k, v)| {
                        parse_rfc3339(&v).map(|ts| (k, ts)).ok_or_else(|| {
                            serde::de::Error::custom(format!("invalid RFC3339 timestamp: {v}"))
                        })
                    })
                    .collect::<Result<HashMap<_, _>, _>>()
                    .map(Some),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(secs: i64, nanos: i32) -> UtcTimestamp {
        Timestamp::from_nanosecond(secs as i128 * 1_000_000_000 + nanos as i128).unwrap()
    }

    #[test]
    fn format_rfc3339_matches_chrono_to_rfc3339() {
        // Expected strings captured from chrono 0.4 DateTime<Utc>::to_rfc3339.
        assert_eq!(
            format_rfc3339(ts(1_718_280_000, 0)),
            "2024-06-13T12:00:00+00:00"
        );
        assert_eq!(
            format_rfc3339(ts(1_718_280_000, 123_000_000)),
            "2024-06-13T12:00:00.123+00:00"
        );
        assert_eq!(
            format_rfc3339(ts(1_718_280_000, 100_000_000)),
            "2024-06-13T12:00:00.100+00:00"
        );
        assert_eq!(
            format_rfc3339(ts(1_718_280_000, 123_456_000)),
            "2024-06-13T12:00:00.123456+00:00"
        );
        assert_eq!(
            format_rfc3339(ts(1_718_280_000, 123_456_789)),
            "2024-06-13T12:00:00.123456789+00:00"
        );
    }

    #[test]
    fn format_serde_matches_chrono_serde() {
        // Expected strings captured from chrono 0.4 serde for DateTime<Utc>.
        assert_eq!(
            format_serde_rfc3339_z(ts(1_718_280_000, 0)),
            "2024-06-13T12:00:00Z"
        );
        assert_eq!(
            format_serde_rfc3339_z(ts(1_718_280_000, 100_000_000)),
            "2024-06-13T12:00:00.100Z"
        );
        assert_eq!(
            format_serde_rfc3339_z(ts(1_718_280_000, 123_456_789)),
            "2024-06-13T12:00:00.123456789Z"
        );
        assert_eq!(
            format_rfc3339_secs_z(ts(1_718_280_000, 999_000_000)),
            "2024-06-13T12:00:00Z"
        );
    }

    #[test]
    fn serde_roundtrip_and_legacy_chrono_strings_parse() {
        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct Wire {
            #[serde(with = "super::serde_rfc3339_z")]
            at: UtcTimestamp,
            #[serde(with = "super::serde_rfc3339_z::option")]
            maybe: Option<UtcTimestamp>,
        }
        let wire = Wire {
            at: ts(1_718_280_000, 100_000_000),
            maybe: None,
        };
        let json = serde_json::to_string(&wire).unwrap();
        assert_eq!(json, r#"{"at":"2024-06-13T12:00:00.100Z","maybe":null}"#);
        assert_eq!(serde_json::from_str::<Wire>(&json).unwrap(), wire);
        // Strings chrono wrote (Z, +00:00, fractional) must still parse.
        for raw in [
            "2024-06-13T12:00:00Z",
            "2024-06-13T12:00:00+00:00",
            "2024-06-13T12:00:00.123456789Z",
            "2024-06-13T14:00:00+02:00",
        ] {
            let parsed: Wire =
                serde_json::from_str(&format!(r#"{{"at":"{raw}","maybe":null}}"#)).unwrap();
            assert_eq!(parsed.at.as_second(), 1_718_280_000, "raw={raw}");
        }
    }

    #[test]
    fn parse_and_display_helpers() {
        let parsed = parse_rfc3339("2026-06-15T14:05:07+02:00").unwrap();
        assert_eq!(format_hms_utc(parsed), "12:05:07");
        assert_eq!(format_utc_display(parsed), "2026-06-15 12:05:07 UTC");
        // chrono DateTime<Utc> Display, incl. grouped fraction.
        assert_eq!(
            format_chrono_display(ts(1_718_280_000, 0)),
            "2024-06-13 12:00:00 UTC"
        );
        assert_eq!(
            format_chrono_display(ts(1_718_280_000, 100_000_000)),
            "2024-06-13 12:00:00.100 UTC"
        );
        assert!(parse_rfc3339("not-a-date").is_none());
        assert_eq!(
            from_unix_secs(1_718_280_000).unwrap().as_second(),
            1_718_280_000
        );
        assert!(from_unix_secs(i64::MAX).is_none());
    }

    #[test]
    fn parse_naive_utc_and_option_map_serde() {
        // Azure-style naive expiry, interpreted as UTC like chrono did.
        let parsed = parse_naive_utc("%Y-%m-%d %H:%M:%S%.f", "2024-06-13 12:00:00.100").unwrap();
        assert_eq!(format_serde_rfc3339_z(parsed), "2024-06-13T12:00:00.100Z");
        assert!(parse_naive_utc("%Y-%m-%d %H:%M:%S%.f", "nope").is_none());

        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct Wire {
            #[serde(with = "super::serde_rfc3339_z::option_map")]
            versions: Option<std::collections::HashMap<String, UtcTimestamp>>,
        }
        let wire = Wire {
            versions: Some(
                [("a".to_string(), ts(1_718_280_000, 100_000_000))]
                    .into_iter()
                    .collect(),
            ),
        };
        let json = serde_json::to_string(&wire).unwrap();
        assert_eq!(json, r#"{"versions":{"a":"2024-06-13T12:00:00.100Z"}}"#);
        assert_eq!(serde_json::from_str::<Wire>(&json).unwrap(), wire);
    }
}
