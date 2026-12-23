//! The iTunesDB reader on any bytes: it reads them or refuses them, and never panics, reads past
//! the end or sizes anything from a length it hasn't checked.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = locallibrary_plugin_ipod::itunesdb::read(data);
});
