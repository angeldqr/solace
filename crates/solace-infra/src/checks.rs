//! Runs a project's checks (tests, lint, typecheck) in a task's worktree before it counts as done.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

/// How much of a failing check's output is kept: its end, where the errors are.
const TAIL: usize = 4000;
/// How long the output is still read once the check has ended.
const DRAIN_WITHIN: Duration = Duration::from_secs(5);

pub struct Outcome {
    pub ok: bool,
    /// The end of stdout and stderr together.
    pub output: String,
}

/// Runs `command` through the platform shell in `dir`, killing it (and its children) after
/// `timeout`. `env` adds variables, such as a shared CARGO_TARGET_DIR.
pub fn run(dir: &Path, command: &str, env: &[(&str, String)], timeout: Duration) -> Outcome {
    let mut cmd = shell(command);
    cmd.current_dir(dir)
        .envs(env.iter().map(|(k, v)| (*k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            return Outcome {
                ok: false,
                output: format!("could not run {command}: {err}"),
            };
        }
    };
    let buf = Arc::new(Mutex::new(Vec::new()));
    let (drained, drain) = mpsc::channel::<()>();
    let readers: Vec<_> = [
        child
            .stdout
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
        child
            .stderr
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .flatten()
    .map(|mut stream| {
        let (buf, drained) = (Arc::clone(&buf), drained.clone());
        thread::spawn(move || {
            let mut chunk = [0u8; 8192];
            while let Ok(n) = stream.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                buf.lock().unwrap().extend_from_slice(&chunk[..n]);
            }
            let _ = drained.send(());
        })
    })
    .collect();
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(200)),
            _ => {
                kill_tree(&mut child);
                break None;
            }
        }
    };
    // A process the check left running (a server started with &) can hold the pipes open for
    // good: its output is not waited for, and its reader thread is left to end with it.
    let until = Instant::now() + DRAIN_WITHIN;
    for _ in &readers {
        if drain
            .recv_timeout(until.saturating_duration_since(Instant::now()))
            .is_err()
        {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buf.lock().unwrap()).into_owned();
    let mut output = tail(&text);
    if status.is_none() {
        output.push_str(&format!("\n(stopped after {} s)", timeout.as_secs()));
    }
    Outcome {
        ok: status.is_some_and(|s| s.success()),
        output,
    }
}

fn tail(text: &str) -> String {
    let start = text.len().saturating_sub(TAIL);
    let start = (start..=text.len())
        .find(|i| text.is_char_boundary(*i))
        .unwrap_or(0);
    text[start..].trim().to_string()
}

#[cfg(windows)]
fn shell(command: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd.exe");
    // As typed: Rust's own quoting would escape quotes inside the command, which cmd can't read.
    cmd.arg("/C").raw_arg(command).creation_flags(0x0800_0000);
    cmd
}

#[cfg(not(windows))]
fn shell(command: &str) -> Command {
    use std::os::unix::process::CommandExt;
    let mut cmd = Command::new("sh");
    // Its own process group, so a timeout can stop what sh started too.
    cmd.args(["-c", command]).process_group(0);
    cmd
}

fn kill_tree(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .creation_flags(0x0800_0000)
            .output();
    }
    #[cfg(unix)]
    // SAFETY: kill(2) on the group this child leads; no memory is touched.
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_success_failure_and_timeouts() {
        let dir = std::env::temp_dir();
        let ok = run(&dir, "echo hello", &[], Duration::from_secs(20));
        assert!(ok.ok && ok.output.contains("hello"), "{}", ok.output);
        let bad = run(&dir, "echo boom && exit 3", &[], Duration::from_secs(20));
        assert!(!bad.ok && bad.output.contains("boom"));
        let slow = if cfg!(windows) {
            "ping -n 30 127.0.0.1"
        } else {
            "sleep 30"
        };
        let started = Instant::now();
        let stopped = run(&dir, slow, &[], Duration::from_secs(1));
        assert!(!stopped.ok && stopped.output.contains("stopped after"));
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "the whole tree is stopped"
        );
    }

    #[test]
    fn a_process_the_check_leaves_running_does_not_hold_it() {
        let dir = std::env::temp_dir();
        let leaves = if cfg!(windows) {
            "start /b ping -n 30 127.0.0.1 >nul & echo done"
        } else {
            "sleep 30 & echo done"
        };
        let started = Instant::now();
        let outcome = run(&dir, leaves, &[], Duration::from_secs(60));
        assert!(
            outcome.ok && outcome.output.contains("done"),
            "{}",
            outcome.output
        );
        assert!(started.elapsed() < Duration::from_secs(15));
    }

    #[test]
    fn tail_keeps_the_end_on_a_char_boundary() {
        let long = "é".repeat(TAIL);
        assert!(tail(&long).len() <= TAIL);
    }
}
