use crate::error::{FileSnafu, Result, RuleSnafu};
use nix::sys::resource::{Resource, setrlimit};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs,
    io::{self, BufRead, BufReader},
    path::{Component, Path},
    process::{Child, Command, Stdio},
};

pub fn check() -> Result<Protection> {
    ensure!(
        swap_protected()?,
        RuleSnafu {
            message: "vlt couldn't start an editor with disk swap blocked",
        }
    );
    _core_dumps()?;
    Ok(Protection {
        _inhibitor: _guard_sleep()?,
    })
}

pub struct Protection {
    _inhibitor: Option<Inhibitor>,
}

fn _core_dumps() -> Result<()> {
    let core = Path::new("/proc/sys/kernel/core_pattern");
    let pattern = fs::read_to_string(core).context(FileSnafu {
        operation: "check core dump policy",
        path: core,
    })?;
    ensure!(
        !pattern.starts_with(['|', '@']),
        RuleSnafu {
            message: "vlt requires a core dump policy that honors RLIMIT_CORE"
        }
    );
    setrlimit(Resource::RLIMIT_CORE, 0, 0)
        .map_err(io::Error::from)
        .context(FileSnafu {
            operation: "disable core dumps using",
            path: core,
        })
}

pub fn swap_protected() -> Result<bool> {
    let swaps = Path::new("/proc/swaps");
    let active = fs::read_to_string(swaps).context(FileSnafu {
        operation: "check active swap at",
        path: swaps,
    })?;
    if active.lines().nth(1).is_none() {
        return Ok(true);
    }
    let cgroup = Path::new("/proc/self/cgroup");
    let groups = fs::read_to_string(cgroup).context(FileSnafu {
        operation: "read the current cgroup from",
        path: cgroup,
    })?;
    let member = groups.lines()
        .find_map(|line| line.strip_prefix("0::"))
        .and_then(|path| Path::new(path).strip_prefix("/").ok())
        .filter(|path| path.components().all(|part| matches!(part, Component::Normal(_))))
        .context(RuleSnafu { message: "vlt requires a cgroup v2 scope with memory.swap.max=0" })?;
    let mount = Path::new("/sys/fs/cgroup");
    let mount_type = rustix::fs::statfs(mount)
        .map_err(io::Error::from)
        .context(FileSnafu {
            operation: "inspect cgroup mount",
            path: mount,
        })?;
    ensure!(
        mount_type.f_type == nix::libc::CGROUP2_SUPER_MAGIC,
        RuleSnafu {
            message: "vlt requires a cgroup v2 mount at /sys/fs/cgroup"
        }
    );
    Ok(member.ancestors().any(|part| {
        fs::read_to_string(mount.join(part).join("memory.swap.max"))
            .is_ok_and(|value| value.trim() == "0")
    }))
}

fn _guard_sleep() -> Result<Option<Inhibitor>> {
    let sleep = Path::new("/sys/power/state");
    let states = fs::read_to_string(sleep).context(FileSnafu {
        operation: "check hibernation support",
        path: sleep,
    })?;
    if !states.split_whitespace().any(|state| state == "disk") {
        return Ok(None);
    }
    Inhibitor::open().map(Some)
}

struct Inhibitor(Child);

impl Inhibitor {
    fn open() -> Result<Self> {
        let child = Command::new("systemd-inhibit")
            .args([
                "--what=sleep",
                "--mode=block",
                "--who=vlt",
                "--why=Editing decrypted text",
                "--",
            ])
            .args([
                "/bin/sh",
                "-c",
                "printf 'ready\n'; exec /bin/cat >/dev/null",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context(crate::error::SleepGuardSnafu)?;
        let mut inhibitor = Self(child);
        let output =
            inhibitor.0.stdout.take().context(RuleSnafu {
                message: "vlt couldn't check the hibernation lock",
            })?;
        let mut ready = String::new();
        BufReader::new(output)
            .read_line(&mut ready)
            .context(crate::error::SleepGuardSnafu)?;
        ensure!(
            ready.trim_end() == "ready",
            RuleSnafu {
                message: "vlt couldn't block hibernation for this edit. Check your systemd login session",
            }
        );
        Ok(inhibitor)
    }
}

impl Drop for Inhibitor {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _stopped = self.0.wait();
    }
}
