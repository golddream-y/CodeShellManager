//! An add-on's "done" retires when the person looks at the session, and the unchanged screen is
//! not read (and judged "done") again; a screen that was drawn anew is judged afresh. Its own test
//! binary: the read counter is process-wide.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::time::Duration;

use common::{H, test_app};
use serde_json::json;

const DEMO: &str = r#"
[addon]
id = "demo"
name = "Demo pack"
version = "0.1.0"
description = "A demo pack"
api = 1
kind = "pack"

[[profile]]
name = "agent"
argv = ["demo-agent"]
status = [
  { match = '(?i)allow\?', status = "needs_you_approval" },
  { match = '(?i)worked for \d+[hms]', status = "done" },
  { match = '(?i)\? for shortcuts', status = "idle" },
]
"#;

/// The screen a finished turn leaves: the turn-metrics line above, the idle footer below.
fn finished_turn(seconds: &str) -> Vec<u8> {
    format!("\x1b[2J\x1b[H✔ Worked for {seconds}\r\n\r\n› \r\n  ? for shortcuts\r\n").into_bytes()
}

#[test]
fn an_add_on_done_retires_when_looked_at_and_a_new_screen_judges_it_again() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("addons").join("demo");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("addon.toml"), DEMO).unwrap();
    let state = dir.path().join("state.json");
    let folder = dir.path().join("work");
    std::fs::create_dir_all(&folder).unwrap();
    let h = H::start(test_app(), move |o| {
        o.save_path = Some(state);
        o.restore_on_start = false;
    });
    h.wait_until("the add-on", |s| s.addons.len() == 1);
    let demo = h.ok("addon_list", json!({})).data["addons"][0].clone();
    h.ok("addon_enable", json!({"id": "demo", "version": demo["version"], "digest": demo["digest"]}));
    let id = h.ok("session_new", json!({"folder": folder.display().to_string(), "profile": "demo.agent", "focus": false})).data["id"]
        .as_str()
        .unwrap()
        .to_owned();
    h.wait_status(&id, csm_engine::Status::Idle);
    let pty = h.pty_of(&id);

    // A finished turn reads as "done", the idle footer below notwithstanding.
    pty.emit(&finished_turn("12s"));
    h.wait_status(&id, csm_engine::Status::DoneUnseen);

    // Looking at it retires the result ...
    h.ok("session_focus", json!({"session_id": id}));
    h.wait_status(&id, csm_engine::Status::Idle);

    // ... and the unchanged screen is not read again, so it cannot come back by itself.
    std::thread::sleep(Duration::from_millis(1200));
    let before = csm_engine::addons::screen_reads();
    std::thread::sleep(Duration::from_millis(2200));
    let reads = csm_engine::addons::screen_reads() - before;
    eprintln!("screen reads in 2.2 s after acknowledging: {reads}");
    assert_eq!(reads, 0, "the acknowledged screen was read again");
    assert_eq!(h.engine.view().session(&id).unwrap().status, csm_engine::Status::Idle);

    // The same text read again (a redraw that leaves it unchanged) is the screen that was seen:
    // still no "done".
    pty.emit(&finished_turn("12s"));
    std::thread::sleep(Duration::from_millis(1600));
    assert!(csm_engine::addons::screen_reads() > before, "the redrawn screen was not read");
    assert_eq!(h.engine.view().session(&id).unwrap().status, csm_engine::Status::Idle);

    // A screen drawn anew is judged afresh: the next turn's end is "done" again.
    pty.emit(&finished_turn("3s"));
    h.wait_status(&id, csm_engine::Status::DoneUnseen);
}
