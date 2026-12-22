use hegel::TestCase;
use hegel::generators as gs;

use super::header_len;

#[test]
fn a_short_header_has_no_length() {
    assert_eq!(header_len(b"mhbd\x68\0\0"), None);
}

/// A header cut anywhere reads back the length it encodes once all four bytes are there, and
/// nothing before.
#[hegel::test]
fn prop_header_len_reads_the_length(tc: TestCase) {
    let len = tc.draw(gs::integers::<u32>());
    let rest = tc.draw(gs::vecs(gs::integers::<u8>()).max_size(8));
    let chunk = [b"mhbd".as_slice(), &len.to_le_bytes(), &rest].concat();
    let cut = tc.draw(gs::integers::<usize>().max_value(chunk.len()));
    assert_eq!(header_len(&chunk[..cut]), (cut >= 8).then_some(len));
}
