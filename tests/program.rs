//! The program a release ships, run as locallibrary runs it: the plugin protocol over its stdin and
//! stdout, until stdin closes.

use std::io::{PipeReader, PipeWriter};
use std::process::Command;

use loclib_plugin::test_util::FakeHost;
use loclib_plugin::{LibraryPage, method};
use serde_json::json;

/// Runs the program with `input` as its stdin and `output` as its stdout, and checks it exits
/// cleanly once its stdin closes.
fn program(input: PipeReader, output: PipeWriter) {
    let status = Command::new(env!("CARGO_BIN_EXE_locallibrary-plugin-ipod"))
        .stdin(input)
        .stdout(output)
        .status()
        .expect("the program runs");
    assert!(status.success(), "{status}");
}

/// It answers `hello` and `describe` as its manifest says (as `locallibrary plugin try` checks),
/// serves the `itunesdb` source, and stops when locallibrary closes its input.
#[test]
fn the_program_serves_the_plugin() {
    let host = FakeHost::start(locallibrary_plugin_ipod::MANIFEST, program);
    let dir = tempfile::tempdir().unwrap();
    let req = json!({ "source": "itunesdb", "options": {}, "roots": [dir.path()] });
    let err = host.request::<LibraryPage>(method::READ_LIBRARY, &req).unwrap_err();
    assert!(err.message.contains("no iPod_Control/iTunes/iTunesDB in or above the folders chosen"), "{err:?}");
    host.stop();
}
