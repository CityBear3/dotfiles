//! Bound both pipes without waiting indefinitely for inherited descriptors.
//! Each command owns a fresh process group.
use super::Invocation;
use crate::evidence::{Observation, Stream};
use std::{
    io::{self, Read},
    os::{
        fd::AsRawFd,
        unix::process::{CommandExt, ExitStatusExt},
    },
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

pub(super) fn monitor() -> io::Result<()> {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: the handler performs only an atomic store, with no allocation.
        unsafe {
            signal_hook_registry::register(signal, || INTERRUPTED.store(true, Ordering::Relaxed))?;
        }
    }
    Ok(())
}

pub(super) fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::Relaxed)
}

fn nonblocking(pipe: &impl AsRawFd) -> io::Result<()> {
    // SAFETY: the borrowed pipe remains open for both operations.
    unsafe {
        let flags = libc::fcntl(pipe.as_raw_fd(), libc::F_GETFL);
        if flags < 0 || libc::fcntl(pipe.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Return EOF or the number of retained bytes. Never manufacture a line
/// match by keeping a truncated final line.
fn read_chunk(
    pipe: &mut impl Read,
    buf: &mut Vec<u8>,
    left: &mut usize,
) -> Result<bool, &'static str> {
    let mut block = [0; 16384];
    match pipe.read(&mut block) {
        Ok(0) => Ok(true),
        Ok(n) => {
            buf.extend_from_slice(&block[..n.min(*left)]);
            if n > *left {
                return Err("output limit");
            }
            *left -= n;
            Ok(false)
        }
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            ) =>
        {
            Ok(false)
        }
        Err(_) => Err("pipe read failed"),
    }
}

/// Probe only the process group created by this invocation.
fn group_exists(group: i32) -> bool {
    // SAFETY: negative group IDs target the command's own process group.
    unsafe {
        libc::kill(-group, 0) == 0 || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
    }
}

fn terminate(child: &mut Child, group: i32) -> bool {
    // SAFETY: this child was started with process_group(0).
    unsafe {
        libc::kill(-group, libc::SIGKILL);
    }
    let deadline = Instant::now() + Duration::from_millis(500);
    while Instant::now() < deadline {
        if matches!(child.try_wait(), Ok(Some(_))) && !group_exists(group) {
            return true;
        }
        thread::sleep(Duration::from_millis(5));
    }
    false
}

/// Drain both pipes while the command is running. Limit each poll to one
/// chunk per stream so a noisy child cannot starve the timeout check.
fn observe(
    child: &mut Child,
    obs: &mut Observation,
    deadline: Instant,
    mut left: usize,
    mut poll: impl FnMut(&mut Child) -> io::Result<Option<std::process::ExitStatus>>,
) -> Result<(), &'static str> {
    let mut out = child.stdout.take().ok_or("stdout missing")?;
    let mut err = child.stderr.take().ok_or("stderr missing")?;
    nonblocking(&out)
        .and_then(|_| nonblocking(&err))
        .map_err(|_| "cannot monitor pipes")?;
    let mut exited = false;
    loop {
        let prior = left;
        obs.stdout.eof = read_chunk(&mut out, &mut obs.stdout.bytes, &mut left)?;
        obs.stderr.eof = read_chunk(&mut err, &mut obs.stderr.bytes, &mut left)?;
        let done = obs.stdout.eof && obs.stderr.eof;
        if interrupted() {
            return Err("interrupted");
        }
        if Instant::now() >= deadline {
            return Err("timeout");
        }
        if let Some(status) = poll(child).map_err(|_| "wait failed")? {
            obs.exit = status.code();
            obs.signal = status.signal();
            if done {
                if group_exists(child.id() as i32) {
                    return Err("descendant still running");
                }
                return Ok(());
            }
            // Only an idle poll made *after* observing exit can establish
            // that a different writer still has a descriptor open.
            if exited && prior == left {
                return Err("inherited pipe still open");
            }
            exited = true;
            continue;
        }
        if prior == left {
            thread::sleep(Duration::from_millis(4));
        }
    }
}

pub(super) fn launch(
    command: &Invocation,
    row: &crate::contract::Row,
    deadline: Instant,
    limit: usize,
) -> Observation {
    let start = Instant::now();
    let mut obs = Observation {
        id: row.id.clone(),
        exit: None,
        signal: None,
        stdout: Stream::new(Vec::new()),
        stderr: Stream::new(Vec::new()),
        elapsed_ms: 0,
        problem: None,
        from: None,
        masked_lines: vec![],
    };
    if interrupted() || Instant::now() >= deadline {
        obs.problem = Some("interrupted or out of time".into());
        return obs;
    }
    let child = Command::new(&command.program)
        .arg0(&command.argv[0])
        .args(&command.argv[1..])
        .current_dir(&command.cwd)
        .env_clear()
        .envs(&command.env)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    match child {
        Err(_) => obs.problem = Some("command unavailable".into()),
        Ok(mut child) => {
            let group = child.id() as i32;
            if let Err(problem) = observe(&mut child, &mut obs, deadline, limit, Child::try_wait) {
                let stopped = terminate(&mut child, group);
                obs.problem = Some(if stopped {
                    problem.into()
                } else {
                    format!("{problem}, cleanup uncertain")
                });
                if let Ok(Some(status)) = child.try_wait() {
                    obs.exit = status.code();
                    obs.signal = status.signal();
                }
                for stream in [&mut obs.stdout, &mut obs.stderr] {
                    if stream.eof {
                        continue;
                    }
                    let complete = stream
                        .bytes
                        .iter()
                        .rposition(|c| *c == b'\n')
                        .map_or(0, |i| i + 1);
                    stream.bytes.truncate(complete);
                }
            }
        }
    }
    obs.elapsed_ms = start.elapsed().as_millis() as u64;
    // Retain only identities of configured, exact original lines obscured by
    // masking. Re-evaluate the rules from these observations during replay.
    let check = &row.command;
    let observed = [&check.expect.stdout_line, &check.fail_if.stdout_line]
        .into_iter()
        .flatten()
        .filter(|s| {
            obs.stdout
                .bytes
                .split(|b| *b == b'\n')
                .any(|l| l == s.as_bytes())
        })
        .collect::<Vec<_>>();
    crate::contract::redact(&mut obs.stdout.bytes, obs.problem.is_some());
    for line in observed {
        if !obs
            .stdout
            .bytes
            .split(|b| *b == b'\n')
            .any(|l| l == line.as_bytes())
        {
            obs.masked_lines.push(crate::contract::digest(line));
        }
    }
    crate::contract::redact(&mut obs.stderr.bytes, obs.problem.is_some());
    obs.stdout = Stream::new(obs.stdout.bytes);
    obs.stderr = Stream::new(obs.stderr.bytes);
    obs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_line_written_between_idle_read_and_observed_exit() {
        let mut child = Command::new("sh")
            .args(["-c", "read ignored; echo bad"])
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut obs = Observation {
            id: "test".into(),
            exit: None,
            signal: None,
            elapsed_ms: 0,
            stdout: Stream::new(vec![]),
            stderr: Stream::new(vec![]),
            problem: None,
            from: None,
            masked_lines: vec![],
        };

        let result = observe(
            &mut child,
            &mut obs,
            Instant::now() + Duration::from_secs(5),
            1024,
            |child| {
                drop(child.stdin.take());
                child.wait().map(Some)
            },
        );

        assert_eq!(result, Ok(()));
        assert_eq!(obs.stdout.bytes, b"bad\n");
    }
}
