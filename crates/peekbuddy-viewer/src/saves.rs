//! Saves of what the viewer remembers by itself (#660): the grid's toggles,
//! the column widths and the window.
//!
//! A save used to wait on the UI thread for the engine's answer (up to one
//! second) and, without an answer or without an engine, wrote
//! `settings.toml` itself, with an fsync, on the same thread: each click on
//! Compact or Details stalled a frame. Now a save sent to the engine is only
//! noted, its answer arrives with the other link events, and a save the
//! engine does not answer within [`SAVE_WAIT`] is written by a thread of its
//! own, as is every save while no engine runs. The thread writes in the
//! order the saves were made, so the last one wins.
//!
//! While saves are in flight, the next change starts from the settings the
//! last of them carries, not from the file: the file may not have them yet.
//! On close [`Saves::flush`] waits for the answers and the writes, so the
//! window's place reaches the file before the process ends.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use peekbuddy_core::settings::Settings;

/// How long a save waits for the engine before it writes the file itself.
pub const SAVE_WAIT: Duration = Duration::from_secs(1);

/// Writes the text of `settings.toml`; the error says why it failed.
pub type WriteFn = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;
/// Writes a line to the viewer's log.
pub type LogFn = Arc<dyn Fn(&str) + Send + Sync>;

/// The text of a save and what it changed, for the log.
type Text = (String, String);

/// A save sent to the engine, waiting for its answer.
#[derive(Debug)]
struct Waiting {
    tag: u64,
    text: String,
    what: String,
    due: Instant,
}

/// The saves in flight and the thread that writes the file.
pub struct Saves {
    write: WriteFn,
    log: LogFn,
    waiting: Vec<Waiting>,
    /// The settings of the newest save while saves are in flight.
    latest: Option<Settings>,
    writer: Option<(Sender<Text>, JoinHandle<()>)>,
    /// Writes handed to the thread and not done yet.
    writing: Arc<AtomicUsize>,
}

impl std::fmt::Debug for Saves {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Saves")
            .field("waiting", &self.waiting)
            .field("writing", &self.writing.load(Ordering::Acquire))
            .finish_non_exhaustive()
    }
}

impl Saves {
    /// Saves that write the file with `write` and log failures with `log`.
    #[must_use]
    pub fn new(write: WriteFn, log: LogFn) -> Self {
        Self {
            write,
            log,
            waiting: Vec::new(),
            latest: None,
            writer: None,
            writing: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Whether a save waits for the engine or for the writer thread.
    #[must_use]
    pub fn in_flight(&self) -> bool {
        !self.waiting.is_empty() || self.writing.load(Ordering::Acquire) > 0
    }

    /// The settings the next change starts from: those of the newest save
    /// while saves are in flight, else what `read` finds in the file.
    pub fn base(&mut self, read: impl FnOnce() -> Option<Settings>) -> Option<Settings> {
        if self.in_flight()
            && let Some(latest) = &self.latest
        {
            return Some(latest.clone());
        }
        self.latest = None;
        read()
    }

    /// Notes a save sent to the engine with `tag`, made at `now`.
    pub fn sent(&mut self, tag: u64, settings: Settings, text: String, what: &str, now: Instant) {
        self.latest = Some(settings);
        self.waiting.push(Waiting {
            tag,
            text,
            what: what.to_owned(),
            due: now + SAVE_WAIT,
        });
    }

    /// Writes a save on the writer thread: no engine runs.
    pub fn write(&mut self, settings: Settings, text: String, what: &str) {
        self.latest = Some(settings);
        self.hand_over(text, what.to_owned());
    }

    /// An answer of the engine. `true` when it was for a save; a refusal (a
    /// file edited by hand, one that does not load) is final and logged:
    /// only an engine that does not answer is written around.
    pub fn answered(&mut self, tag: u64, ok: bool, message: &str) -> bool {
        let Some(at) = self.waiting.iter().position(|save| save.tag == tag) else {
            return false;
        };
        let save = self.waiting.remove(at);
        if !ok {
            (self.log)(&format!("could not remember {}: {message}", save.what));
        }
        true
    }

    /// Writes the saves the engine did not answer by `now` to the file.
    /// The answer is when the next one is due, for a repaint then.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let (late, waiting): (Vec<Waiting>, Vec<Waiting>) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|save| save.due <= now);
        self.waiting = waiting;
        for save in late {
            self.hand_over(save.text, save.what);
        }
        self.waiting.iter().map(|save| save.due).min()
    }

    /// On close: waits for the engine's answers with `wait` (a tag and the
    /// time left, as `Link::wait_result`), writes what it did not answer, and
    /// waits for the writer thread.
    pub fn flush(&mut self, mut wait: impl FnMut(u64, Duration) -> Option<(bool, String)>) {
        for save in std::mem::take(&mut self.waiting) {
            let left = save.due.saturating_duration_since(Instant::now());
            match wait(save.tag, left) {
                Some((true, _)) => {}
                Some((false, message)) => {
                    (self.log)(&format!("could not remember {}: {message}", save.what));
                }
                None => self.hand_over(save.text, save.what),
            }
        }
        if let Some((sender, thread)) = self.writer.take() {
            drop(sender);
            let _ = thread.join();
        }
    }

    /// Hands a text to the writer thread, starting it when needed. If the
    /// thread cannot start, the text is written here.
    fn hand_over(&mut self, text: String, what: String) {
        if self.writer.is_none() {
            let (sender, texts) = mpsc::channel::<Text>();
            let (write, log, writing) = (
                Arc::clone(&self.write),
                Arc::clone(&self.log),
                Arc::clone(&self.writing),
            );
            let started = std::thread::Builder::new()
                .name(String::from("settings-save"))
                .spawn(move || {
                    for (text, what) in texts {
                        if let Err(error) = write(&text) {
                            log(&format!("could not remember {what}: {error}"));
                        }
                        writing.fetch_sub(1, Ordering::AcqRel);
                    }
                });
            if let Ok(thread) = started {
                self.writer = Some((sender, thread));
            }
        }
        self.writing.fetch_add(1, Ordering::AcqRel);
        let handed = match &self.writer {
            Some((sender, _)) => sender.send((text, what)).map_err(|error| error.0),
            None => Err((text, what)),
        };
        if let Err((text, what)) = handed {
            self.writing.fetch_sub(1, Ordering::AcqRel);
            if let Err(error) = (self.write)(&text) {
                (self.log)(&format!("could not remember {what}: {error}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// What a fake file or log holds, one entry per write.
    type Lines = Arc<Mutex<Vec<String>>>;

    /// Saves whose file is a list of the texts written, each write taking
    /// `slow`, and whose log is a list of lines.
    fn saves(slow: Duration) -> (Saves, Lines, Lines) {
        let file = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::new(Mutex::new(Vec::new()));
        let (to_file, to_log) = (Arc::clone(&file), Arc::clone(&log));
        let saves = Saves::new(
            Arc::new(move |text: &str| {
                std::thread::sleep(slow);
                to_file.lock().unwrap().push(text.to_owned());
                Ok(())
            }),
            Arc::new(move |line: &str| to_log.lock().unwrap().push(line.to_owned())),
        );
        (saves, file, log)
    }

    fn compact(on: bool) -> Settings {
        let mut settings = Settings::default();
        settings.viewer.compact = on;
        settings
    }

    #[test]
    fn a_save_the_engine_answers_writes_nothing() {
        let (mut saves, file, log) = saves(Duration::ZERO);
        let now = Instant::now();
        saves.sent(7, compact(true), String::from("a"), "the compact view", now);
        assert!(saves.in_flight());
        assert!(
            !saves.answered(8, true, "saved"),
            "another command's answer"
        );
        assert!(saves.answered(7, true, "saved"));
        assert!(!saves.in_flight());
        assert_eq!(saves.tick(now + 2 * SAVE_WAIT), None);
        saves.flush(|_, _| None);
        assert!(file.lock().unwrap().is_empty());
        assert!(log.lock().unwrap().is_empty());
    }

    #[test]
    fn a_save_the_engine_does_not_answer_is_written_after_the_wait() {
        let (mut saves, file, _) = saves(Duration::ZERO);
        let now = Instant::now();
        saves.sent(1, compact(true), String::from("a"), "the compact view", now);
        assert_eq!(saves.tick(now), Some(now + SAVE_WAIT), "not yet");
        assert_eq!(saves.tick(now + SAVE_WAIT), None);
        // A late answer changes nothing any more.
        assert!(!saves.answered(1, true, "saved"));
        saves.flush(|_, _| None);
        assert_eq!(*file.lock().unwrap(), ["a"]);
    }

    #[test]
    fn a_refusal_is_final_and_logged() {
        let (mut saves, file, log) = saves(Duration::ZERO);
        saves.sent(
            3,
            compact(true),
            String::from("a"),
            "the columns",
            Instant::now(),
        );
        assert!(saves.answered(3, false, "settings.toml was changed outside PeekBuddy"));
        saves.flush(|_, _| None);
        assert!(file.lock().unwrap().is_empty());
        assert_eq!(
            *log.lock().unwrap(),
            ["could not remember the columns: settings.toml was changed outside PeekBuddy"]
        );
    }

    /// #660: a slow disk does not hold the caller, and the writes keep their
    /// order.
    #[test]
    fn without_an_engine_the_file_is_written_off_the_calling_thread_in_order() {
        let (mut saves, file, _) = saves(Duration::from_millis(200));
        let began = Instant::now();
        saves.write(compact(true), String::from("a"), "the compact view");
        saves.write(compact(false), String::from("b"), "the compact view");
        assert!(
            began.elapsed() < Duration::from_millis(100),
            "{:?}",
            began.elapsed()
        );
        assert!(saves.in_flight());
        saves.flush(|_, _| None);
        assert!(!saves.in_flight());
        assert_eq!(*file.lock().unwrap(), ["a", "b"]);
    }

    /// While a save is in flight, the next change starts from it, not from
    /// a file that does not have it yet.
    #[test]
    fn the_next_change_starts_from_the_save_in_flight() {
        let (mut saves, _, _) = saves(Duration::ZERO);
        let from_file = || Some(compact(false));
        assert_eq!(saves.base(from_file), Some(compact(false)));
        saves.sent(
            1,
            compact(true),
            String::new(),
            "the compact view",
            Instant::now(),
        );
        assert_eq!(saves.base(from_file), Some(compact(true)));
        saves.answered(1, true, "saved");
        assert_eq!(saves.base(from_file), Some(compact(false)));
    }

    #[test]
    fn flush_waits_for_answers_and_writes_what_got_none() {
        let (mut saves, file, log) = saves(Duration::ZERO);
        let now = Instant::now();
        saves.sent(1, compact(true), String::from("a"), "the window", now);
        saves.sent(2, compact(true), String::from("b"), "the window", now);
        saves.sent(3, compact(true), String::from("c"), "the window", now);
        let mut asked = Vec::new();
        saves.flush(|tag, left| {
            asked.push(tag);
            assert!(left <= SAVE_WAIT);
            match tag {
                1 => Some((true, String::from("saved"))),
                2 => Some((false, String::from("no"))),
                _ => None,
            }
        });
        assert_eq!(asked, [1, 2, 3]);
        assert_eq!(*file.lock().unwrap(), ["c"]);
        assert_eq!(*log.lock().unwrap(), ["could not remember the window: no"]);
    }
}
