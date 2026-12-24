//! The program a release ships, run as locallibrary runs it: the plugin protocol over its stdin and
//! stdout, until stdin closes.

use std::io::{PipeReader, PipeWriter};
use std::process::Command;

use hegel::TestCase;
use hegel::generators as gs;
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

/// Whatever the iPod's database holds, or with none, the program answers as the plugin's `serve`
/// does in the test's own process: it's the plugin, and nothing else, over stdin and stdout.
#[hegel::test(test_cases = 10)]
fn prop_the_program_answers_as_the_plugin_does(tc: TestCase) {
    let dir = tempfile::tempdir().unwrap();
    if tc.draw(gs::booleans()) {
        std::fs::create_dir_all(dir.path().join("iPod_Control/iTunes")).unwrap();
        std::fs::write(dir.path().join("iPod_Control/iTunes/iTunesDB"), tc.draw(gs::binary().max_size(64))).unwrap();
    }
    let req = json!({ "source": "itunesdb", "options": {}, "roots": [dir.path()] });
    let answer = |host: FakeHost| {
        let answered = host.request::<LibraryPage>(method::READ_LIBRARY, &req);
        host.stop();
        answered
    };
    let manifest = locallibrary_plugin_ipod::MANIFEST;
    let served = answer(FakeHost::start(manifest, locallibrary_plugin_ipod::serve));
    assert_eq!(answer(FakeHost::start(manifest, program)), served);
}
