#![forbid(unsafe_code)]
//! Vendor read projections only. No mutation, scheduler, script download or secret lookup.
mod account;
mod collect;
mod dns;
pub use dns::observe_dns;
pub mod lifecycle;
mod model;
mod paging;
mod project;
mod transport;
mod zone;
pub use collect::observe;
pub use model::{Observation, Report, Scope, State, ZoneScope};
pub use transport::{LiveRead, ReadError, Transport};

pub fn valid_id(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit())
}
pub fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}
pub fn utc_seconds(value: &str) -> Result<i64, &'static str> {
    use time::{OffsetDateTime, UtcOffset, format_description::well_known::Rfc3339};

    let date = OffsetDateTime::parse(value, &Rfc3339).map_err(|_| "invalid_utc_date")?;
    if date.offset() != UtcOffset::UTC {
        return Err("non_utc_date");
    }
    Ok(date.unix_timestamp())
}
pub fn digest(value: &serde_json::Value) -> String {
    use sha2::{Digest, Sha256};
    fn canonical(value: &serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Object(map) => {
                let sorted: std::collections::BTreeMap<_, _> =
                    map.iter().map(|(k, v)| (k.clone(), canonical(v))).collect();
                serde_json::to_value(sorted).expect("JSON map serialization")
            }
            serde_json::Value::Array(rows) => rows.iter().map(canonical).collect(),
            other => other.clone(),
        }
    }
    Sha256::digest(canonical(value).to_string().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
