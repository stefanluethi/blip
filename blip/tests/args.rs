//! The options of native blip that are refused before the window opens.

use blip_kit::store::session::Session;
use blip_kit::workbench::presets::Presets;
use std::process::Command;

#[test]
fn bad_options_are_told_before_the_window() {
    // verifies REQ_APP_ARGS_ERRORS
    let dir = std::env::temp_dir();
    let presets_file = dir.join(format!("blip-args-{}.json", std::process::id()));
    let recording_file = dir.join(format!("blip-args-{}.blip", std::process::id()));
    std::fs::write(&presets_file, Presets::default().export(&[0])).unwrap();
    let mut session = Session::recording_from_start();
    session.inbox("a", 0.0).sample(0, "x", 1.0);
    std::fs::write(&recording_file, session.recorder.to_file()).unwrap();
    let (presets_file, recording_file) = (
        presets_file.to_str().unwrap(),
        recording_file.to_str().unwrap(),
    );
    for (args, words) in [
        (vec!["--size"], "unknown option"),
        (vec!["--layout"], "needs a file"),
        (vec!["--recording", "/nonexistent/x.blip"], "cannot read"),
        (vec!["--recording", presets_file], "not a blip recording"),
        (vec!["--layout", recording_file], "no blip presets file"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_blip"))
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains(words), "{args:?}: {stderr}");
    }
    std::fs::remove_file(presets_file).unwrap();
    std::fs::remove_file(recording_file).unwrap();
}
