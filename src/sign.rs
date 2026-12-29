//! Request signing for SnapTrade API-key authentication.
//!
//! SnapTrade signs API-key requests with an HMAC-SHA256 digest of a
//! canonicalized JSON payload, base64-encoded and sent in the `Signature`
//! header. See <https://docs.snaptrade.com/docs/request-signatures> for the
//! normative description; the algorithm implemented here is:
//!
//! 1. Build the signature payload object:
//!    `{"content": <body or null>, "path": <path>, "query": <query>}`
//! 2. Canonicalize it: object keys sorted alphabetically at every level, no
//!    insignificant whitespace, encoded as UTF-8.
//! 3. HMAC-SHA256 the canonical string with the raw `consumerKey` bytes.
//! 4. Base64-encode (standard alphabet) the digest.
//!
//! The same canonicalization is applied to request bodies before they are
//! sent, so the bytes on the wire and the bytes that were signed always
//! agree.

use base64::Engine;
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;

/// Computes the value of the `Signature` header for a request.
///
/// * `consumer_key` — the API key's consumer key (the HMAC secret).
/// * `path` — the request path exactly as sent, excluding the query string.
/// * `query` — the raw query string exactly as sent, excluding the leading `?`.
/// * `content` — the JSON request body, or `None` when the request has no
///   body or the body is an empty JSON object (both sign as `null`).
pub(crate) fn compute_signature(
    consumer_key: &str,
    path: &str,
    query: &str,
    content: Option<&Value>,
) -> String {
    let canonical = canonical_signature_payload(content, path, query);
    let mut mac = Hmac::<Sha256>::new_from_slice(consumer_key.as_bytes())
        .expect("HMAC accepts any key length");
    mac.update(canonical.as_bytes());
    let digest = mac.finalize().into_bytes();
    base64::engine::general_purpose::STANDARD.encode(digest)
}

/// Builds the canonical signature payload string.
///
/// serde_json's default map implementation is a `BTreeMap`, so object keys are
/// emitted in sorted order at every level, which is exactly the canonical form
/// the API expects. Empty bodies (and empty JSON objects) sign as `null`.
fn canonical_signature_payload(content: Option<&Value>, path: &str, query: &str) -> String {
    let content = match content {
        Some(Value::Object(map)) if map.is_empty() => Value::Null,
        other => other.cloned().unwrap_or(Value::Null),
    };
    let payload = serde_json::json!({
        "content": content,
        "path": path,
        "query": query,
    });
    // serde_json serializes compactly and sorts object keys (BTreeMap).
    serde_json::to_string(&payload).expect("signature payload is always serializable")
}

/// Serializes a request body into the exact bytes sent on the wire.
///
/// Object keys are sorted alphabetically at every level (canonical form), so
/// the wire bytes and the signed bytes are identical.
pub(crate) fn canonical_body_bytes(body: &Value) -> Vec<u8> {
    let bytes = serde_json::to_vec(body).expect("body is always serializable");
    // serde_json emits compact JSON without a trailing newline.
    debug_assert!(bytes.last() != Some(&b'\n'));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_payload_sorts_keys_at_every_level() {
        let content = json!({"zebra": 1, "apple": {"y": 2, "b": [{"z": 3, "a": 4}]}});
        let canonical = canonical_signature_payload(Some(&content), "/symbols", "clientId=x&timestamp=1");
        assert_eq!(
            canonical,
            r#"{"content":{"apple":{"b":[{"a":4,"z":3}],"y":2},"zebra":1},"path":"/symbols","query":"clientId=x&timestamp=1"}"#
        );
    }

    #[test]
    fn empty_object_body_signs_as_null() {
        let canonical = canonical_signature_payload(Some(&json!({})), "/p", "");
        assert_eq!(canonical, r#"{"content":null,"path":"/p","query":""}"#);
    }

    #[test]
    fn null_body_signs_as_null() {
        let canonical = canonical_signature_payload(None, "/p", "");
        assert_eq!(canonical, r#"{"content":null,"path":"/p","query":""}"#);
    }

    #[test]
    fn signature_is_stable_and_key_dependent() {
        let content = json!({"substring": "AAPL"});
        let sig = compute_signature("consumer_key", "/symbols", "clientId=c&timestamp=1", Some(&content));
        let sig2 = compute_signature("consumer_key", "/symbols", "clientId=c&timestamp=1", Some(&content));
        assert_eq!(sig, sig2);
        let other = compute_signature("different_key", "/symbols", "clientId=c&timestamp=1", Some(&content));
        assert_ne!(sig, other);
    }

    // --- Golden vectors from the official Python SDK -------------------------
    //
    // Produced by `compute_request_signature` in
    // snaptrade-sdks/sdks/python/snaptrade_client/request_after_hook.py
    // with consumer key "test-consumer-key".

    #[test]
    fn golden_get_request_without_body() {
        assert_eq!(
            compute_signature(
                "test-consumer-key",
                "/symbols",
                "clientId=c123&timestamp=1700000000",
                None
            ),
            "EBhPo9olKAkZflN+bPuiTMX70ujxJWQ2IdC/EJqrd9s="
        );
    }

    #[test]
    fn golden_post_request_with_body() {
        assert_eq!(
            compute_signature(
                "test-consumer-key",
                "/snapTrade/registerUser",
                "clientId=c123&timestamp=1700000000",
                Some(&json!({"userId": "user-1"}))
            ),
            "BnDbeYLijMZU8jaxuriATocSw143bs0q/oJjjORFC3M="
        );
    }

    #[test]
    fn golden_post_request_with_user_credentials() {
        assert_eq!(
            compute_signature(
                "test-consumer-key",
                "/trade/place",
                "clientId=c123&timestamp=1700000000&userId=u1&userSecret=s1",
                Some(&json!({
                    "account_id": "acct-1",
                    "action": "BUY",
                    "order_type": "Limit",
                "price": 101.5,
                    "units": 10
                }))
            ),
            "zqd4FyPfRo9mQYe/KeTBSWWXlRNBAFFKSy1m8rahEV4="
        );
    }

    #[test]
    fn golden_empty_object_body_signs_as_null_content() {
        assert_eq!(
            compute_signature(
                "test-consumer-key",
                "/trade/place",
                "clientId=c123&timestamp=1700000000",
                Some(&json!({}))
            ),
            "xKvD0+mIxh82KXJWYck8N6LXzm4iKQrPqGFUF6EQ/Cc="
        );
    }

    #[test]
    fn golden_body_with_special_characters() {
        assert_eq!(
            compute_signature(
                "test-consumer-key",
                "/symbols/%20weird%20path",
                "clientId=c&timestamp=1",
                Some(&json!({"substring": "AAPL & Co <test> \"quoted\""}))
            ),
            "HzRA1HTCkXvJW/eJB4/PLA0xV3qw6CqC77mwLdDyfAo="
        );
    }

    #[test]
    fn signature_depends_on_query_order() {
        // The query string is signed verbatim; different orders produce
        // different signatures. This is why the SDK controls query order.
        let a = compute_signature("k", "/p", "clientId=c&timestamp=1", None);
        let b = compute_signature("k", "/p", "timestamp=1&clientId=c", None);
        assert_ne!(a, b);
    }
}