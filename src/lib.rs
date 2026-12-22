//! A placeholder that exercises CI's Rust jobs until the plugin moves here.

#[cfg(test)]
mod tests;

/// The length in an iTunesDB chunk's header: the four bytes after its tag, little-endian.
///
/// ```
/// assert_eq!(locallibrary_plugin_ipod::header_len(b"mhbd\x68\0\0\0"), Some(0x68));
/// ```
pub fn header_len(chunk: &[u8]) -> Option<u32> {
    chunk.get(4..8)?.try_into().ok().map(u32::from_le_bytes)
}
