//! End to end: you say it, and Pico does it, with the real `pico-hub` binary and a stand-in for the
//! `claude` command (`scripts/acting-claude`) speaking its protocol. Everything it touches is in a
//! home folder made for the test.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_client::Client;
use pico_protocol::{Answer, Card, Handling, ProblemCode, TaskState, View};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const STAND_IN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/acting-claude");

/// A hub running over a home folder of its own.
struct Running {
    child: Child,
    client: Client,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Start the hub at home in `home`, `claude` its command for agents.
fn start(home: &Path, claude: &str) -> Running {
    let dir = home.join("data");
    let _ = std::fs::remove_file(dir.join("hub.json"));
    let child = Command::new(env!("CARGO_BIN_EXE_pico-hub"))
        .args(["serve", "--dir", dir.to_str().unwrap(), "--port", "0"])
        .env("PICO_CLAUDE", claude)
        .env("PICO_WORK", home.join("work"))
        .env("PICO_HOLD_MS", "50")
        .env("HOME", home)
        .env("SHELL", "/bin/sh")
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // Owned from here, so it's stopped even if the test fails.
    let mut running = Running { child, client: Client::new("http://127.0.0.1:0", "") };
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(client) = Client::from_dir(&dir)
            && client.health().is_ok()
        {
            running.client = client;
            return running;
        }
        assert!(Instant::now() < deadline, "the hub didn't start");
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Running {
    fn until(&self, what: &str, done: impl Fn(&View) -> bool) -> View {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let view = self.client.view().unwrap();
            if done(&view) {
                return view;
            }
            assert!(Instant::now() < deadline, "not {what}: {view:#?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn task_is(&self, state: TaskState) -> View {
        self.until(&format!("{state:?}"), |v| v.tasks.first().is_some_and(|t| t.state == state))
    }

    fn choose(&self, card: &Card, label: &str) {
        let option = card.content.options.iter().find(|o| &*o.label == label).unwrap_or_else(|| panic!("{card:#?}"));
        self.client.answer(&card.key, &Answer::Chose { option: option.id.clone() }).unwrap();
    }

    fn failure(&self) -> ProblemCode {
        let failed = |v: &View| matches!(v.requests[0].handling, Some(Handling::Failed { .. }));
        match self.until("failed", failed).requests.remove(0).handling {
            Some(Handling::Failed { why }) => why.code,
            other => panic!("{other:?}"),
        }
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A home folder with a git repository in it, `code/shop`.
fn home() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let repo = home.join("code/shop");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("main.rs"), "fn main() {}\n").unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Test"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    (tmp, home, repo)
}

#[test]
fn said_in_a_project_it_s_done_on_a_branch_of_its_own_and_shown_with_its_proof() {
    let (_tmp, home, repo) = home();
    let hub = start(&home, STAND_IN);
    hub.client.say("make the page in shop").unwrap();
    let view = hub.task_is(TaskState::Done);
    let card = &view.cards[0];
    assert_eq!((&*card.content.title, card.content.summary.as_deref()), ("Make the page in shop", Some("It's done")));
    let shown = serde_json::to_string(&card.content.blocks).unwrap();
    let branch = format!("pico/{}-make-the-page-in-shop", view.tasks[0].key);
    assert!(shown.contains("cargo test: 12 passed") && shown.contains(&format!("{branch} (1 commit)")), "{shown}");
    assert_eq!(git(&repo, &["log", "--format=%s", &branch]), "Make it\nfirst");
    assert_eq!(
        (git(&repo, &["status", "--porcelain"]), git(&repo, &["log", "--format=%s"])),
        (String::new(), "first".into())
    );
}

#[test]
fn killed_with_a_question_up_and_started_again_the_answer_still_lands() {
    let (_tmp, home, _) = home();
    let hub = start(&home, STAND_IN);
    hub.client.say("choose a way").unwrap();
    let before = hub.task_is(TaskState::Asking);
    drop(hub);
    let hub = start(&home, STAND_IN);
    assert_eq!(hub.client.view().unwrap(), before);
    hub.choose(&before.cards[0], "The right way");
    let after = hub.until("done", |v| v.tasks[0].state == TaskState::Done && !v.cards.is_empty());
    assert_eq!(after.cards[0].content.summary.as_deref(), Some("Went the right way"));
}

#[test]
fn a_command_is_run_only_with_your_yes() {
    let (_tmp, home, _) = home();
    let hub = start(&home, STAND_IN);
    for (label, summary) in [("Allow", "The tests pass"), ("Don't allow", "Left the tests alone")] {
        hub.client.say("run the tests").unwrap();
        let asks = hub.until("asked", |v| v.cards.first().is_some_and(|c| &*c.content.title == "Run cargo test"));
        hub.choose(&asks.cards[0], label);
        hub.until("done", |v| v.cards.first().is_some_and(|c| c.content.summary.as_deref() == Some(summary)));
    }
}

#[test]
fn stopped_work_ends_and_so_does_a_hub_with_work_going() {
    let (_tmp, home, _) = home();
    let mut hub = start(&home, STAND_IN);
    hub.client.say("slow work").unwrap();
    let going = hub.task_is(TaskState::Working);
    let stopped = hub.client.stop_task(&going.tasks[0].key).unwrap();
    assert_eq!(stopped.state, TaskState::Stopped);
    let again = hub.client.stop_task(&stopped.key).unwrap_err().to_string();
    assert!(again.contains("is over"), "{again}");

    hub.client.say("slow work again").unwrap();
    hub.task_is(TaskState::Working);
    hub.client.stop().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while hub.child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "the hub didn't exit");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn why_nothing_was_done_is_said_as_a_code_and_can_be_tried_again() {
    let (_tmp, home, _) = home();
    let hub = start(&home, STAND_IN);
    let said = hub.client.say("usage").unwrap();
    assert_eq!(hub.failure(), ProblemCode::OutOfUsage);
    assert_eq!(hub.client.retry(&said.key).unwrap().handling, Some(Handling::Waiting));
    assert_eq!(hub.failure(), ProblemCode::OutOfUsage);
    hub.client.say("sign me in").unwrap();
    assert_eq!(hub.failure(), ProblemCode::SignedOut);
    drop(hub);
    let hub = start(&home, "/nowhere/claude");
    hub.client.say("hello").unwrap();
    assert_eq!(hub.failure(), ProblemCode::NoAgent);
}

#[test]
fn work_that_broke_is_tried_again_at_a_press() {
    let (_tmp, home, _) = home();
    let hub = start(&home, STAND_IN);
    hub.client.say("break it").unwrap();
    let broke = hub.task_is(TaskState::Failed);
    assert!(serde_json::to_string(&broke.cards[0]).unwrap().contains("something broke"));
    hub.choose(&broke.cards[0], "Try again");
    hub.task_is(TaskState::Done);
}
