//! Pseudo-terminal harness shared by the full-screen selector tests.

use std::io::{ErrorKind, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use super::TempProject;

/// A terminal type that always selects the full-screen path on the child.
const SUPPORTED_TERM: &str = "xterm";
/// The escape sequence that opens the selector's first full-screen frame.
const FIRST_FRAME: &[u8] = b"\x1b[?1049h";
/// The longest the harness waits for the selector to draw its first frame.
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(10);
/// The pause between input chunks after the first frame.
const CHUNK_INTERVAL: Duration = Duration::from_millis(500);

/// The captured result of a pseudo-terminal run.
pub struct PtyOutput {
    /// Status reported by `script`.
    pub status: ExitStatus,
    /// Everything written to the terminal.
    pub stdout: Vec<u8>,
    /// Everything written to standard error.
    pub stderr: Vec<u8>,
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Skips a PTY test when `script` is unavailable.
pub fn require_script() {
    assert!(
        Command::new("script").arg("--version").output().is_ok(),
        "PTY tests require `script` from util-linux; install it to run them on Linux"
    );
}

fn spawn_script(command: &str) -> Child {
    Command::new("script")
        .env("TERM", SUPPORTED_TERM)
        .args(["-q", "-e", "-c", command, "/dev/null"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("script runs")
}

fn read_all(pipe: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    let (_, reader) = stream_reads(pipe);
    reader
}

fn stream_reads(
    mut pipe: impl Read + Send + 'static,
) -> (Receiver<Vec<u8>>, thread::JoinHandle<Vec<u8>>) {
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut all = Vec::new();
        let mut chunk = [0u8; 512];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => {
                    all.extend_from_slice(&chunk[..count]);
                    let _ = sender.send(chunk[..count].to_vec());
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        all
    });
    (receiver, reader)
}

fn wait_for_first_frame(receiver: &Receiver<Vec<u8>>) {
    let deadline = Instant::now() + FIRST_FRAME_TIMEOUT;
    let mut drawn = Vec::new();
    while !drawn
        .windows(FIRST_FRAME.len())
        .any(|window| window == FIRST_FRAME)
    {
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(
            !remaining.is_zero(),
            "pty selector did not draw its first frame"
        );
        match receiver.recv_timeout(remaining.min(Duration::from_millis(50))) {
            Ok(chunk) => drawn.extend_from_slice(&chunk),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                panic!("pty exited before the selector drew its first frame");
            }
        }
    }
}

/// Waits for a child process, failing when it does not finish in time.
pub fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("pty process did not finish");
            }
        }
    }
}

/// Runs the binary under a pseudo-terminal, writing each chunk after the first frame.
pub fn run_under_pty_chunks(project: &TempProject, args: &[&str], chunks: &[&[u8]]) -> PtyOutput {
    let arguments = args
        .iter()
        .map(|argument| shell_quote(argument))
        .collect::<Vec<_>>()
        .join(" ");
    let command = format!(
        "stty rows 24 cols 80; exec {} --dir {} {}",
        shell_quote(env!("CARGO_BIN_EXE_papyrus")),
        shell_quote(project.path().to_str().expect("project path is UTF-8")),
        arguments,
    );
    let mut child = spawn_script(&command);
    let mut stdin = child.stdin.take().expect("script stdin is piped");
    let (frames, out_reader) = stream_reads(child.stdout.take().expect("script stdout is piped"));
    let err_reader = read_all(child.stderr.take().expect("script stderr is piped"));
    wait_for_first_frame(&frames);
    for (index, chunk) in chunks.iter().enumerate() {
        if index > 0 {
            thread::sleep(CHUNK_INTERVAL);
        }
        stdin.write_all(chunk).expect("pty input is written");
        stdin.flush().expect("pty input is flushed");
    }
    drop(stdin);
    PtyOutput {
        status: wait_for_exit(&mut child),
        stdout: out_reader.join().expect("stdout reader finishes"),
        stderr: err_reader.join().expect("stderr reader finishes"),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Read};

    use super::stream_reads;

    /// A pipe that reports an interrupted read before yielding `payload` once.
    struct InterruptedOnce {
        calls: usize,
    }

    impl Read for InterruptedOnce {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            match self.calls {
                1 => Err(io::Error::from(io::ErrorKind::Interrupted)),
                2 => {
                    buffer[..3].copy_from_slice(b"pty");
                    Ok(3)
                }
                _ => Ok(0),
            }
        }
    }

    #[test]
    fn should_retry_read_when_interrupted() {
        let (chunks, reader) = stream_reads(InterruptedOnce { calls: 0 });
        let received = chunks.iter().flatten().collect::<Vec<u8>>();
        assert_eq!(received, b"pty".to_vec());
        assert_eq!(reader.join().expect("reader finishes"), b"pty".to_vec());
    }
}
