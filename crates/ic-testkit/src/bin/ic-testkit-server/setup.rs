//! Progress and terminal status for explicit PocketIC setup.

use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    process::Command,
    sync::{atomic::Ordering, mpsc},
    thread,
    time::{Duration, Instant},
};

use ic_testkit::server::{self, PreparedServer};

use super::{CANCELLED, Result, absolute, capture, display, new_evidence, retain_server, status};

pub(super) fn run(
    directory: &Path,
    evidence: &Path,
    curl: &Path,
    gzip: &Path,
    handler: std::result::Result<(), ctrlc::Error>,
) -> u8 {
    let mut setup = Setup {
        evidence,
        retained: false,
        stage: "initialization",
        code: 1,
    };
    match setup.prepare(directory, curl, gzip, handler) {
        Ok(prepared) => {
            eprintln!(
                "PocketIC setup complete: {}",
                display(prepared.path().as_os_str().as_encoded_bytes())
            );

            0
        }
        Err(error) => {
            let location = if setup.retained {
                format!(
                    " Evidence: {}",
                    display(evidence.as_os_str().as_encoded_bytes())
                )
            } else {
                String::new()
            };
            eprintln!(
                "PocketIC setup failed during {} (exit {}): {}{location}",
                setup.stage,
                setup.code,
                display(error.to_string().as_bytes())
            );

            setup.code
        }
    }
}

///
/// Setup
/// Tracks the stage and evidence of one explicit preparation.
///

struct Setup<'a> {
    evidence: &'a Path,
    retained: bool,
    stage: &'static str,
    code: u8,
}

impl Setup<'_> {
    fn prepare(
        &mut self,
        directory: &Path,
        curl: &Path,
        gzip: &Path,
        handler: std::result::Result<(), ctrlc::Error>,
    ) -> Result<PreparedServer> {
        handler?;
        self.stage = "input validation";
        for path in [directory, self.evidence, curl, gzip] {
            absolute(path)?;
        }
        self.stage = "evidence creation";
        new_evidence(self.evidence)
            .map_err(|error| format!("{error}. Select a new evidence directory"))?;
        self.retained = true;
        self.stage = "destination preparation";
        if !directory.try_exists()? {
            DirBuilder::new().mode(0o700).create(directory)?;
        }
        let asset = server::host_asset()?;
        let archive = self.evidence.join("archive.gz");
        self.stage = "download";
        // Keep the archive eligible for admission even under a group-write umask.
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&archive)?;
        let mut command = Command::new(curl);
        command
            .args([
                "--disable",
                "--fail",
                "--location",
                "--silent",
                "--show-error",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-time",
                "120",
                "--max-filesize",
                "67108864",
                "--output",
            ])
            .arg(&archive)
            .arg(asset.url);
        eprintln!("Downloading PocketIC archive");
        let captured = progress(self.stage, Some(&archive), || {
            capture(&mut command, self.evidence, "download", 130, 131_072, false)
        })?;
        let code = status(&captured.report);
        if code != 0 {
            self.code = code;
            return Err(format!(
                "curl did not complete successfully. {:?}. stderr: {}",
                captured.report,
                String::from_utf8_lossy(&captured.diagnostic)
            )
            .into());
        }

        self.stage = "verification and preparation";
        eprintln!("Verifying PocketIC archive and preparing the executable");
        // The library still owns checksum admission and create-only publication.
        let prepared = progress(self.stage, None, || {
            server::prepare(&archive, directory, gzip)
                .and_then(|_| PreparedServer::check(directory))
        });
        if let Err(error) = fs::write(self.evidence.join("prepare.txt"), format!("{prepared:?}\n"))
        {
            eprintln!(
                "preparation evidence failed: {}",
                display(error.to_string().as_bytes())
            );
            if prepared.is_ok() {
                return Err(error.into());
            }
        }
        let prepared = match prepared {
            Err(server::Error::Decompression(stopped)) => {
                self.stage = "decompression";
                self.code = status(&stopped.process);
                if let Err(error) = retain_server(self.evidence, &stopped) {
                    eprintln!(
                        "decompression evidence failed: {}",
                        display(error.to_string().as_bytes())
                    );
                }
                let stderr = &stopped.output.stderr;

                return Err(format!(
                    "gzip did not complete successfully. {:?}. stderr: {}",
                    stopped.process,
                    String::from_utf8_lossy(&stderr[..stderr.len().min(4096)])
                )
                .into());
            }
            result => result,
        };
        if CANCELLED.load(Ordering::Relaxed) {
            return Err("setup cancelled; inspect retained preparation evidence".into());
        }
        let prepared = prepared?;
        self.stage = "result output";
        writeln!(io::stdout().lock(), "{}", prepared.path().display())?;

        Ok(prepared)
    }
}

fn progress<T>(stage: &str, archive: Option<&Path>, operation: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    thread::scope(|scope| {
        let (finished, wait) = mpsc::channel::<()>();
        // Process owns execution and its bounds. The reporter only observes file
        // length for presentation and stops when the stage ends.
        let reporter = thread::Builder::new().spawn_scoped(scope, move || {
            while wait.recv_timeout(Duration::from_secs(1)) == Err(mpsc::RecvTimeoutError::Timeout)
            {
                let elapsed = started.elapsed().as_secs();
                let bytes = archive
                    .and_then(|path| fs::symlink_metadata(path).ok())
                    .filter(|metadata| metadata.is_file())
                    .map(|metadata| format!(", {} bytes downloaded", metadata.len()))
                    .unwrap_or_default();
                if writeln!(
                    io::stderr(),
                    "PocketIC {stage} in progress ({elapsed}s elapsed{bytes})"
                )
                .is_err()
                {
                    break;
                }
            }
        });
        let outcome = operation();
        drop(finished);
        if let Ok(reporter) = reporter {
            let _ = reporter.join();
        }

        outcome
    })
}
