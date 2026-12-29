//! Deterministic query-string construction.
//!
//! The signature payload signs the *exact* query string that is sent, so the
//! SDK builds the query string itself and never lets an HTTP layer reorder or
//! re-encode it. Parameters are emitted in insertion order; values are
//! percent-encoded per RFC 3986.

/// An ordered query-string builder.
#[derive(Debug, Default, Clone)]
pub(crate) struct QueryBuilder {
    params: Vec<(String, String)>,
}

impl QueryBuilder {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Appends a parameter. Callers control ordering; the SDK adds the auth
    /// parameters (`clientId`, `timestamp`, and optionally `userId` /
    /// `userSecret`) first, then operation-specific parameters.
    pub(crate) fn push(&mut self, key: &str, value: &str) {
        self.params.push((key.to_string(), value.to_string()));
    }

    /// Appends a parameter only when `value` is `Some`.
    pub(crate) fn push_opt(&mut self, key: &str, value: Option<&str>) {
        if let Some(v) = value {
            self.push(key, v);
        }
    }

    /// Appends all of `other`'s parameters after this builder's.
    pub(crate) fn push_all(&mut self, other: QueryBuilder) {
        self.params.extend(other.params);
    }

    /// Renders the query string without the leading `?`.
    ///
    /// Returns an empty string when no parameters were added.
    pub(crate) fn build(&self) -> String {
        self.params
            .iter()
            .map(|(k, v)| {
                let mut s = percent_encode(k);
                s.push('=');
                s.push_str(&percent_encode(v));
                s
            })
            .collect::<Vec<_>>()
            .join("&")
    }
}

/// Percent-encodes a string per RFC 3986, leaving unreserved characters
/// (`A-Za-z0-9-._~`) untouched.
fn percent_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(*byte as char)
            }
            _ => {
                out.push('%');
                out.push(HEX[(byte >> 4) as usize] as char);
                out.push(HEX[(byte & 0xf) as usize] as char);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_insertion_order() {
        let mut q = QueryBuilder::new();
        q.push("clientId", "c");
        q.push("timestamp", "1");
        q.push("userId", "u");
        q.push("userSecret", "s");
        assert_eq!(q.build(), "clientId=c&timestamp=1&userId=u&userSecret=s");
    }

    #[test]
    fn percent_encodes_values() {
        let mut q = QueryBuilder::new();
        q.push("q", "a b&c=d");
        assert_eq!(q.build(), "q=a%20b%26c%3Dd");
    }

    #[test]
    fn empty_builder_renders_empty_string() {
        assert_eq!(QueryBuilder::new().build(), "");
    }
}