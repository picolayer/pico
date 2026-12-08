//! Work in a git repo runs in a worktree of its own (see `pico_core::worktree`): readied by its
//! project's setup, kept out of your checkout, and tidied away when the work is over.

use pico_agents::PermissionDecision;
use pico_agents::scripted::{Call, Script, Turn};
use pico_core::model::{ToolCall, tools};
use pico_core::testkit::*;
use pico_protocol::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A repo, `app`, with one commit on `main` and a `.env` git doesn't have; and a world whose
/// worktrees go beside it.
async fn world() -> (World, tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("app");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Test"]);
    std::fs::write(repo.join("README.md"), "app").unwrap();
    std::fs::write(repo.join(".gitignore"), ".env\nready.txt\n").unwrap();
    std::fs::write(repo.join(".env"), "KEY=1").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    let mut cfg = test_config();
    cfg.worker.worktree_dir = Some(tmp.path().join("worktrees"));
    (World::with_config(cfg).await, tmp, repo)
}

/// Settle until `done` holds: making a worktree and running its setup take real time.
async fn until(w: &mut World, mut done: impl AsyncFnMut(&World) -> bool) {
    for _ in 0..300 {
        w.settle().await;
        if done(w).await {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("never happened: {}", w.brief_text().await);
}

fn started_in(w: &World) -> Vec<String> {
    w.agents
        .calls()
        .into_iter()
        .filter_map(|c| match c {
            Call::Start { cwd, .. } => Some(cwd),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn work_runs_in_its_own_worktree_readied_by_the_projects_setup() {
    let (mut w, _tmp, repo) = world().await;
    let setup = ProjectSetup {
        project: "app".into(),
        worktrees: true,
        copy: vec![".env".into()],
        script: "echo \"$PICO_BRANCH\" > ready.txt".into(),
        landing: Landing::Auto,
    };
    pico_core::worktree::save_setups(&w.store, &[setup]).await.unwrap();
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed it", Some("cargo test: ok"))))));
    w.model.will(vec![start_worker("Fix the readme", &repo.display().to_string(), "Fix it")]);
    w.say("fix the app's readme").await;
    until(&mut w, async |w| w.task(1).await.status == TaskStatus::Done).await;

    let wt = w.task(1).await.worktree.expect("a worktree");
    assert_eq!((wt.branch.as_str(), wt.base.as_str()), ("pico/t1-fix-the-readme", "main"));
    assert_eq!(started_in(&w), std::slice::from_ref(&wt.dir));
    let path = Path::new(&wt.path);
    assert_eq!(std::fs::read_to_string(path.join(".env")).unwrap(), "KEY=1", "copied from your checkout");
    assert_eq!(std::fs::read_to_string(path.join("ready.txt")).unwrap(), "pico/t1-fix-the-readme\n");
    assert_eq!(git(path, &["rev-parse", "--abbrev-ref", "HEAD"]), "pico/t1-fix-the-readme");
    assert_eq!(git(&repo, &["rev-parse", "--abbrev-ref", "HEAD"]), "main", "your checkout stays as it was");
    // The worker is told, and knows where it is.
    let Some(Call::Start { system, env, .. }) = w.agents.calls().into_iter().next() else { panic!() };
    assert!(system.unwrap().contains("You work in your own git worktree"));
    assert!(env.contains(&("PICO_BRANCH".into(), "pico/t1-fix-the-readme".into())));

    // Nothing was committed and the work is over: within the hour, the worktree goes, and its
    // branch with it.
    w.advance_minutes(61).await;
    assert!(!path.exists());
    assert!(git(&repo, &["branch", "--list", "pico/*"]).is_empty());
}

#[tokio::test]
async fn a_worker_in_a_worktree_may_not_change_your_checkout() {
    let (mut w, _tmp, repo) = world().await;
    let mine = repo.join("README.md").display().to_string();
    let refused = Turn::default().end(report(Report::blocked("Couldn't edit", "refused")));
    w.agents.push(
        Script::new().turn(|t| {
            t.permission_or("Edit", json!({"file_path": mine}), refused).end(report(Report::done("x", None)))
        }),
    );
    w.core.access().set(api::Access::Full);
    w.model.will(vec![start_worker("Edit the readme", &repo.display().to_string(), "Edit it")]);
    w.say("edit the readme").await;
    until(&mut w, async |w| w.task(1).await.status == TaskStatus::Blocked).await;
    let denied = w.agents.calls().into_iter().find_map(|c| match c {
        Call::Permission { decision: PermissionDecision::Deny { message }, .. } => Some(message),
        _ => None,
    });
    assert!(denied.expect("refused, even with full access").contains("own worktree"));
    assert!(w.log_kinds().await.contains(&"outside_worktree".to_string()));
    assert!(w.open_decisions().await.is_empty(), "not asked about");
}

#[tokio::test]
async fn work_can_run_in_your_checkout_and_a_project_can_turn_worktrees_off() {
    let (mut w, _tmp, repo) = world().await;
    let at = repo.display().to_string();
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Committed", Some("git log: ok"))))));
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Ran it", Some("ok"))))));
    let yours = json!({"title": "Commit what I have", "repo": at, "instructions": "Commit", "checkout": "yours"});
    w.model.will(vec![ToolCall::new(tools::START_WORKER, yours)]);
    w.say("commit what I have").await;
    // The project says no worktrees, as the lead set it when you asked.
    let off = json!({"project": "app", "worktrees": false});
    w.model.will(vec![ToolCall::new(tools::SET_PROJECT_SETUP, off)]);
    w.say("no worktrees for app").await;
    w.model.will(vec![start_worker("Run it", &at, "Run")]);
    w.say("run the app").await;
    until(&mut w, async |w| w.task(2).await.status == TaskStatus::Done).await;
    assert_eq!(started_in(&w), [at.clone(), at]);
    assert!(w.task(1).await.worktree.is_none() && w.task(2).await.worktree.is_none());
    let setups = pico_core::worktree::setups(&w.store).await.unwrap();
    assert!(!setups[0].worktrees);
}

#[tokio::test]
async fn work_outside_a_git_repo_runs_where_it_is() {
    let (mut w, tmp, _repo) = world().await;
    let plain = tmp.path().join("notes");
    std::fs::create_dir_all(&plain).unwrap();
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Wrote it", None)))));
    w.model.will(vec![start_worker("Write notes", &plain.display().to_string(), "Write")]);
    w.say("write notes").await;
    until(&mut w, async |w| !w.task(1).await.status.is_open()).await;
    assert_eq!(started_in(&w), [plain.display().to_string()]);
}

#[tokio::test]
async fn a_follow_up_carries_on_in_the_finished_tasks_worktree_and_it_stays_while_it_runs() {
    let (mut w, _tmp, repo) = world().await;
    let mut done = Report::done("Fixed it", Some("ok"));
    done.next = vec![serde_json::from_value(json!({"label": "Push the branch", "instructions": "Push it"})).unwrap()];
    w.agents.push(Script::new().turn(|t| t.end(report(done))));
    w.model.will(vec![start_worker("Fix the readme", &repo.display().to_string(), "Fix it")]);
    w.say("fix the readme").await;
    until(&mut w, async |w| w.task(1).await.status == TaskStatus::Done).await;
    let first = w.task(1).await.worktree.unwrap();

    // A follow-up from its card, still going when the tidy comes round.
    let card = w.brief().await.cards.into_iter().find(|c| c.task_id == Some(TaskId(1))).expect("its card");
    w.agents.push(Script::new().turn(|t| t.text("working")));
    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    until(&mut w, async |w| w.store.tasks().await.unwrap().len() == 2).await;
    assert_eq!(w.task(2).await.worktree.as_ref(), Some(&first), "the same worktree");
    w.advance_minutes(61).await;
    assert!(Path::new(&first.path).exists(), "kept while the follow-up runs");
}

/// Work in `app` whose setup commits a file (as a worker would), landing as `landing`.
async fn committed_work(w: &mut World, repo: &Path, landing: Landing, file: &str) {
    let setup = ProjectSetup {
        project: "app".into(),
        worktrees: true,
        copy: vec![],
        script: format!("echo work > {file} && git add {file} && git commit -qm 'add {file}'"),
        landing,
    };
    pico_core::worktree::save_setups(&w.store, &[setup]).await.unwrap();
    w.model.will(vec![start_worker("Add it", &repo.display().to_string(), "Add it")]);
    w.say("add it").await;
    until(w, async |w| w.task(1).await.status == TaskStatus::Done).await;
}

fn task_card(b: &Brief) -> Card {
    b.cards.iter().find(|c| c.task_id == Some(TaskId(1))).cloned().expect("the task's card")
}

#[tokio::test]
async fn done_work_lands_by_merging_into_main_from_its_card() {
    let (mut w, _tmp, repo) = world().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Added it", Some("ok"))))));
    committed_work(&mut w, &repo, Landing::Merge, "new.txt").await;
    let card = task_card(&w.brief().await);
    let branch = card.facts.iter().find(|f| f.label == "branch").expect("its branch");
    assert_eq!(branch.value, "pico/t1-add-it · 1 commit ahead of main");
    assert_eq!(card.actions[0].label, "Merge into main");
    // The worker was told not to push.
    let Some(Call::Start { system, .. }) = w.agents.calls().into_iter().next() else { panic!() };
    assert!(system.unwrap().contains("Don't push it"));

    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;
    let said = w.messages().await.join("\n");
    assert!(said.contains("Merged t1 into main as "), "{said}");
    assert!(repo.join("new.txt").exists(), "your checkout is on main");
    assert!(git(&repo, &["branch", "--list", "pico/*"]).is_empty());
    assert!(!w.brief().await.cards.iter().any(|c| c.id == card.id), "the card is done");
}

#[tokio::test]
async fn a_conflict_goes_back_to_the_worker_to_resolve() {
    let (mut w, _tmp, repo) = world().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::done("Changed it", Some("ok")))))
            .turn(|t| t.end(report(Report::done("Resolved it", Some("ok"))))),
    );
    committed_work(&mut w, &repo, Landing::Merge, "README.md").await;
    // Meanwhile you changed the same file on main.
    std::fs::write(repo.join("README.md"), "mine").unwrap();
    git(&repo, &["commit", "-qam", "mine"]);
    let card = task_card(&w.brief().await);
    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    until(&mut w, async |w| w.prompts_to(1).await.len() == 2).await;
    assert!(
        w.messages()
            .await
            .join("\n")
            .contains("t1's branch conflicts with main in README.md: its worker is resolving it.")
    );
    assert!(w.prompts_to(1).await[1].starts_with("Rebase pico/t1-add-it onto main"));
}

#[tokio::test]
async fn work_in_your_checkout_goes_one_at_a_time() {
    let (mut w, _tmp, repo) = world().await;
    let at = repo.display().to_string();
    w.agents.push(Script::new().turn(|t| t.text("working")));
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Ran it", Some("ok"))))));
    let yours = |title: &str| json!({"title": title, "repo": at, "instructions": "Do it", "checkout": "yours"});
    w.model.will(vec![ToolCall::new(tools::START_WORKER, yours("Commit what I have"))]);
    w.say("commit what I have").await;
    w.model.will(vec![ToolCall::new(tools::START_WORKER, yours("Run my dev server"))]);
    w.say("run my dev server").await;
    let second = w.task(2).await;
    assert_eq!(
        (second.status, second.blocker.as_deref()),
        (TaskStatus::Queued, Some("waits for t1 to finish in your checkout"))
    );
    assert!(
        !w.brief().await.cards.iter().any(|c| c.title.contains("usage") || c.title.contains("reserve")),
        "not about usage"
    );

    // The first is over: the second goes.
    let mut first = w.task(1).await;
    w.core.pool().stop(first.id).await;
    first.status = TaskStatus::Stopped;
    w.store.update_task(&first).await.unwrap();
    w.advance_minutes(1).await;
    until(&mut w, async |w| w.task(2).await.status == TaskStatus::Done).await;
    assert_eq!(started_in(&w), [at.clone(), at]);
}

#[tokio::test]
async fn the_lead_can_carry_on_in_a_finished_tasks_worktree() {
    let (mut w, _tmp, repo) = world().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed it", Some("ok"))))));
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Pushed it", Some("ok"))))));
    w.model.will(vec![start_worker("Fix it", &repo.display().to_string(), "Fix it")]);
    w.say("fix it").await;
    until(&mut w, async |w| w.task(1).await.status == TaskStatus::Done).await;
    let again = json!({"title": "Fix the review comments", "instructions": "Fix them", "continue_in": 1});
    w.model.will(vec![ToolCall::new(tools::START_WORKER, again)]);
    w.say("fix the review comments on t1").await;
    until(&mut w, async |w| w.task(2).await.status == TaskStatus::Done).await;
    assert_eq!(w.task(2).await.worktree, w.task(1).await.worktree);
    assert_eq!(w.task(2).await.repo, repo.display().to_string());
}

#[tokio::test]
async fn old_branches_come_up_on_one_card_to_delete() {
    let (mut w, _tmp, repo) = world().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Added it", Some("ok"))))));
    committed_work(&mut w, &repo, Landing::Keep, "new.txt").await;
    assert!(task_card(&w.brief().await).actions.iter().all(|a| a.run.is_none()), "kept: nothing to merge");
    // Weeks later: the worktree went after 7 days, the branch stayed; at 30, the card.
    w.advance_minutes(40 * 24 * 60).await;
    let card = w.brief().await.cards.into_iter().find(|c| c.title == "1 old branch of Pico's").expect("the card");
    assert_eq!(card.facts[0].label, "app pico/t1-add-it");
    assert!(!Path::new(&w.task(1).await.worktree.unwrap().path).exists());
    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;
    assert!(w.messages().await.join("\n").contains("Deleted 1 old branch."));
    assert!(git(&repo, &["branch", "--list", "pico/*"]).is_empty());
}
