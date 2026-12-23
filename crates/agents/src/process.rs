//! An agent's program running in the background: lines in, lines out, and the whole tree of
//! processes it starts ended as one.

use crate::{AgentError, Event, Events, TurnUsage};
use std::path::Path;
use std::process::{Output, Stdio};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, Command};
use tokio::sync::{Notify, mpsc};

/// Events buffered before the reader stops reading the agent's output (backpressure).
const EVENT_BUFFER: usize = 256;
/// How long a stopped agent gets to exit before it's killed.
const STOP_GRACE: Duration = Duration::from_secs(3);
/// How long a program gets to answer a question about its account.
const ANSWER: Duration = Duration::from_secs(20);
/// How much of the agent's stderr to keep for error reports.
const STDERR_TAIL: usize = 4096;

/// Makes [`Event`]s of what an agent's program writes.
pub(crate) trait Reads: Send + 'static {
    /// One line of its output. `Err` when nobody reads the events any more.
    fn line(&mut self, line: &str) -> impl Future<Output = Result<(), AgentError>> + Send;

    /// What the turn under way has used, for when the program ends before the turn does.
    fn unfinished(&mut self) -> Option<TurnUsage>;
}

/// A running program. Dropping it ends it.
pub(crate) struct Process {
    stdin: mpsc::Sender<String>,
    stop: Arc<Notify>,
}

impl Process {
    /// Start `command`, its output read by what `reader` makes of the way to its stdin and the
    /// events' channel.
    pub(crate) fn start<R: Reads>(
        mut command: Command,
        reader: impl FnOnce(mpsc::Sender<String>, mpsc::Sender<Event>) -> R,
    ) -> Result<(Process, Events), AgentError> {
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
        #[cfg(unix)]
        command.process_group(0); // its own group, so stopping ends the whole tree

        let program = command.as_std().get_program().to_os_string();
        let failed = |source| spawn_error(Path::new(&program), source);
        let mut child = command.spawn().map_err(failed)?;
        let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(failed(std::io::Error::other("stdio was not piped")));
        };
        let (stdin_tx, stdin_rx) = mpsc::channel(64);
        tokio::spawn(write_lines(stdin, stdin_rx));
        let stderr = tokio::spawn(tail(stderr));

        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let stop = Arc::new(Notify::new());
        let stopped = Arc::clone(&stop);
        let mut reader = reader(stdin_tx.clone(), events_tx.clone());
        // Owns the child, so it can end it on `stop` or when nobody listens any more.
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            loop {
                tokio::select! {
                    line = lines.next_line() => match line {
                        Ok(Some(line)) if line.trim().is_empty() => {}
                        Ok(Some(line)) => {
                            if reader.line(&line).await.is_err() {
                                terminate(&mut child).await;
                                break;
                            }
                        }
                        _ => break,
                    },
                    () = stopped.notified() => {
                        terminate(&mut child).await;
                        break;
                    }
                }
            }
            let code = child.wait().await.ok().and_then(|s| s.code());
            // Something it started may hold stderr open: that mustn't hold up the end.
            let stderr_tail = tokio::time::timeout(STOP_GRACE, stderr).await.ok().and_then(Result::ok);
            let unfinished = reader.unfinished();
            let exited = Event::Exited { code, stderr_tail: stderr_tail.unwrap_or_default(), unfinished };
            let _ = events_tx.send(exited).await;
        });
        Ok((Process { stdin: stdin_tx, stop }, events_rx))
    }

    pub(crate) async fn send(&self, line: String) -> Result<(), AgentError> {
        self.stdin.send(line).await.map_err(|_| AgentError::Closed)
    }

    pub(crate) fn stop(&self) {
        self.stop.notify_one();
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Run a program that answers at once, to its end: a question about the account, nothing more.
pub(crate) async fn output(mut command: Command) -> Result<Output, AgentError> {
    command.stdin(Stdio::null()).kill_on_drop(true);
    let program = command.as_std().get_program().to_os_string();
    match tokio::time::timeout(ANSWER, command.output()).await {
        Ok(out) => out.map_err(|source| spawn_error(Path::new(&program), source)),
        Err(_) => Err(AgentError::Unavailable(format!("{} didn't answer", program.display()))),
    }
}

/// Run a program that wants a terminal to its end, on one nobody sees: signing in, which happens
/// in the browser the program opens. Dropping this ends it.
pub(crate) async fn in_terminal(command: &Command) -> Result<(), AgentError> {
    let wanted = command.as_std();
    // macOS's own way to a terminal: what runs in it, and what it shows is kept nowhere.
    let mut script = Command::new("/usr/bin/script");
    script.args(["-q", "/dev/null"]).arg(wanted.get_program()).args(wanted.get_args());
    for (name, value) in wanted.get_envs() {
        match value {
            Some(value) => script.env(name, value),
            None => script.env_remove(name),
        };
    }
    script.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
    let program = Path::new(wanted.get_program());
    let mut child = script.spawn().map_err(|source| spawn_error(program, source))?;
    // Kept open: at the end of its input, the program would take it that nobody is there.
    let _stdin = child.stdin.take();
    let status = child.wait().await.map_err(|source| spawn_error(program, source))?;
    if status.success() { Ok(()) } else { Err(AgentError::Unavailable("signing in didn't finish".into())) }
}

pub(crate) fn spawn_error(program: &Path, source: std::io::Error) -> AgentError {
    AgentError::Spawn { program: program.display().to_string(), source }
}

async fn write_lines(mut stdin: ChildStdin, mut lines: mpsc::Receiver<String>) {
    while let Some(line) = lines.recv().await {
        let write = async {
            stdin.write_all(line.as_bytes()).await?;
            stdin.write_all(b"\n").await?;
            stdin.flush().await
        };
        if write.await.is_err() {
            break;
        }
    }
}

/// The end of what a program writes to stderr, decoded once at the end so characters aren't split.
async fn tail(mut stderr: ChildStderr) -> String {
    let mut tail = Vec::new();
    let mut buf = [0u8; 4096];
    while let Ok(n) = stderr.read(&mut buf).await {
        if n == 0 {
            break;
        }
        tail.extend_from_slice(&buf[..n]);
        if tail.len() > 2 * STDERR_TAIL {
            tail.drain(..tail.len() - STDERR_TAIL);
        }
    }
    String::from_utf8_lossy(&tail).into_owned()
}

/// End the agent and every process it started: SIGTERM to its process group, then SIGKILL
/// after a grace period.
async fn terminate(child: &mut Child) {
    #[cfg(unix)]
    if let Some(pgid) = child.id().and_then(|pid| i32::try_from(pid).ok()).and_then(rustix::process::Pid::from_raw) {
        let _ = rustix::process::kill_process_group(pgid, rustix::process::Signal::TERM);
        if tokio::time::timeout(STOP_GRACE, child.wait()).await.is_ok() {
            return;
        }
        let _ = rustix::process::kill_process_group(pgid, rustix::process::Signal::KILL);
    }
    let _ = child.start_kill();
}
