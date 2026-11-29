//! Owned execution with bounded synchronous delivery and separately reaped launches.
//!
//! Callers prepare commands and own decoding, retention and retry policy. This
//! Unix implementation supports owned groups and direct foreground children;
//! borrowed PIDs never confer signal authority. Background launches retain reaping
//! custody independently of completion observers. No sampling or tool setup is owned.

#[cfg(test)]
mod tests;

mod handoff;
#[cfg(target_os = "macos")]
mod macos;

pub use handoff::{Completion, launch};

use std::{
    fs::File,
    io::{self, IsTerminal, Read, Write},
    os::{
        fd::{AsFd, OwnedFd},
        unix::process::CommandExt,
    },
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use rustix::{
    fs::{Mode, OFlags, fcntl_getfl, fcntl_setfl, open},
    process::{Pid, Signal, WaitId, WaitIdOptions, getpgrp, kill_process_group, waitid},
    pty::{grantpt, ptsname, unlockpt},
    termios::{OptionalActions, OutputModes, tcgetattr, tcsetattr},
};

///
/// Ownership
/// Signal authority chosen before spawning; no authority over arbitrary PIDs.
///

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ownership {
    /// Create and clean up a new cooperative process group, retaining its leader
    /// unreaped until signalling ends. Descendants must not escape the group.
    Group,
    /// Join the caller's process group and signal only the owned child. Descendant
    /// teardown is not promised, including descendants retaining captured pipes.
    Direct,
}

///
/// Input
/// Standard input policy; finite pipe input is owned until execution closes.
///

#[derive(Clone, Eq, PartialEq)]
pub enum Input {
    /// Read EOF from the null device.
    Null,
    /// Retain the caller's input, including its controlling terminal.
    Inherit,
    /// Send these exact already-admitted bytes, then close stdin. No extra copy
    /// or producer thread is created; a failure may leave a prefix delivered.
    Bytes(Vec<u8>),
}

impl std::fmt::Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Null => f.write_str("Null"),
            Self::Inherit => f.write_str("Inherit"),
            Self::Bytes(bytes) => f.debug_struct("Bytes").field("len", &bytes.len()).finish(),
        }
    }
}

///
/// Stderr
/// Standard error policy, distinct from captured standard output.
///

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stderr {
    /// Deliver at most this many bytes to the observer; overflow terminates.
    Capture(usize),
    /// Inherit stderr. No byte budget or retained diagnostic claim applies.
    Inherit,
}

///
/// Policy
/// Complete communication and ownership policy for one execution.
///

#[derive(Clone, Debug)]
pub struct Policy {
    /// Child or group termination authority.
    pub ownership: Ownership,
    /// Null, inherited or finite owned pipe input. Debug output omits input bytes.
    pub input: Input,
    /// Total stdout bytes admitted before delivery to the observer.
    pub stdout_bytes: usize,
    /// Captured bounded or inherited stderr.
    pub stderr: Stderr,
    /// Elapsed communication deadline after spawn, including waiting for pipe EOF.
    /// Blocking observer/kernel calls can exceed it; this is not a hard wall limit.
    pub elapsed: Duration,
}

///
/// Stream
/// Captured output; limits and observer failures identify their stream.
///

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

///
/// Failure
/// Primary spawn or communication failure, separate from status and cleanup.
///

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    /// Original spawn, pipe or wait observation error.
    #[error("process I/O failed: {0}")]
    Io(#[source] io::Error),
    /// Caller cancellation was observed.
    #[error("execution cancelled")]
    Cancelled,
    /// Communication elapsed deadline expired.
    #[error("execution deadline expired")]
    Deadline,
    /// A captured stream exceeded its total byte budget before observer delivery.
    #[error("{0:?} exceeded its byte budget")]
    Limit(Stream),
    /// Caller observation failed; earlier delivered bytes may remain retained.
    #[error("{stream:?} observer failed: {cause}")]
    Observer {
        /// Failing stream.
        stream: Stream,
        /// Original observer error.
        #[source]
        cause: io::Error,
    },
}

///
/// Report
/// Evidence from execution and explicit close. Nonzero exit is retained as status,
/// not converted to success or hidden inside a communication failure.
///

#[derive(Debug)]
pub struct Report {
    /// Reaped child status, if available (including termination by cleanup).
    pub status: Option<ExitStatus>,
    /// Spawn/communication refusal; `None` alone does not imply tool success.
    pub failure: Option<Failure>,
    /// Signalling/reaping errors, including failed group cleanup with fallback.
    pub cleanup: Vec<io::Error>,
}

///
/// Session
/// Owns the child and its process cleanup policy.
///

struct Session {
    child: Option<Child>,
    ownership: Ownership,
}

impl Session {
    fn close(&mut self) -> (Option<ExitStatus>, Vec<io::Error>) {
        self.close_with(
            |child| match kill_process_group(Pid::from_child(child), Signal::KILL) {
                Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
                #[cfg(target_os = "macos")]
                Err(rustix::io::Errno::PERM) if macos::exited_group(child) => Ok(()),
                Err(error) => Err(error.into()),
            },
            Child::kill,
            Child::wait,
        )
    }

    // Keep the syscall seam private: tests inject failures without signalling
    // borrowed PIDs, changing process credentials or leaking a real child.
    fn close_with(
        &mut self,
        group: impl FnOnce(&Child) -> io::Result<()>,
        direct: impl FnOnce(&mut Child) -> io::Result<()>,
        reap: impl FnOnce(&mut Child) -> io::Result<ExitStatus>,
    ) -> (Option<ExitStatus>, Vec<io::Error>) {
        let Some(mut child) = self.child.take() else {
            return (None, vec![]);
        };
        let mut errors = vec![];
        if self.ownership == Ownership::Group {
            if let Err(error) = group(&child) {
                errors.push(error);

                if let Err(error) = direct(&mut child) {
                    errors.push(error);
                }
            }
        } else if let Err(error) = direct(&mut child) {
            errors.push(error);
        }
        let status = match reap(&mut child) {
            Ok(status) => Some(status),
            Err(error) => {
                errors.push(error);

                None
            }
        };

        (status, errors)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

/// Execute and close one owned child, fairly servicing its pipes.
///
/// Each loop writes at most one bounded stdin chunk and reads at most one bounded
/// chunk per captured stream. Pipe input is nonblocking and closes at EOF; empty
/// input closes immediately. Its owned buffer length is the exact input ceiling:
/// callers admit the bytes before invoking this owner. Never put credentials in
/// ordinary request input merely because this executor can carry bytes.
/// Budgets are checked
/// before observer delivery; a chunk crossing a limit is not delivered. The owner
/// retains the leader unreaped until signalling finishes. Explicit close runs on
/// success and failure; Drop is fallback for observer panic, with no cleanup
/// evidence promised during unwinding. No automatic retry occurs.
///
/// The function overwrites stdin/stdout/stderr and process-group configuration.
/// Executable, arguments, environment and working directory stay caller-owned.
/// Inherited terminal behavior needs the caller's foreground group/terminal.
/// `Direct` closes no descendants; a retained pipe can therefore hit the deadline.
/// Observers must return promptly. Callers own sink flushing and byte retention.
/// All errors are returned as evidence, not as a success-shaped partial buffer.
/// A stdin error or child exit before the complete input is sent refuses execution.
/// Cancellation/deadline/refusal can leave input partially delivered; closing the
/// child does not undo its work or grant permission to retry.
#[must_use]
pub fn run(
    command: &mut Command,
    policy: Policy,
    cancelled: &AtomicBool,
    observe: impl FnMut(Stream, &[u8]) -> io::Result<()>,
) -> Report {
    command
        .stdin(match &policy.input {
            Input::Null => Stdio::null(),
            Input::Inherit => Stdio::inherit(),
            Input::Bytes(_) => Stdio::piped(),
        })
        .stdout(Stdio::piped())
        .stderr(match policy.stderr {
            Stderr::Capture(_) => Stdio::piped(),
            Stderr::Inherit => Stdio::inherit(),
        })
        .process_group(match policy.ownership {
            Ownership::Group => 0,
            Ownership::Direct => getpgrp().as_raw_pid(),
        });
    run_configured(command, policy, true, None, cancelled, observe)
}

/// Execute a direct child with inherited stdin and bounded stderr.
///
/// The child stays in the caller's process group. If the caller's stderr is a
/// terminal, the child's stderr is a separate pseudoterminal with byte-preserving
/// output. Otherwise stderr is piped. Stdin is inherited without being read or
/// configured by this executor. Stdout uses the command's configured destination
/// and inherits by default. A pipe created by `Stdio::piped()` for stdout is
/// drained and discarded. Only stderr reaches the observer.
///
/// Output arrives incrementally, including prompts without newlines. The same
/// deadline, limits, cancellation and cleanup rules as [`run`] apply. Callers
/// own terminal policy, such as relaying and flushing prompts or filtering
/// transcripts. This overwrites the command's stdin, stderr and process group
/// configuration. Terminal allocation failure is reported before spawn.
#[must_use]
pub fn run_foreground(
    command: &mut Command,
    stderr_bytes: usize,
    elapsed: Duration,
    cancelled: &AtomicBool,
    mut observe: impl FnMut(&[u8]) -> io::Result<()>,
) -> Report {
    let terminal_stderr = if io::stderr().is_terminal() {
        match terminal_pair() {
            Ok((master, slave)) => {
                command.stderr(Stdio::from(slave));

                Some(master)
            }
            Err(error) => return start_failed(error),
        }
    } else {
        command.stderr(Stdio::piped());

        None
    };
    command
        .stdin(Stdio::inherit())
        .process_group(getpgrp().as_raw_pid());
    let policy = Policy {
        ownership: Ownership::Direct,
        input: Input::Inherit,
        stdout_bytes: 0,
        stderr: Stderr::Capture(stderr_bytes),
        elapsed,
    };

    run_configured(
        command,
        policy,
        false,
        terminal_stderr,
        cancelled,
        |_, bytes| observe(bytes),
    )
}

fn terminal_pair() -> io::Result<(File, OwnedFd)> {
    // Both Linux and Darwin provide /dev/ptmx. Open both ends with atomic
    // close-on-exec so unrelated children cannot retain either descriptor.
    let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
    let master = open("/dev/ptmx", flags, Mode::empty())?;
    grantpt(&master)?;
    unlockpt(&master)?;
    let slave = open(ptsname(&master, Vec::new())?, flags, Mode::empty())?;
    let mut settings = tcgetattr(&slave)?;
    settings.output_modes.remove(OutputModes::OPOST);
    tcsetattr(&slave, OptionalActions::Now, &settings)?;

    Ok((File::from(master), slave))
}

fn start_failed(error: io::Error) -> Report {
    Report {
        status: None,
        failure: Some(Failure::Io(error)),
        cleanup: vec![],
    }
}

fn run_configured(
    command: &mut Command,
    policy: Policy,
    observe_stdout: bool,
    terminal_stderr: Option<File>,
    cancelled: &AtomicBool,
    mut observe: impl FnMut(Stream, &[u8]) -> io::Result<()>,
) -> Report {
    let spawned = command.spawn();
    if terminal_stderr.is_some() {
        // Command keeps its Stdio after spawn. Release the parent's slave so
        // the master observes closure when the last child-side writer exits.
        command.stderr(Stdio::inherit());
    }
    let child = match spawned {
        Ok(child) => child,
        Err(error) => return start_failed(error),
    };
    let mut session = Session {
        child: Some(child),
        ownership: policy.ownership,
    };
    let failure = communicate(
        &mut session,
        policy,
        observe_stdout,
        terminal_stderr,
        cancelled,
        &mut observe,
    )
    .err();
    let (status, cleanup) = session.close();

    Report {
        status,
        failure,
        cleanup,
    }
}

fn nonblocking(fd: &impl AsFd) -> io::Result<()> {
    fcntl_setfl(fd, fcntl_getfl(fd)? | OFlags::NONBLOCK)?;

    Ok(())
}

fn communicate(
    session: &mut Session,
    policy: Policy,
    observe_stdout: bool,
    terminal_stderr: Option<File>,
    cancelled: &AtomicBool,
    observe: &mut impl FnMut(Stream, &[u8]) -> io::Result<()>,
) -> Result<(), Failure> {
    let child = session
        .child
        .as_mut()
        .ok_or_else(|| Failure::Io(io::Error::other("missing child owner")))?;
    let mut stdout = child.stdout.take();
    let stderr_is_terminal = terminal_stderr.is_some();
    let mut stderr =
        terminal_stderr.or_else(|| child.stderr.take().map(OwnedFd::from).map(File::from));
    let input = match policy.input {
        Input::Bytes(bytes) => bytes,
        Input::Null | Input::Inherit => Vec::new(),
    };
    let mut stdin = child.stdin.take();
    if let Some(pipe) = &stdin {
        nonblocking(pipe).map_err(Failure::Io)?;
    }
    if input.is_empty() {
        // Empty pipe input still has a meaningful EOF, including for programs
        // waiting for EOF before emitting any stdout/stderr.
        stdin.take();
    }
    let mut written = 0_usize;
    if let Some(pipe) = &stdout {
        nonblocking(pipe).map_err(Failure::Io)?;
    }
    if let Some(pipe) = &stderr {
        nonblocking(pipe).map_err(Failure::Io)?;
    }
    let started = Instant::now();
    let mut eof = [stdout.is_none(), stderr.is_none()];
    let mut count = [0_usize; 2];
    let mut buffer = [0_u8; 8192];
    let stdout_cap = observe_stdout.then_some(policy.stdout_bytes);
    let stderr_cap = match policy.stderr {
        Stderr::Capture(cap) => Some(cap),
        Stderr::Inherit => None,
    };

    loop {
        if cancelled.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled);
        }
        if started.elapsed() >= policy.elapsed {
            return Err(Failure::Deadline);
        }
        let mut progress = false;
        if let Some(pipe) = &mut stdin {
            let end = written.saturating_add(8192).min(input.len());

            match pipe.write(&input[written..end]) {
                Ok(0) => return Err(Failure::Io(io::ErrorKind::WriteZero.into())),
                Ok(n) => {
                    written += n;
                    progress = true;

                    if written == input.len() {
                        stdin.take();
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => return Err(Failure::Io(error)),
            }
        }
        for (index, stream, cap, pipe) in [
            (
                0,
                Stream::Stdout,
                stdout_cap,
                stdout.as_mut().map(|p| p as &mut dyn Read),
            ),
            (
                1,
                Stream::Stderr,
                stderr_cap,
                stderr.as_mut().map(|p| p as &mut dyn Read),
            ),
        ] {
            if eof[index] {
                continue;
            }
            let Some(pipe) = pipe else { continue };

            match pipe.read(&mut buffer) {
                Ok(0) => eof[index] = true,
                Ok(n) => {
                    progress = true;
                    let Some(cap) = cap else { continue };
                    count[index] = count[index]
                        .checked_add(n)
                        .filter(|total| *total <= cap)
                        .ok_or(Failure::Limit(stream))?;
                    observe(stream, &buffer[..n])
                        .map_err(|cause| Failure::Observer { stream, cause })?;
                }
                // Linux reports EIO at PTY master EOF. Darwin can report zero.
                Err(error)
                    if stream == Stream::Stderr
                        && stderr_is_terminal
                        && error.raw_os_error() == Some(rustix::io::Errno::IO.raw_os_error()) =>
                {
                    eof[index] = true;
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => return Err(Failure::Io(error)),
            }
        }
        let exited = match waitid(
            WaitId::Pid(Pid::from_child(child)),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            Ok(status) => status.is_some(),
            Err(error) if error == rustix::io::Errno::INTR => false,
            Err(error) => return Err(Failure::Io(error.into())),
        };
        if exited && eof.iter().all(|value| *value) {
            if written != input.len() {
                return Err(Failure::Io(io::ErrorKind::BrokenPipe.into()));
            }

            return Ok(());
        }

        if !progress {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
