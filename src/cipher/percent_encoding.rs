//! Percent-encoding.

/// Percent-encodes `data`, leaving unreserved ASCII bytes as they are.
pub fn encode(_data: &[u8]) -> String {
    todo!()
}

/// Decodes percent-encoded text into bytes. Returns `None` on a malformed escape.
pub fn decode(_text: &str) -> Option<Vec<u8>> {
    todo!()
}
