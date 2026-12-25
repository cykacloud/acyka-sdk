//! Checking that a delivery came from us.
//!
//! Thirty lines, every one of which is a line somebody gets wrong when they
//! write it themselves — which is why it is in the library rather than in the
//! documentation.
//!
//! The three that matter:
//!
//! - **the raw body, not a parsed one.** The signature covers the bytes that
//!   were sent. Parsing and re-serialising gives a different string the moment
//!   key order or number formatting differs, and the check then fails for good
//!   reasons that look like bad ones.
//! - **a constant-time compare.** `a == b` on bytes returns as soon as two
//!   differ, and how long that took measures how much of the signature was
//!   right — a hundred requests per byte, and a forgeable signature at the end
//!   of it. `Mac::verify_slice` does not.
//! - **the timestamp.** The signed string is `<t>.<body>`, so a captured
//!   delivery signs valid for ever unless somebody checks how old `t` is.

use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;

use crate::models::Event;

/// A delivery that is not ours, or not this minute's.
#[derive(Debug, thiserror::Error)]
pub enum BadSignature {
    #[error("there was no signature header")]
    Missing,
    #[error("the header was not `t=…,v1=…`")]
    Shape,
    #[error("it is {age}s old, and the tolerance is {tolerance}s")]
    Stale { age: u64, tolerance: u64 },
    #[error("it does not match the body")]
    Mismatch,
    #[error("the body was not the shape a delivery has")]
    Malformed(#[source] serde_json::Error),
}

/// One thing that happened.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Delivery {
    /// the same one when a delivery is repeated: remember it, and nothing happens
    /// twice
    pub id: String,
    pub created_at: String,
    /// sent by hand from the console, to see whether your address answers
    pub test: bool,
    pub event: Event,
}

/// The same, as it lies on the wire.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw {
    id: String,
    r#type: String,
    created_at: String,
    #[serde(default)]
    test: bool,
    data: Value,
}

/// `t=1700000000,v1=<hex>` as its two halves.
fn parts(header: &str) -> Option<(u64, &str)> {
    let mut at: Option<u64> = None;
    let mut mac: Option<&str> = None;
    for piece in header.split(',') {
        let (key, value) = piece.split_once('=')?;
        match key.trim() {
            "t" => at = value.trim().parse().ok(),
            "v1" => mac = Some(value.trim()),
            _ => {}
        }
    }
    Some((at?, mac?))
}

/// The delivery, or a [`BadSignature`].
///
/// ```no_run
/// use acyka::webhooks::verify;
/// use acyka::Event;
///
/// # fn receive(body: &[u8], header: Option<&str>, secret: &str) -> Result<(), acyka::webhooks::BadSignature> {
/// // `body` is the raw bytes, before any parsing; `header` is X-Acyka-Signature
/// let delivery = verify(body, header, secret)?;
/// match delivery.event {
///     Event::EpisodeAired(aired) => println!("episode {}", aired.episode),
///     other => println!("{}", other.kind()),
/// }
/// # Ok(())
/// # }
/// ```
pub fn verify(
    body: &[u8],
    signature: Option<&str>,
    secret: &str,
) -> Result<Delivery, BadSignature> {
    verify_at(body, signature, secret, 300, now())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The same check with the clock handed in, and how many seconds off it a delivery
/// may be.
pub fn verify_at(
    body: &[u8],
    signature: Option<&str>,
    secret: &str,
    tolerance: u64,
    seconds: u64,
) -> Result<Delivery, BadSignature> {
    let header = signature
        .filter(|s| !s.is_empty())
        .ok_or(BadSignature::Missing)?;
    let (at, said) = parts(header).ok_or(BadSignature::Shape)?;

    // Both directions. A delivery from the future is a clock that is wrong, and
    // accepting it would mean accepting one whose `t` an attacker chose.
    let age = seconds.abs_diff(at);
    if age > tolerance {
        return Err(BadSignature::Stale { age, tolerance });
    }

    let expected = hex::decode(said).map_err(|_| BadSignature::Shape)?;

    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("any key length");
    mac.update(at.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);
    mac.verify_slice(&expected)
        .map_err(|_| BadSignature::Mismatch)?;

    let raw: Raw = serde_json::from_slice(body).map_err(BadSignature::Malformed)?;
    Ok(Delivery {
        id: raw.id,
        created_at: raw.created_at,
        test: raw.test,
        event: Event::read(&raw.r#type, raw.data).map_err(BadSignature::Malformed)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "acyw_0123456789abcdef";
    const BODY: &[u8] = br#"{"id":"evt_1","type":"anime.rated","createdAt":"2026-12-24T10:00:00Z","data":{"userId":"7","animeId":"a21","shikimoriId":21,"score":null}}"#;
    const NOW: u64 = 1_700_000_000;

    fn sign(body: &[u8], at: u64, secret: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("key");
        mac.update(at.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        format!("t={at},v1={}", hex::encode(mac.finalize().into_bytes()))
    }

    fn check(body: &[u8], header: Option<&str>) -> Result<Delivery, BadSignature> {
        verify_at(body, header, SECRET, 300, NOW)
    }

    #[test]
    fn a_delivery_that_is_ours_comes_back_parsed() {
        let said = check(BODY, Some(&sign(BODY, NOW, SECRET))).expect("verifies");
        assert_eq!(said.id, "evt_1");
        assert_eq!(said.created_at, "2026-12-24T10:00:00Z");
        assert!(!said.test);
        assert_eq!(said.event.kind(), "anime.rated");
        match said.event {
            Event::AnimeRated(rated) => assert_eq!((rated.shikimori_id, rated.score), (21, None)),
            other => panic!("{other:?}"),
        }
    }

    /// The api may learn to say more than this version knows, and that is not a
    /// reason to answer it with an error.
    #[test]
    fn a_kind_nobody_here_has_heard_of_is_handed_over_as_it_came() {
        let body =
            br#"{"id":"evt_2","type":"moon.risen","createdAt":"x","test":true,"data":{"n":1}}"#;
        let said = check(body, Some(&sign(body, NOW, SECRET))).expect("verifies");
        assert!(said.test);
        assert_eq!(said.event.kind(), "moon.risen");
        assert!(matches!(said.event, Event::Unknown { data, .. } if data["n"] == 1));
    }

    #[test]
    fn a_body_edited_after_signing() {
        let header = sign(BODY, NOW, SECRET);
        let tampered = String::from_utf8_lossy(BODY).replace("21", "22");
        assert!(matches!(
            check(tampered.as_bytes(), Some(&header)),
            Err(BadSignature::Mismatch)
        ));
    }

    #[test]
    fn a_signature_made_with_another_secret() {
        let header = sign(BODY, NOW, "acyw_someone_elses");
        assert!(matches!(
            check(BODY, Some(&header)),
            Err(BadSignature::Mismatch)
        ));
    }

    /// The whole reason the timestamp is inside the signed string: signing the
    /// body alone gives a signature that never stops being valid.
    #[test]
    fn a_replay_of_a_real_delivery_from_an_hour_ago() {
        let header = sign(BODY, NOW - 3600, SECRET);
        assert!(matches!(
            check(BODY, Some(&header)),
            Err(BadSignature::Stale { age: 3600, .. })
        ));
    }

    #[test]
    fn a_delivery_from_the_future_which_is_a_clock_somebody_chose() {
        let header = sign(BODY, NOW + 3600, SECRET);
        assert!(matches!(
            check(BODY, Some(&header)),
            Err(BadSignature::Stale { .. })
        ));
    }

    #[test]
    fn no_header_at_all() {
        assert!(matches!(check(BODY, None), Err(BadSignature::Missing)));
        assert!(matches!(check(BODY, Some("")), Err(BadSignature::Missing)));
    }

    #[test]
    fn a_header_in_some_other_shape() {
        for nonsense in ["deadbeef", "v1=deadbeef", "t=notanumber,v1=x"] {
            assert!(
                matches!(check(BODY, Some(nonsense)), Err(BadSignature::Shape)),
                "{nonsense} was accepted"
            );
        }
    }

    /// The constant-time compare's own case: right length, every byte wrong.
    #[test]
    fn a_signature_of_the_right_length_that_is_wrong() {
        let header = format!("t={NOW},v1={}", "0".repeat(64));
        assert!(matches!(
            check(BODY, Some(&header)),
            Err(BadSignature::Mismatch)
        ));
    }

    #[test]
    fn the_tolerance_is_five_minutes_and_movable() {
        let older = sign(BODY, NOW - 310, SECRET);
        assert!(check(BODY, Some(&sign(BODY, NOW - 290, SECRET))).is_ok());
        assert!(check(BODY, Some(&older)).is_err());
        // a caller who knows their queue is slow can say so
        assert!(verify_at(BODY, Some(&older), SECRET, 600, NOW).is_ok());
    }
}
