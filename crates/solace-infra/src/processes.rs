use std::collections::HashMap;

use solace_core::agents::{self, AgentDef};
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// A cached process table, refreshed on demand, for finding agents under each pane's shell.
pub struct Processes {
    system: System,
    wsl: crate::wsl::Wsl,
    /// Agents inside WSL by pane id, from the last `refresh_wsl`.
    wsl_agents: HashMap<u32, &'static AgentDef>,
}

impl Processes {
    pub fn new() -> Option<Self> {
        System::new().ok().map(|system| Processes {
            system,
            wsl: Default::default(),
            wsl_agents: HashMap::new(),
        })
    }

    pub fn refresh(&mut self) {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet),
        );
    }

    /// Looks inside WSL for panes (`(pane id, shell pid)`) with a WSL session under their shell.
    /// `pipe` is this Solace's SOLACE_PIPE, which tells its panes from any other's.
    pub fn refresh_wsl(&mut self, panes: &[(u32, u32)], pipe: &str) {
        let processes = self.system.processes();
        let mut sessions = Vec::new();
        for (&pid, process) in processes {
            if !process.name().eq_ignore_ascii_case("wsl.exe") {
                continue;
            }
            let Some(distro) = crate::wsl::session(&args(process)) else {
                continue;
            };
            for &(pane, root) in panes {
                let root = Pid::from_u32(root);
                if pid == root || depth_below(processes, pid, root).is_some() {
                    sessions.push((pane, distro.clone()));
                }
            }
        }
        self.wsl_agents = self.wsl.agents(&sessions, pipe);
    }

    /// The known agent closest to `root` (the shell itself excluded), else one found inside WSL
    /// for `pane`. Closest wins so an agent's own helpers (an MCP server, a nested
    /// `codex exec`) never take over the pane's identity.
    pub fn find_agent(&self, pane: u32, root: u32) -> Option<&'static AgentDef> {
        let root = Pid::from_u32(root);
        let processes = self.system.processes();
        processes
            .iter()
            .filter(|&(&pid, _)| pid != root)
            .filter_map(|(&pid, process)| {
                let depth = depth_below(processes, pid, root)?;
                let exe = process.name().to_string_lossy();
                Some((depth, agents::identify_process(&exe, &args(process))?))
            })
            .min_by_key(|(depth, _)| *depth)
            .map(|(_, agent)| agent)
            .or_else(|| self.wsl_agents.get(&pane).copied())
    }
}

/// Kills `root` and everything below it, from one snapshot (once the shell is gone its
/// children can no longer be traced to it). Returns the pids that were in the snapshot.
pub fn kill_tree(root: u32) -> Vec<u32> {
    let Ok(mut system) = System::new() else {
        return Vec::new();
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let processes = system.processes();
    let root_pid = Pid::from_u32(root);
    let pids: Vec<u32> = processes
        .keys()
        .filter(|&&pid| pid == root_pid || depth_below(processes, pid, root_pid).is_some())
        .map(|pid| pid.as_u32())
        .collect();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/T", "/F", "/PID", &root.to_string()])
            .creation_flags(0x0800_0000)
            .output();
    }
    #[cfg(unix)]
    for &pid in &pids {
        // SAFETY: kill(2) on a pid from the snapshot; no memory is touched.
        unsafe {
            libc::kill(pid as i32, libc::SIGKILL);
        }
    }
    pids
}

/// Whether `root` or anything below it has one of `keys` set in its environment.
pub fn tree_has_env(root: u32, keys: &[&str]) -> bool {
    let Ok(mut system) = System::new() else {
        return false;
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_environ(UpdateKind::Always),
    );
    let processes = system.processes();
    let root = Pid::from_u32(root);
    processes
        .iter()
        .filter(|&(&pid, _)| pid == root || depth_below(processes, pid, root).is_some())
        .any(|(_, p)| {
            p.environ().iter().any(|kv| {
                let kv = kv.to_string_lossy();
                kv.split_once('=')
                    .is_some_and(|(k, _)| keys.iter().any(|w| w.eq_ignore_ascii_case(k)))
            })
        })
}

fn args(process: &Process) -> Vec<String> {
    process
        .cmd()
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

/// Generations between `pid` and its ancestor `root`, if it is one.
fn depth_below(processes: &HashMap<Pid, Process>, mut pid: Pid, root: Pid) -> Option<usize> {
    // Bounded: a recycled pid can make a parent chain loop.
    for depth in 1..=32 {
        let process = processes.get(&pid)?;
        let parent_pid = process.parent()?;
        // Windows keeps a dead parent's pid; a parent born after its child is a stranger.
        if processes
            .get(&parent_pid)
            .is_some_and(|parent| parent.start_time() > process.start_time())
        {
            return None;
        }
        if parent_pid == root {
            return Some(depth);
        }
        pid = parent_pid;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    #[test]
    fn kill_tree_takes_the_children_down_too() {
        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("cmd");
            c.args([
                "/C",
                "ping -n 30 127.0.0.1 >NUL & ping -n 30 127.0.0.1 >NUL",
            ]);
            c
        };
        #[cfg(not(windows))]
        let mut cmd = {
            let mut c = Command::new("sh");
            c.args(["-c", "sleep 30 & sleep 30"]);
            c
        };
        let mut child = cmd
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // Let the shell start its children.
        std::thread::sleep(Duration::from_millis(1500));
        let pids = kill_tree(child.id());
        let _ = child.wait();
        assert!(pids.len() >= 2, "snapshot was {pids:?}");
        let deadline = Instant::now() + Duration::from_secs(5);
        while crate::system::any_alive(&pids) {
            assert!(Instant::now() < deadline, "still alive: {pids:?}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn tree_has_env_sees_the_variables_of_a_process() {
        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("cmd");
            c.args(["/C", "ping -n 30 127.0.0.1 >NUL"]);
            c
        };
        #[cfg(not(windows))]
        let mut cmd = {
            let mut c = Command::new("sleep");
            c.arg("30");
            c
        };
        let mut child = cmd
            .env("SOLACE_TEST_MARK", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(500));
        let found = tree_has_env(child.id(), &["SOLACE_TEST_NOPE", "SOLACE_TEST_MARK"]);
        let other = tree_has_env(child.id(), &["SOLACE_TEST_NOPE_9f3a"]);
        kill_tree(child.id());
        let _ = child.wait();
        assert!(found);
        assert!(!other);
    }
}
