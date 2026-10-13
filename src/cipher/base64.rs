//! Base64 encoding as specified by RFC 4648.

/// Encodes bytes using the standard alphabet with `=` padding.
pub fn encode(_data: &[u8]) -> String {
    todo!()
}

/// Decodes standard padded Base64. Returns `None` for invalid input.
pub fn decode(_text: &str) -> Option<Vec<u8>> {
    todo!()
}
