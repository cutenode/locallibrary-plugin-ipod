#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|chunk: &[u8]| {
    let _ = locallibrary_plugin_ipod::header_len(chunk);
});
