//! Minimal AWS Signature Version 4 signer for the REST fallback paths.
//!
//! Replaces the `aws-sign-v4` crate (whose API required an unmaintained
//! `chrono::DateTime<Utc>`) after the chrono→jiff migration. Uses only
//! direct dependencies already present in the crate (`jiff` via
//! [`crate::core::time`], `hmac`, `sha2`, `hex`, and `reqwest::Url`).

use crate::core::time::UtcTimestamp;
use hmac::{Hmac, Mac};
use http::header::HeaderMap;
use reqwest::Url;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

type HmacSha256 = Hmac<Sha256>;

const SHORT_DATE: &str = "%Y%m%d";
const LONG_DATETIME: &str = "%Y%m%dT%H%M%SZ";

/// Sign an AWS API request with Signature Version 4 and return the
/// `Authorization` header value.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sign_v4(
    method: &str,
    url: &str,
    datetime: UtcTimestamp,
    headers: &HeaderMap,
    region: &str,
    access_key: &str,
    secret_key: &str,
    service: &str,
    body: &str,
) -> Result<String, String> {
    let parsed = Url::parse(url).map_err(|e| format!("invalid AWS endpoint URL: {e}"))?;
    let canonical_uri = if parsed.path().is_empty() {
        "/"
    } else {
        parsed.path()
    };

    let mut query_pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(key, value)| (uri_encode(&key, true), uri_encode(&value, true)))
        .collect();
    query_pairs.sort();
    let canonical_query = query_pairs
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&");

    let mut canonical_headers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, value) in headers.iter() {
        if let Ok(value) = value.to_str() {
            canonical_headers
                .entry(name.as_str().to_ascii_lowercase())
                .or_default()
                .push(value.trim().to_string());
        }
    }
    let canonical_header_string = canonical_headers
        .iter()
        .map(|(name, values)| format!("{name}:{}\n", values.join(",")))
        .collect::<String>();
    let signed_headers = canonical_headers
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(";");

    let payload_hash = hex::encode(Sha256::digest(body.as_bytes()));
    let canonical_request = format!(
        "{method}\n{canonical_uri}\n{canonical_query}\n{canonical_header_string}\n{signed_headers}\n{payload_hash}"
    );

    let amz_date = datetime.strftime(LONG_DATETIME).to_string();
    let date = datetime.strftime(SHORT_DATE).to_string();
    let scope = format!("{date}/{region}/{service}/aws4_request");
    let canonical_hash = hex::encode(Sha256::digest(canonical_request.as_bytes()));
    let string_to_sign = format!("AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{canonical_hash}");

    let k_date = hmac_sha256(format!("AWS4{secret_key}").as_bytes(), date.as_bytes())?;
    let k_region = hmac_sha256(&k_date, region.as_bytes())?;
    let k_service = hmac_sha256(&k_region, service.as_bytes())?;
    let k_signing = hmac_sha256(&k_service, b"aws4_request")?;
    let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes())?);

    Ok(format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{scope}, SignedHeaders={signed_headers}, Signature={signature}"
    ))
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    let mut mac = HmacSha256::new_from_slice(key).map_err(|e| format!("invalid HMAC key: {e}"))?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn uri_encode(input: &str, encode_slash: bool) -> String {
    let mut out = String::with_capacity(input.len());
    for &byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b'/' if !encode_slash => out.push('/'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::time::parse_rfc3339;

    #[test]
    fn sign_v4_matches_aws_documented_get_vector() {
        let datetime = parse_rfc3339("2015-08-30T12:36:00Z").unwrap();
        let mut headers = HeaderMap::new();
        headers.insert("host", "iam.amazonaws.com".parse().unwrap());
        headers.insert(
            "content-type",
            "application/x-www-form-urlencoded; charset=utf-8"
                .parse()
                .unwrap(),
        );
        headers.insert("x-amz-date", "20150830T123600Z".parse().unwrap());
        let authorization = sign_v4(
            "GET",
            "https://iam.amazonaws.com/?Action=ListUsers&Version=2010-05-08",
            datetime,
            &headers,
            "us-east-1",
            "AKIDEXAMPLE",
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
            "iam",
            "",
        )
        .unwrap();
        assert_eq!(
            authorization,
            "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/iam/aws4_request, SignedHeaders=content-type;host;x-amz-date, Signature=5d672d79c15b13162d9279b0855cfba6789a8edb4c82c400e06b5924a6f2b5d7"
        );
    }

    #[test]
    fn sign_v4_ec2_post_query_uses_jiff_timestamp() {
        let datetime = parse_rfc3339("2026-12-20T16:40:00Z").unwrap();
        let mut headers = HeaderMap::new();
        headers.insert("host", "ec2.us-east-1.amazonaws.com".parse().unwrap());
        headers.insert("X-Amz-Date", "20261220T164000Z".parse().unwrap());
        headers.insert(
            "Content-Type",
            "application/x-www-form-urlencoded".parse().unwrap(),
        );
        let authorization = sign_v4(
            "POST",
            "https://ec2.us-east-1.amazonaws.com/?Action=RunInstances&Version=2016-11-15",
            datetime,
            &headers,
            "us-east-1",
            "AKIDEXAMPLE",
            "test-secret",
            "ec2",
            "",
        )
        .unwrap();
        let prefix = "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20261220/us-east-1/ec2/aws4_request, SignedHeaders=content-type;host;x-amz-date, Signature=";
        assert!(authorization.starts_with(prefix), "{authorization}");
        assert_eq!(authorization.len(), prefix.len() + 64);
    }
}
