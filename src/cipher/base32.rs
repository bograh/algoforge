//! Base32 encoding as specified by RFC 4648.

/// Encodes bytes with the RFC 4648 alphabet (`A-Z`, `2-7`) and `=` padding.
pub fn encode(_data: &[u8]) -> String {
    todo!()
}

/// Decodes padded Base32. Returns `None` for invalid input.
pub fn decode(_text: &str) -> Option<Vec<u8>> {
    todo!()
}
