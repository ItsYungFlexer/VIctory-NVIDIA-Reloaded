//! One tracing setup for every binary.
//!
//! Filter with `VICTORY_LOG` (falls back to `RUST_LOG`), e.g.
//! `VICTORY_LOG=victory_loader=trace,info`. Debug and trace output exist
//! only in builds with the `diagnostics` feature; a plain release build
//! logs info and above whatever the filter asks for.
//!
//! `VICTORY_LOG_FILE=<path>`: every line is added to that file too, without
//! colours (`victory play` names one for each start).
//!
//! Lines are written by a thread of their own: the thread that logs only
//! hands its formatted line over. Written where they were logged, every line
//! was a write to the console's pipe on that thread, so a slow reader could
//! hold up the thread submitting a frame. Adapted from upstream release
//! v2026.11.29.01, commit 829188e: the queue and each message are bounded
//! here (at most 16 MiB of queued payload). A full queue drops and counts
//! messages; an oversized message carries a truncation notice. These are
//! routine tracing lines; direct crash reports keep their existing path.
//! `VICTORY_LOG_SYNC=1` writes synchronously, as before, without these limits.
//! Performance on the owner's machine has not yet been measured.

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The most verbose level this build can log.
const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

/// Lines waiting for the writing thread at most.
const QUEUE: usize = 1024;
const MAX_LINE_BYTES: usize = 16 << 10;
const TRUNCATED: &[u8] = b" [log message truncated]\n";

/// Lines dropped because the queue was full, since the last time that was said.
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Where a line goes.
#[derive(Clone, Copy)]
enum To {
    Console,
    File,
}

/// A formatted line on its way to the writing thread: sent when the layer is
/// done writing it (dropped).
struct Line {
    to: To,
    bytes: Vec<u8>,
    queue: SyncSender<(To, Vec<u8>)>,
    truncated: bool,
}

impl Write for Line {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let room = (MAX_LINE_BYTES - TRUNCATED.len()).saturating_sub(self.bytes.len());
        let kept = room.min(buf.len());
        self.bytes.extend_from_slice(&buf[..kept]);
        self.truncated |= kept < buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        if self.bytes.is_empty() {
            return;
        }
        if self.truncated {
            // A cap may split a UTF-8 character. Keep complete text before
            // appending the notice so ordinary log readers can still decode it.
            if let Err(error) = std::str::from_utf8(&self.bytes) {
                self.bytes.truncate(error.valid_up_to());
            }
            self.bytes.extend_from_slice(TRUNCATED);
        }
        let bytes = std::mem::take(&mut self.bytes);
        if let Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) = self.queue.try_send((self.to, bytes)) {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Makes a [`Line`] for each event, for one destination.
struct Queued {
    to: To,
    queue: SyncSender<(To, Vec<u8>)>,
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Queued {
    type Writer = Line;
    fn make_writer(&'a self) -> Line {
        Line { to: self.to, bytes: Vec::with_capacity(256), queue: self.queue.clone(), truncated: false }
    }
}

/// The writing thread: lines in the order they were handed over, to the
/// console and the file; a note of lines dropped, when there were some.
fn write_lines(lines: Receiver<(To, Vec<u8>)>, mut file: Option<std::fs::File>) {
    let mut console = std::io::stderr();
    while let Ok((to, bytes)) = lines.recv() {
        match to {
            To::Console => {
                let _ = console.write_all(&bytes);
            }
            To::File => {
                if let Some(file) = file.as_mut() {
                    let _ = file.write_all(&bytes);
                }
            }
        }
        let dropped = DROPPED.swap(0, Ordering::Relaxed);
        if dropped > 0 {
            let note = format!("[log] {dropped} lines dropped: the writing thread fell behind\n");
            let _ = console.write_all(note.as_bytes());
            if let Some(file) = file.as_mut() {
                let _ = file.write_all(note.as_bytes());
            }
        }
    }
}

pub fn init(default_level: &str) {
    let filter = std::env::var("VICTORY_LOG")
        .or_else(|_| std::env::var("RUST_LOG"))
        .ok()
        .and_then(|v| EnvFilter::try_new(v).ok())
        .unwrap_or_else(|| EnvFilter::new(default_level));
    // (Opened again right after it was made: a virus scanner may hold a new
    // file for a moment, so a refusal is tried again a few times.)
    let open = |path: &std::ffi::OsString| {
        let mut tries = 0;
        loop {
            match std::fs::OpenOptions::new().create(true).append(true).open(path) {
                Ok(file) => return Some(file),
                Err(_) if tries < 20 => {
                    tries += 1;
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(e) => {
                    eprintln!("VICTORY_LOG_FILE: no log file ({e}); this run logs to this window only");
                    return None;
                }
            }
        }
    };
    let file = std::env::var_os("VICTORY_LOG_FILE").filter(|path| !path.is_empty()).and_then(|path| open(&path));
    let sync = std::env::var_os("VICTORY_LOG_SYNC").is_some_and(|v| v == "1");
    if !sync {
        let (queue, lines) = std::sync::mpsc::sync_channel::<(To, Vec<u8>)>(QUEUE);
        let has_file = file.is_some();
        let writer_file = file;
        let started = std::thread::Builder::new()
            .name("victory-log".to_owned())
            .spawn(move || write_lines(lines, writer_file))
            .is_ok();
        if started {
            let file_layer = has_file.then(|| {
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_ansi(false)
                    .with_writer(Queued { to: To::File, queue: queue.clone() })
            });
            let _ = tracing_subscriber::registry()
                .with(CAP)
                .with(filter)
                .with(tracing_subscriber::fmt::layer().with_target(true).with_writer(Queued { to: To::Console, queue }))
                .with(file_layer)
                .try_init();
            return;
        }
        // No thread for the lines: written where they are logged after all
        // (the file was handed to the thread that did not start).
        let file = std::env::var_os("VICTORY_LOG_FILE").filter(|path| !path.is_empty()).and_then(|path| open(&path));
        init_sync(filter, file);
        return;
    }
    init_sync(filter, file);
}

/// Lines written where they are logged (`VICTORY_LOG_SYNC=1`), as before.
fn init_sync(filter: EnvFilter, file: Option<std::fs::File>) {
    let file = file.map(|file| {
        tracing_subscriber::fmt::layer()
            .with_target(true)
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(file))
    });
    let _ = tracing_subscriber::registry()
        .with(CAP)
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_target(true).with_writer(std::io::stderr))
        .with(file)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::fmt::MakeWriter;

    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn full_and_disconnected_queues_drop_without_waiting() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        DROPPED.store(0, Ordering::Relaxed);
        let (queue, receiver) = std::sync::mpsc::sync_channel(1);
        let writer = Queued { to: To::File, queue };
        {
            let mut line = writer.make_writer();
            line.write_all(b"first\n").unwrap();
        }
        // There is deliberately no reader to make room. A blocking send
        // here would hang this test instead of completing the producer.
        {
            let mut line = writer.make_writer();
            line.write_all(b"overflow\n").unwrap();
        }
        assert_eq!(DROPPED.load(Ordering::Relaxed), 1);
        assert_eq!(receiver.recv().unwrap().1, b"first\n");
        drop(receiver);
        {
            let mut line = writer.make_writer();
            line.write_all(b"disconnected\n").unwrap();
        }
        assert_eq!(DROPPED.swap(0, Ordering::Relaxed), 2);
    }

    #[test]
    fn long_and_split_utf8_messages_stay_bounded_and_readable() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let (queue, receiver) = std::sync::mpsc::sync_channel(1);
        let writer = Queued { to: To::File, queue };
        let limit = MAX_LINE_BYTES - TRUNCATED.len();
        {
            let mut line = writer.make_writer();
            line.write_all(&vec![b'a'; limit - 1]).unwrap();
            line.write_all("é".as_bytes()).unwrap();
            line.write_all(&vec![b'x'; MAX_LINE_BYTES * 2]).unwrap();
        }
        let bytes = receiver.recv().unwrap().1;
        assert!(bytes.len() <= MAX_LINE_BYTES);
        assert!(bytes.ends_with(TRUNCATED));
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.starts_with(&"a".repeat(limit - 1)));
    }

    #[test]
    fn queued_file_messages_keep_their_order_and_bytes() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        DROPPED.store(0, Ordering::Relaxed);
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let file = tmp.reopen().unwrap();
        let (queue, receiver) = std::sync::mpsc::sync_channel(4);
        let writer = Queued { to: To::File, queue };
        for bytes in [b"first\n".as_slice(), "second é\n".as_bytes()] {
            let mut line = writer.make_writer();
            line.write_all(bytes).unwrap();
        }
        drop(writer);
        write_lines(receiver, Some(file));
        assert_eq!(std::fs::read(tmp.path()).unwrap(), "first\nsecond é\n".as_bytes());
    }
}
