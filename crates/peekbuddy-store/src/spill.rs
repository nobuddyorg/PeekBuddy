//! The spill files: where batches go when the writer cannot keep up (#52).
//!
//! When the ring passes its high-water mark all new batches are appended to a
//! file here instead, and the writer replays them in order once the ring is
//! empty, so id order is preserved. A file starts with a header, `PBSP` and a
//! `u32` generation. Each record is `u32 LE length | u32 LE CRC-32 | payload`;
//! the payload is the batch in the event wire format.
//!
//! The writer commits the generation and the offset it has replayed up to in
//! the same transaction as the replayed rows (`meta.spill_gen`,
//! `meta.spill_offset`): everything before that position is in the database or
//! counted lost, everything behind it is not. Three rules keep that true
//! through a crash at any point:
//!
//! - Every generation has a file of its own, `spill-<generation>.bin`, and a
//!   generation is never used twice. A file of an earlier run is replayed and
//!   never appended to.
//! - A file is removed only after a position behind it was committed
//!   ([`Spill::committed`]). One that cannot be removed is before the
//!   position and is not replayed again.
//! - What cannot be read (a torn tail after a crash in the middle of an
//!   append, damage, a file that stays unreadable) is given up as a whole
//!   from the first bad record on ([`Spill::given_up`]). The loss is counted
//!   when the position behind it is committed; until then the file stays as it
//!   is, so a crash does not hide it.

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use peekbuddy_core::event::wire::{self, MAX_ENCODED_LEN};
use peekbuddy_core::event::{Event, MAX_NAME_UNITS, NameArena};

use crate::batch::Batch;

/// The one spill file of versions that had no file per generation; one they
/// left is still replayed.
const OLD_NAME: &str = "spill.bin";

/// Magic bytes at the start of the file.
const MAGIC: &[u8; 4] = b"PBSP";
/// Magic and generation.
const HEADER_LEN: u64 = 8;

/// How long the files of a previous run are tried to be read before they are
/// given up, and the pause between two attempts: another program (a virus
/// scanner) may hold one for a moment. The start waits for it.
const OPEN_PATIENCE: Duration = Duration::from_secs(1);
const OPEN_PAUSE: Duration = Duration::from_millis(50);

/// How often a file is tried to be removed, and the pause after each.
const REMOVE_ATTEMPTS: u32 = 5;
const REMOVE_PAUSE: Duration = Duration::from_millis(20);

/// The offset behind everything a file can hold, as the database stores it.
const BEHIND_ALL: u64 = i64::MAX.cast_unsigned();

/// How far the generation is moved on when a file may be there whose
/// generation is not known: a run uses one per spill, far fewer than this.
const UNKNOWN_FILES: u32 = 1 << 16;

/// Largest payload of one record; a bigger length is corruption.
const MAX_PAYLOAD: usize = 64 * 1024 * 1024;

#[expect(clippy::cast_possible_truncation, reason = "the index is below 256")]
const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut crc = index as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[index] = crc;
        index += 1;
    }
    table
}

static CRC_TABLE: [u32; 256] = crc_table();

/// CRC-32 (IEEE 802.3) of `bytes`.
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, byte| {
        let index = usize::from((crc ^ u32::from(*byte)).to_le_bytes()[0]);
        CRC_TABLE.get(index).copied().unwrap_or(0) ^ (crc >> 8)
    })
}

/// Encodes `batch` as a payload appended to `out`.
///
/// # Errors
///
/// A message when an event or name cannot be encoded.
pub fn encode_batch(batch: &Batch, scratch: &mut Vec<u8>, out: &mut Vec<u8>) -> Result<(), String> {
    out.extend_from_slice(&u32::try_from(batch.len()).unwrap_or(u32::MAX).to_le_bytes());
    scratch.resize(MAX_ENCODED_LEN, 0);
    for (event, name) in batch.iter() {
        let used = wire::encode(event, name, scratch).map_err(|error| format!("{error:?}"))?;
        out.extend_from_slice(scratch.get(..used).unwrap_or_default());
    }
    Ok(())
}

/// Decodes a payload into `into` (cleared first). A batch that is too small
/// for the record is replaced: a very long name travels in a batch of its own
/// size (#622).
///
/// # Errors
///
/// A message for a truncated or invalid payload.
pub fn decode_batch(payload: &[u8], into: &mut Batch) -> Result<(), String> {
    into.clear();
    let count = payload
        .first_chunk::<4>()
        .map(|bytes| u32::from_le_bytes(*bytes))
        .ok_or("payload too short")? as usize;
    let mut at = 4;
    let mut arena = NameArena::with_capacity(MAX_NAME_UNITS);
    for _ in 0..count {
        arena.reset();
        let rest = payload.get(at..).ok_or("truncated record")?;
        let (event, used): (Event, usize) =
            wire::decode(rest, &mut arena).map_err(|error| format!("{error:?}"))?;
        let name = arena.get(event.name).unwrap_or_default();
        if into.push(event, name).is_err() {
            // Neither the events nor the units can be more than the bytes.
            let mut larger = Batch::with_capacity(
                count.min(payload.len()).max(256),
                payload.len().max(16 * 1024),
            );
            larger.absorb(into);
            larger
                .push(event, name)
                .map_err(|full| format!("batch full: {full:?}"))?;
            *into = larger;
        }
        at += used;
    }
    Ok(())
}

/// Fills `buffer` from `file`. `false` when the file ends first; an error is
/// one of reading, which says nothing about what the file holds.
fn read_whole(file: &mut File, buffer: &mut [u8]) -> std::io::Result<bool> {
    match file.read_exact(buffer) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Ok(false),
        Err(error) => Err(error),
    }
}

/// The name of the file of `generation`. The numbers sort like the text.
fn file_name(generation: u32) -> String {
    format!("spill-{generation:010}.bin")
}

/// The spill files in `dir` that carry their generation in the name.
fn numbered(dir: &Path) -> std::io::Result<Vec<(u32, PathBuf)>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let generation = name
            .to_str()
            .and_then(|name| name.strip_prefix("spill-")?.strip_suffix(".bin"))
            .and_then(|digits| digits.parse().ok());
        if let Some(generation) = generation {
            files.push((generation, entry.path()));
        }
    }
    files.sort_unstable();
    Ok(files)
}

/// What the start of a file says.
struct Contents {
    /// The generation in the header; `None` when it is not a whole header of
    /// ours.
    generation: Option<u32>,
    length: u64,
}

fn header_of(file: &mut File) -> std::io::Result<Contents> {
    let length = file.metadata()?.len();
    let mut header = [0u8; 8];
    let ours = read_whole(file, &mut header)? && header.starts_with(MAGIC);
    let [_, _, _, _, g0, g1, g2, g3] = header;
    Ok(Contents {
        generation: ours.then_some(u32::from_le_bytes([g0, g1, g2, g3])),
        length,
    })
}

/// Runs `read` until it works or `until` has passed.
fn patiently<T>(
    until: Instant,
    mut read: impl FnMut() -> std::io::Result<T>,
) -> std::io::Result<T> {
    loop {
        match read() {
            Err(error)
                if error.kind() != std::io::ErrorKind::NotFound && Instant::now() < until =>
            {
                std::thread::sleep(OPEN_PAUSE);
            }
            result => return result,
        }
    }
}

/// The offset just after the last whole record that starts at or after
/// `from`, in a file of `end` bytes: `end` when every record is whole.
fn whole_records(file: &mut File, from: u64, end: u64) -> std::io::Result<u64> {
    let mut at = from;
    let mut payload = Vec::new();
    let mut batch = Batch::standard();
    while at < end {
        file.seek(SeekFrom::Start(at))?;
        let mut header = [0u8; 8];
        if at + 8 > end || !read_whole(file, &mut header)? {
            break;
        }
        let [l0, l1, l2, l3, c0, c1, c2, c3] = header;
        let length = u32::from_le_bytes([l0, l1, l2, l3]) as usize;
        let crc = u32::from_le_bytes([c0, c1, c2, c3]);
        if length > MAX_PAYLOAD || at + 8 + length as u64 > end {
            break;
        }
        payload.resize(length, 0);
        if !read_whole(file, &mut payload)?
            || crc32(&payload) != crc
            || decode_batch(&payload, &mut batch).is_err()
        {
            break;
        }
        at += 8 + length as u64;
    }
    Ok(at)
}

/// The rest of a file that is not replayed ([`Spill::given_up`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GivenUp {
    /// Records in it that this run had appended (0 when the file is of a
    /// previous run).
    pub own: u64,
    /// The position behind everything in it, for the database.
    pub position: (u32, u64),
}

/// One spill file.
#[derive(Debug)]
struct Part {
    path: PathBuf,
    generation: u32,
    /// Where the next record is read from.
    read_pos: u64,
    /// The end of the last whole record.
    end: u64,
    /// Whether this run writes it.
    own: bool,
    /// Records appended by this run and not yet replayed.
    waiting: u64,
    /// Nothing behind `end` is replayed, and the loss is not committed yet.
    given_up: bool,
}

impl Part {
    const fn has_pending(&self) -> bool {
        self.end > self.read_pos
    }
}

/// The spill files of one data directory.
#[derive(Debug)]
pub struct Spill {
    dir: PathBuf,
    /// Oldest first: the first is being replayed, the last is written while
    /// `append` is there.
    parts: VecDeque<Part>,
    /// The generation of the next file.
    next: u32,
    append: Option<File>,
    read: Option<File>,
    /// The last position that was committed.
    committed: (u32, u64),
    torn: u64,
    /// Reads that failed since the last one that worked.
    read_failures: u32,
    scratch: Vec<u8>,
    payload: Vec<u8>,
}

impl Spill {
    /// Opens the spill directory `dir` (created if needed).
    ///
    /// `last_gen` and `consumed` are the position the database says it has
    /// replayed up to (generation and byte offset). The file of that
    /// generation resumes after `consumed`, newer ones are replayed from
    /// their start, older ones are removed.
    ///
    /// A file that stays unreadable is given up ([`Spill::given_up`]): an
    /// engine that does not start loses more than the file holds.
    ///
    /// # Errors
    ///
    /// The I/O error from creating the directory.
    pub fn open(dir: &Path, last_gen: u32, consumed: u64) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let mut spill = Self {
            dir: dir.to_path_buf(),
            parts: VecDeque::new(),
            next: last_gen.saturating_add(1),
            append: None,
            read: None,
            committed: (last_gen, consumed),
            torn: 0,
            read_failures: 0,
            scratch: Vec::new(),
            payload: Vec::new(),
        };
        let until = Instant::now() + OPEN_PATIENCE;
        let numbered = patiently(until, || numbered(dir));
        let mut unknown = numbered.is_err();
        let mut files = numbered.unwrap_or_default();
        let old = dir.join(OLD_NAME);
        match patiently(until, || header_of(&mut File::open(&old)?)) {
            Ok(Contents {
                generation: Some(generation),
                ..
            }) => files.push((generation, old)),
            Ok(Contents { length, .. }) => {
                spill.torn += length;
                unknown = true;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            // Counted at an earlier start: nothing else moves the generation
            // that far.
            Err(_) if last_gen > UNKNOWN_FILES => {}
            Err(_) => unknown = true,
        }
        files.sort_unstable();
        for (generation, path) in files {
            spill.next = spill.next.max(generation.saturating_add(1));
            if let Some(part) = spill.inspect(path, generation, (last_gen, consumed), until) {
                spill.parts.push_back(part);
            }
        }
        if unknown {
            // There may be a file, and nothing says of which generation: the
            // new ones begin far behind it, so that it does not come back
            // after them once it can be read.
            let generation = spill.next.saturating_add(UNKNOWN_FILES);
            spill.next = generation.saturating_add(1);
            spill.parts.push_back(Part {
                path: dir.join(OLD_NAME),
                generation,
                read_pos: 0,
                end: 0,
                own: false,
                waiting: 0,
                given_up: true,
            });
        }
        Ok(spill)
    }

    /// Checks every record of a file of a previous run that is not replayed
    /// yet. `None` when there is nothing left to do with it.
    fn inspect(
        &mut self,
        path: PathBuf,
        generation: u32,
        (last_gen, consumed): (u32, u64),
        until: Instant,
    ) -> Option<Part> {
        // One that is locked is not opened for nothing.
        let done = generation < last_gen
            || generation == last_gen
                && (consumed == BEHIND_ALL
                    || std::fs::metadata(&path).is_ok_and(|meta| meta.len() == consumed));
        let checked = if done {
            Ok(None)
        } else {
            patiently(until, || {
                let mut file = File::open(&path)?;
                let Contents {
                    generation: header,
                    length,
                } = header_of(&mut file)?;
                let from = if generation == last_gen { consumed } else { 0 };
                if length == HEADER_LEN && header.is_some() && from <= length {
                    return Ok(None);
                }
                // The database has more of it than there is: the rest was cut.
                if header != Some(generation) || from > length {
                    return Ok(Some((0, 0, length)));
                }
                let from = from.max(HEADER_LEN);
                Ok(Some((
                    from,
                    whole_records(&mut file, from, length)?,
                    length,
                )))
            })
        };
        let (read_pos, end, length) = match checked {
            Ok(Some(found)) => found,
            Ok(None) => {
                // Replayed or counted lost, and the file could not be removed
                // then, or a crash came first.
                let _ = std::fs::remove_file(&path);
                return None;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Err(_) => (0, 0, 0),
        };
        self.torn += length - end;
        Some(Part {
            path,
            generation,
            read_pos,
            end,
            own: false,
            waiting: 0,
            given_up: end < length || length == 0,
        })
    }

    /// Bytes in the files of previous runs that are not replayed, because a
    /// record was not whole (a crash in the middle of an append) or damaged.
    /// 0 when all were whole.
    #[must_use]
    pub const fn torn_bytes(&self) -> u64 {
        self.torn
    }

    /// The generation of the file being replayed, or of the next one.
    #[must_use]
    pub fn generation(&self) -> u32 {
        self.parts.front().map_or(self.next, |part| part.generation)
    }

    /// Whether records wait to be replayed.
    #[must_use]
    pub fn has_pending(&self) -> bool {
        self.parts.iter().any(Part::has_pending)
    }

    /// Where the next record is read from (bytes from the start of the file
    /// being replayed).
    #[must_use]
    pub fn position(&self) -> u64 {
        self.parts.front().map_or(0, |part| part.read_pos)
    }

    /// Whether the file being replayed was written by this run.
    #[must_use]
    pub fn is_own(&self) -> bool {
        self.parts.front().is_none_or(|part| part.own)
    }

    /// How many reads in a row failed ([`Spill::next`] returned an error).
    #[must_use]
    pub const fn read_failures(&self) -> u32 {
        self.read_failures
    }

    /// Gives up on what is not replayed yet of the file being replayed,
    /// because it is damaged or cannot be read. Records that are appended
    /// from now on go into a new file.
    pub fn give_up(&mut self) {
        self.read = None;
        self.read_failures = 0;
        if self.parts.len() == 1 {
            self.append = None;
        }
        if let Some(part) = self.parts.front_mut() {
            part.end = part.read_pos;
            part.given_up = true;
        }
    }

    /// What is lost with the file being replayed, once everything before the
    /// damage has been. Its position has to be committed: only then the next
    /// file follows ([`Spill::committed`]).
    #[must_use]
    pub fn given_up(&self) -> Option<GivenUp> {
        self.parts
            .front()
            .filter(|part| part.given_up && !part.has_pending())
            .map(|part| GivenUp {
                own: part.waiting,
                position: (part.generation, BEHIND_ALL),
            })
    }

    /// Everything before `position` (generation and offset) is in the
    /// database or counted there as lost: the files before it are removed.
    /// The file that is being written stays, see [`Spill::finish`].
    pub fn committed(&mut self, position: (u32, u64)) {
        self.committed = position;
        self.release();
    }

    /// Removes the first files as long as they are before the committed
    /// position and not written any more.
    fn release(&mut self) {
        let (generation, offset) = self.committed;
        while let Some(part) = self.parts.front() {
            let behind = part.generation < generation
                || part.generation == generation
                    && (offset == BEHIND_ALL || !part.given_up && offset >= part.end);
            if !behind || self.parts.len() == 1 && self.append.is_some() {
                return;
            }
            self.remove_first();
        }
    }

    /// Goes back to `position` in the file being replayed, where `records`
    /// records read since then begin: they were not committed and stay for
    /// the next start.
    pub fn rewind(&mut self, position: u64, records: u64) {
        if let Some(part) = self.parts.front_mut() {
            if part.own {
                part.waiting += records;
            }
            part.read_pos = position;
        }
    }

    /// Bytes written and not yet replayed.
    #[must_use]
    pub fn pending_bytes(&self) -> u64 {
        self.parts.iter().map(|part| part.end - part.read_pos).sum()
    }

    /// Appends `batch` as one record.
    ///
    /// # Errors
    ///
    /// The I/O error (a full disk): the caller then reports a gap.
    pub fn append(&mut self, batch: &Batch) -> std::io::Result<()> {
        self.append_group(std::slice::from_ref(batch))
    }

    /// Appends `batches` as one record each with a single sync: the sync is
    /// the cost of a spill, and the replay waits for the lock meanwhile.
    ///
    /// # Errors
    ///
    /// The I/O error (a full disk): none of the group is then in a file.
    pub fn append_group(&mut self, batches: &[Batch]) -> std::io::Result<()> {
        let mut bytes: Vec<u8> = Vec::new();
        if self.append.is_none() {
            let (generation, path, file) = self.create()?;
            bytes.extend_from_slice(MAGIC);
            bytes.extend_from_slice(&generation.to_le_bytes());
            self.append = Some(file);
            self.parts.push_back(Part {
                path,
                generation,
                read_pos: HEADER_LEN,
                end: 0,
                own: true,
                waiting: 0,
                given_up: false,
            });
        }
        let written = self.write_records(batches, &mut bytes);
        let Some(part) = self.parts.back_mut() else {
            return written;
        };
        if let Err(error) = written {
            // Half a record may be there: nothing is appended behind it, the
            // next record begins a new file.
            self.append = None;
            if part.end == 0 {
                let _ = std::fs::remove_file(&part.path);
                self.parts.pop_back();
            } else {
                // Not needed for the replay of this run: a later one would
                // take the rest for a loss of its own.
                let _ = OpenOptions::new()
                    .write(true)
                    .open(&part.path)
                    .and_then(|file| file.set_len(part.end));
            }
            // If the file is replayed, its space may be what is missing.
            self.release();
            return Err(error);
        }
        part.end += bytes.len() as u64;
        part.waiting += batches.len() as u64;
        // The file before a new one may be replayed already.
        self.release();
        Ok(())
    }

    /// Begins the file of the next generation that has none.
    fn create(&mut self) -> std::io::Result<(u32, PathBuf, File)> {
        loop {
            let generation = self.next;
            let path = self.dir.join(file_name(generation));
            let made = OpenOptions::new().append(true).create_new(true).open(&path);
            match made {
                Err(error)
                    if error.kind() == std::io::ErrorKind::AlreadyExists
                        && generation < u32::MAX =>
                {
                    self.next = generation + 1;
                }
                Err(error) => return Err(error),
                Ok(file) => {
                    self.next = generation.saturating_add(1);
                    return Ok((generation, path, file));
                }
            }
        }
    }

    /// Writes `batches` behind what `bytes` holds already.
    fn write_records(&mut self, batches: &[Batch], bytes: &mut Vec<u8>) -> std::io::Result<()> {
        for batch in batches {
            self.payload.clear();
            encode_batch(batch, &mut self.scratch, &mut self.payload)
                .map_err(std::io::Error::other)?;
            bytes.extend_from_slice(
                &u32::try_from(self.payload.len())
                    .unwrap_or(u32::MAX)
                    .to_le_bytes(),
            );
            bytes.extend_from_slice(&crc32(&self.payload).to_le_bytes());
            bytes.extend_from_slice(&self.payload);
        }
        self.append.as_mut().map_or(Ok(()), |file| {
            file.write_all(bytes)?;
            file.sync_data()
        })
    }

    /// Reads the next record into `into` and returns the offset just after it.
    /// `Ok(None)` when the file being replayed has no more: the next one
    /// follows once this one is committed ([`Spill::committed`]). A damaged
    /// record ends the file too, see [`Spill::given_up`].
    ///
    /// # Errors
    ///
    /// The I/O error from reading. The record is still there: the next call
    /// opens the file again and reads the same one.
    pub fn next(&mut self, into: &mut Batch) -> std::io::Result<Option<u64>> {
        let Some(part) = self.parts.front_mut().filter(|part| part.has_pending()) else {
            return Ok(None);
        };
        match read_record(part, &mut self.read, &mut self.payload, into) {
            Ok(Some(after)) => {
                part.waiting = part.waiting.saturating_sub(1);
                part.read_pos = after;
                self.read_failures = 0;
                Ok(Some(after))
            }
            Ok(None) => {
                self.give_up();
                Ok(None)
            }
            Err(error) => {
                self.read = None;
                self.read_failures = self.read_failures.saturating_add(1);
                Err(error)
            }
        }
    }

    /// Removes all files, once everything in them is replayed and committed:
    /// the next spill begins a new one. Does nothing while records wait.
    pub fn finish(&mut self) {
        if self.has_pending() {
            return;
        }
        self.append = None;
        while !self.parts.is_empty() {
            self.remove_first();
        }
    }

    fn remove_first(&mut self) {
        self.read = None;
        self.read_failures = 0;
        if let Some(part) = self.parts.pop_front() {
            // One that stays is before the committed position: the next start
            // removes it.
            for _ in 0..REMOVE_ATTEMPTS {
                match std::fs::remove_file(&part.path) {
                    Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                        std::thread::sleep(REMOVE_PAUSE);
                    }
                    _ => break,
                }
            }
        }
    }
}

/// The record at the read position of `part` and the offset after it; `None`
/// when it is not a whole one.
fn read_record(
    part: &Part,
    open: &mut Option<File>,
    payload: &mut Vec<u8>,
    into: &mut Batch,
) -> std::io::Result<Option<u64>> {
    let file = match open {
        Some(file) => file,
        None => open.insert(File::open(&part.path)?),
    };
    file.seek(SeekFrom::Start(part.read_pos))?;
    let mut header = [0u8; 8];
    if !read_whole(file, &mut header)? {
        return Ok(None);
    }
    let [l0, l1, l2, l3, c0, c1, c2, c3] = header;
    let length = u32::from_le_bytes([l0, l1, l2, l3]) as usize;
    let crc = u32::from_le_bytes([c0, c1, c2, c3]);
    let after = part.read_pos + 8 + length as u64;
    if length > MAX_PAYLOAD || after > part.end {
        return Ok(None);
    }
    payload.resize(length, 0);
    if !read_whole(file, payload)? || crc32(payload) != crc || decode_batch(payload, into).is_err()
    {
        return Ok(None);
    }
    Ok(Some(after))
}

#[cfg(test)]
#[expect(clippy::indexing_slicing, reason = "tests index fixed buffers")]
mod tests {
    use std::io::Write as _;

    use super::{BEHIND_ALL, GivenUp, OLD_NAME, Spill, file_name, whole_records};
    use super::{crc32, decode_batch, encode_batch};
    use crate::batch::Batch;
    use crate::batch::tests::{event, units};

    fn dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pb-spill-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn batch(first: u64, count: u64) -> Batch {
        let mut batch = Batch::with_capacity(64, 4096);
        for ts in first..first + count {
            batch
                .push(event(ts, 0), &units(&format!("dir\\file{ts}.txt")))
                .unwrap();
        }
        batch
    }

    /// Bytes one record of `batch` takes in the file.
    fn record_len(batch: &Batch) -> usize {
        let mut payload = Vec::new();
        encode_batch(batch, &mut Vec::new(), &mut payload).unwrap();
        8 + payload.len()
    }

    /// Reads everything, and commits what is read when another file follows.
    fn collect(spill: &mut Spill) -> Vec<(u64, Vec<u16>)> {
        let mut out = Vec::new();
        let mut into = Batch::with_capacity(64, 4096);
        loop {
            while spill.next(&mut into).unwrap().is_some() {
                out.extend(into.iter().map(|(e, n)| (e.ts, n.to_vec())));
            }
            if !spill.has_pending() {
                return out;
            }
            let read = (spill.generation(), spill.position());
            spill.committed(spill.given_up().map_or(read, |file| file.position));
        }
    }

    fn stamps(spill: &mut Spill) -> Vec<u64> {
        collect(spill).into_iter().map(|(ts, _)| ts).collect()
    }

    /// The file of `generation`.
    fn file(dir: &std::path::Path, generation: u32) -> std::path::PathBuf {
        dir.join(file_name(generation))
    }

    fn files(dir: &std::path::Path) -> usize {
        std::fs::read_dir(dir).unwrap().count()
    }

    #[test]
    fn the_crc_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn a_batch_survives_encoding() {
        let original = batch(1, 5);
        let (mut scratch, mut payload) = (Vec::new(), Vec::new());
        encode_batch(&original, &mut scratch, &mut payload).unwrap();
        let mut copy = Batch::with_capacity(64, 4096);
        decode_batch(&payload, &mut copy).unwrap();
        let a: Vec<_> = original
            .iter()
            .map(|(e, n)| (e.ts, e.file_id, n.to_vec()))
            .collect();
        let b: Vec<_> = copy
            .iter()
            .map(|(e, n)| (e.ts, e.file_id, n.to_vec()))
            .collect();
        assert_eq!(a, b);
        assert!(decode_batch(&payload[..payload.len() - 3], &mut copy).is_err());
        assert!(decode_batch(&[1], &mut copy).is_err());
    }

    #[test]
    fn records_replay_in_order_and_the_file_is_removed_when_finished() {
        let dir = dir("order");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        assert!(!spill.has_pending());
        for first in [1, 11, 21] {
            spill.append(&batch(first, 10)).unwrap();
        }
        assert!(spill.has_pending());
        let ts: Vec<u64> = stamps(&mut spill);
        assert_eq!(ts, (1..=30).collect::<Vec<_>>());
        assert!(!spill.has_pending());
        spill.finish();
        assert!(!file(&dir, 1).exists());
        spill.append(&batch(100, 1)).unwrap();
        assert_eq!(collect(&mut spill).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_from_a_previous_run_is_replayed_after_a_restart() {
        let dir = dir("restart");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 3)).unwrap();
        drop(spill);
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        assert!(again.has_pending());
        assert_eq!(collect(&mut again).len(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_torn_tail_ends_the_replay_at_the_last_whole_record() {
        let dir = dir("torn");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 4)).unwrap();
        spill.append(&batch(5, 4)).unwrap();
        drop(spill);
        let path = file(&dir, 1);
        let whole = std::fs::read(&path).unwrap();
        // A crash in the middle of the second record.
        std::fs::write(&path, &whole[..whole.len() - 10]).unwrap();
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        let ts: Vec<u64> = stamps(&mut again);
        assert_eq!(ts, [1, 2, 3, 4]);
        assert!(!again.has_pending());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A crash between the start and the commit of the loss must not hide it.
    #[test]
    fn a_torn_tail_stays_until_its_loss_is_committed() {
        let dir = dir("torn-stays");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 4)).unwrap();
        spill.append(&batch(5, 4)).unwrap();
        drop(spill);
        let path = file(&dir, 1);
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, &whole[..whole.len() - 10]).unwrap();
        let torn = (record_len(&batch(5, 4)) - 10) as u64;
        let lost = GivenUp {
            own: 0,
            position: (1, BEHIND_ALL),
        };
        for _ in 0..2 {
            let mut again = Spill::open(&dir, 0, 0).unwrap();
            assert_eq!((again.torn_bytes(), again.given_up()), (torn, None));
            assert_eq!(stamps(&mut again), [1, 2, 3, 4]);
            assert_eq!(again.given_up(), Some(lost));
            // The rows are committed, the loss is not.
            again.committed((1, again.position()));
            assert_eq!(again.given_up(), Some(lost));
            assert!(path.exists());
        }
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        again.committed(lost.position);
        assert_eq!((again.given_up(), again.generation()), (None, 2));
        assert!(!path.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn batches_appended_after_a_torn_tail_are_not_lost_with_it() {
        let dir = dir("torn-append");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 3)).unwrap();
        spill.append(&batch(4, 3)).unwrap();
        drop(spill);
        let path = file(&dir, 1);
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, &whole[..whole.len() - 5]).unwrap();
        // The next run spills before it has replayed the old file.
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        again.append(&batch(100, 2)).unwrap();
        let ts: Vec<u64> = stamps(&mut again);
        assert_eq!(ts, [1, 2, 3, 100, 101]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_with_a_wrong_checksum_ends_the_file_there() {
        let dir = dir("torn-crc");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 2)).unwrap();
        spill.append(&batch(3, 2)).unwrap();
        spill.append(&batch(5, 2)).unwrap();
        drop(spill);
        let path = file(&dir, 1);
        let mut bytes = std::fs::read(&path).unwrap();
        // Flip a payload byte of the middle record.
        let first = record_len(&batch(1, 2));
        bytes[8 + first + 12] ^= 0xFF;
        std::fs::write(&path, &bytes).unwrap();
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        assert!(again.torn_bytes() > 0);
        let ts: Vec<u64> = stamps(&mut again);
        assert_eq!(ts, [1, 2]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_partial_record_header_is_a_torn_tail() {
        let dir = dir("torn-header");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 2)).unwrap();
        drop(spill);
        let path = file(&dir, 1);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice(&[9, 0, 0]);
        std::fs::write(&path, &bytes).unwrap();
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        assert_eq!(again.torn_bytes(), 3);
        assert_eq!(collect(&mut again).len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_without_a_whole_header_is_given_up_and_reported() {
        let dir = dir("torn-magic");
        for (name, bytes) in [
            (file_name(1), &b"PBS"[..]),
            (file_name(1), b"garbage-not-a-spill"),
            (file_name(1), b""),
            // The name says another generation than the header.
            (file_name(1), b"PBSP\x07\0\0\0 and records"),
            (String::from(OLD_NAME), b"PBS"),
            (String::from(OLD_NAME), b"garbage-not-a-spill"),
        ] {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(&name), bytes).unwrap();
            let mut spill = Spill::open(&dir, 0, 0).unwrap();
            assert_eq!(spill.torn_bytes(), bytes.len() as u64, "{name}");
            assert!(!spill.has_pending());
            let lost = spill.given_up().unwrap();
            spill.committed(lost.position);
            assert_eq!((spill.given_up(), files(&dir)), (None, 0), "{name}");
            // What is spilled next is behind it.
            spill.append(&batch(1, 2)).unwrap();
            drop(spill);
            let mut again = Spill::open(&dir, lost.position.0, lost.position.1).unwrap();
            assert_eq!(stamps(&mut again), [1, 2]);
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn replay_resumes_after_the_position_the_database_recorded() {
        let dir = dir("resume");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        for first in [1, 11, 21] {
            spill.append(&batch(first, 10)).unwrap();
        }
        let generation = spill.generation();
        let mut into = Batch::with_capacity(64, 4096);
        let after_first = spill.next(&mut into).unwrap().unwrap();
        drop(spill);
        // Same generation: skip what the database already has.
        let mut again = Spill::open(&dir, generation, after_first).unwrap();
        assert_eq!(stamps(&mut again), (11..=30).collect::<Vec<_>>());
        // A database that knows an older generation replays the whole file.
        let mut fresh = Spill::open(&dir, generation - 1, after_first).unwrap();
        assert_eq!(collect(&mut fresh).len(), 30);
        // A database that already consumed the whole file replays nothing.
        let len = std::fs::metadata(file(&dir, generation)).unwrap().len();
        let mut done = Spill::open(&dir, generation, len).unwrap();
        assert!(!done.has_pending());
        assert_eq!(collect(&mut done), []);
        assert_eq!((done.generation(), files(&dir)), (generation + 1, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_finished_file_makes_the_next_one_a_new_generation() {
        let dir = dir("generation");
        let mut spill = Spill::open(&dir, 4, 0).unwrap();
        assert_eq!(spill.generation(), 5);
        spill.append(&batch(1, 1)).unwrap();
        collect(&mut spill);
        spill.finish();
        assert_eq!(spill.generation(), 6);
        spill.append(&batch(2, 1)).unwrap();
        drop(spill);
        let again = Spill::open(&dir, 5, 99_999).unwrap();
        assert_eq!(again.generation(), 6);
        // The new generation is newer than the database knows: from the start.
        assert!(again.has_pending());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_flipped_byte_is_caught_by_the_checksum() {
        let dir = dir("crc");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 4)).unwrap();
        drop(spill);
        let path = file(&dir, 1);
        let mut bytes = std::fs::read(&path).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 0xFF;
        std::fs::File::create(&path)
            .unwrap()
            .write_all(&bytes)
            .unwrap();
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        assert_eq!(collect(&mut again), []);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_of_ordinary_size_replays() {
        // Far more than a few kilobytes: the payload limit is 64 MiB.
        let dir = dir("large");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 60)).unwrap();
        assert!(spill.pending_bytes() > 4_096);
        assert_eq!(collect(&mut spill).len(), 60);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_that_announces_more_than_the_limit_is_a_torn_tail() {
        let dir = dir("announce");
        std::fs::create_dir_all(&dir).unwrap();
        let mut bytes = b"PBSP".to_vec();
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        // 64 MiB and one byte, a checksum, and a few bytes that are not it.
        bytes.extend_from_slice(&67_108_865_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&[7; 16]);
        std::fs::write(file(&dir, 1), &bytes).unwrap();
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        // Found at open: the 24 bytes after the header are not replayed.
        assert_eq!(spill.torn_bytes(), 24);
        assert!(!spill.has_pending());
        let mut into = Batch::with_capacity(64, 4096);
        assert_eq!(spill.next(&mut into).unwrap(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_with_only_its_header_is_nothing_to_replay_and_no_loss() {
        let dir = dir("header-only");
        std::fs::create_dir_all(&dir).unwrap();
        let mut bytes = b"PBSP".to_vec();
        bytes.extend_from_slice(&5_u32.to_le_bytes());
        std::fs::write(file(&dir, 5), &bytes).unwrap();
        let spill = Spill::open(&dir, 4, 0).unwrap();
        assert!(!spill.has_pending());
        assert_eq!((spill.torn_bytes(), spill.given_up()), (0, None));
        assert_eq!((spill.generation(), files(&dir)), (6, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The file of a version that had one for all generations.
    #[test]
    fn the_file_of_an_older_version_is_replayed_first() {
        let dir = dir("old-name");
        let (path, _) = written(&dir, 2);
        std::fs::rename(&path, dir.join(OLD_NAME)).unwrap();
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(50, 2)).unwrap();
        assert_eq!(files(&dir), 2);
        assert_eq!(stamps(&mut spill), [1, 2, 3, 4, 50, 51]);
        assert!(!dir.join(OLD_NAME).exists() && file(&dir, 2).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A file of an older generation is one that was finished or given up and
    /// could not be removed: its rows are in the database or counted lost.
    #[test]
    fn a_file_of_an_older_generation_is_not_replayed() {
        let dir = dir("older");
        let (path, _) = written(&dir, 2);
        let mut spill = Spill::open(&dir, 2, 0).unwrap();
        assert!(!spill.has_pending() && !path.exists());
        assert_eq!((spill.generation(), spill.torn_bytes()), (3, 0));
        spill.append(&batch(50, 2)).unwrap();
        drop(spill);
        let mut again = Spill::open(&dir, 2, 0).unwrap();
        assert_eq!(collect(&mut again).len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The records behind a damaged one go into a new file: in the old one the
    /// next start would not find them.
    #[test]
    fn records_appended_after_a_file_was_given_up_survive_a_restart() {
        let dir = dir("after-given-up");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 5)).unwrap();
        let replayed = std::fs::metadata(file(&dir, 1)).unwrap().len();
        spill.append(&batch(11, 5)).unwrap();
        let mut bytes = std::fs::read(file(&dir, 1)).unwrap();
        bytes[usize::try_from(replayed).unwrap() + 20] ^= 0xFF;
        std::fs::write(file(&dir, 1), &bytes).unwrap();
        let mut into = Batch::standard();
        assert_eq!(spill.next(&mut into).unwrap(), Some(replayed));
        assert_eq!(spill.next(&mut into).unwrap(), None);
        let lost = GivenUp {
            own: 1,
            position: (1, BEHIND_ALL),
        };
        assert_eq!(spill.given_up(), Some(lost));
        spill.append(&batch(21, 5)).unwrap();
        // The loss is not committed: its file is still the first one.
        assert_eq!(spill.next(&mut into).unwrap(), None);
        assert_eq!(spill.given_up(), Some(lost));
        drop(spill);
        // Killed before anything behind the first record was committed.
        let mut again = Spill::open(&dir, 1, replayed).unwrap();
        assert_eq!(
            again.given_up().map(|file| file.position),
            Some(lost.position)
        );
        assert!(again.torn_bytes() > 0);
        assert_eq!(stamps(&mut again), [21, 22, 23, 24, 25]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A spill file with `records` records of `batch(n, 2)`; returns its path
    /// and the length of each record.
    fn written(dir: &std::path::Path, records: u64) -> (std::path::PathBuf, usize) {
        let mut spill = Spill::open(dir, 0, 0).unwrap();
        for index in 0..records {
            spill.append(&batch(index * 2 + 1, 2)).unwrap();
        }
        drop(spill);
        (file(dir, 1), record_len(&batch(1, 2)))
    }

    #[test]
    fn a_file_of_whole_records_is_taken_whole() {
        let dir = dir("whole");
        let (path, record) = written(&dir, 3);
        let size = std::fs::metadata(&path).unwrap().len();
        let mut again = Spill::open(&dir, 0, 0).unwrap();
        assert_eq!((again.torn_bytes(), again.pending_bytes()), (0, size - 8));
        assert_eq!(size, (8 + 3 * record) as u64);
        assert_eq!(collect(&mut again).len(), 6);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_tail_of_one_header_without_a_record_is_cut() {
        let dir = dir("zero-header");
        let (path, record) = written(&dir, 2);
        let mut bytes = std::fs::read(&path).unwrap();
        // A header of its own size: zero length, zero checksum.
        bytes.extend_from_slice(&[0; 8]);
        std::fs::write(&path, &bytes).unwrap();
        let again = Spill::open(&dir, 0, 0).unwrap();
        assert_eq!(again.torn_bytes(), 8);
        assert_eq!(again.pending_bytes(), (2 * record) as u64);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_is_cut_for_a_bad_checksum_alone_or_a_bad_payload_alone() {
        use std::io::Write as _;

        // The checksum field is wrong, the payload is whole.
        let dir_crc = dir("crc-only");
        let (path, record) = written(&dir_crc, 2);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[8 + record + 4] ^= 0xFF;
        std::fs::write(&path, &bytes).unwrap();
        let again = Spill::open(&dir_crc, 0, 0).unwrap();
        assert_eq!(again.torn_bytes(), record as u64);
        std::fs::remove_dir_all(&dir_crc).unwrap();

        // The checksum is right for a payload that is not a batch.
        let dir_payload = dir("payload-only");
        let (path, record) = written(&dir_payload, 1);
        let junk = [0xFF_u8; 24];
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        file.write_all(&u32::try_from(junk.len()).unwrap().to_le_bytes())
            .unwrap();
        file.write_all(&crc32(&junk).to_le_bytes()).unwrap();
        file.write_all(&junk).unwrap();
        drop(file);
        let again = Spill::open(&dir_payload, 0, 0).unwrap();
        assert_eq!(again.torn_bytes(), 8 + junk.len() as u64);
        assert_eq!(again.pending_bytes(), record as u64);
        std::fs::remove_dir_all(&dir_payload).unwrap();
    }

    #[test]
    fn a_torn_record_met_while_replaying_ends_the_replay_there() {
        let dir = dir("torn-while-replaying");
        let (path, record) = written(&dir, 3);
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        // The file is damaged after it was opened.
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[8 + record + 12] ^= 0xFF;
        std::fs::write(&path, &bytes).unwrap();
        let mut into = Batch::with_capacity(64, 4096);
        assert!(spill.next(&mut into).unwrap().is_some());
        assert_eq!(spill.next(&mut into).unwrap(), None);
        assert!(!spill.has_pending());
        assert_eq!(spill.pending_bytes(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn pending_bytes_counts_what_is_written_and_not_yet_replayed() {
        let dir = dir("pending");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        assert_eq!(spill.pending_bytes(), 0);
        spill.append(&batch(1, 4)).unwrap();
        let length = std::fs::metadata(file(&dir, 1)).unwrap().len();
        assert_eq!(spill.pending_bytes(), length - 8);
        assert_eq!(collect(&mut spill).len(), 4);
        assert_eq!(spill.pending_bytes(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn finishing_without_a_file_is_not_an_error() {
        let dir = dir("no-file");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.finish();
        spill.finish();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_of_more_than_a_megabyte_replays() {
        // Past 64 KiB and past 1 MiB: the payload limit is 64 MiB, and a
        // limit computed with the wrong operator would be far below it.
        let dir = dir("megabyte");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        let mut big = Batch::with_capacity(14_000, 14_000 * 32);
        for ts in 1..=14_000u64 {
            big.push(event(ts, 0), &units(r"d\f")).unwrap();
        }
        spill.append(&big).unwrap();
        assert!(
            spill.pending_bytes() > 1_200_000,
            "{}",
            spill.pending_bytes()
        );
        // Read into a batch as large as the one written.
        let mut into = Batch::with_capacity(14_000, 14_000 * 32);
        assert!(spill.next(&mut into).unwrap().is_some());
        assert_eq!(into.iter().count(), 14_000);
        assert!(spill.next(&mut into).unwrap().is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The disk is full for a moment while records wait: their file is not
    /// written any more, so it must not stand before the next one.
    #[test]
    fn a_file_that_was_read_to_its_end_does_not_stand_before_a_new_one() {
        let dir = dir("read-to-end");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 2)).unwrap();
        // A handle that cannot write fails as a full disk does.
        spill.append = Some(std::fs::File::open(file(&dir, 1)).unwrap());
        assert!(spill.append(&batch(3, 2)).is_err());
        assert_eq!(stamps(&mut spill), [1, 2], "it is still replayed");
        assert_eq!(files(&dir), 1, "nothing of it is committed");
        spill.committed((1, spill.position()));
        assert_eq!(files(&dir), 0);
        spill.append(&batch(5, 2)).unwrap();
        assert_eq!((spill.generation(), files(&dir)), (2, 1));
        assert_eq!(stamps(&mut spill), [5, 6]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A loss was counted again at every start, each time with a gap.
    #[test]
    fn a_file_that_stays_unreadable_is_given_up_once() {
        for name in [file_name(1), String::from(OLD_NAME)] {
            let dir = dir("given-up-once");
            // A directory of that name can be neither read nor removed.
            std::fs::create_dir_all(dir.join(&name)).unwrap();
            let mut spill = Spill::open(&dir, 0, 0).unwrap();
            let (generation, offset) = spill.given_up().unwrap().position;
            spill.committed((generation, offset));
            for _ in 0..2 {
                let again = Spill::open(&dir, generation, offset).unwrap();
                assert_eq!(again.given_up(), None, "{name}");
                assert_eq!(again.generation(), generation + 1);
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_file_shorter_than_what_was_replayed_of_it_is_damaged() {
        let dir = dir("too-short");
        let (path, record) = written(&dir, 3);
        let whole = std::fs::read(&path).unwrap();
        let replayed = 8 + 2 * record;
        std::fs::write(&path, &whole[..replayed - 1]).unwrap();
        let spill = Spill::open(&dir, 1, replayed as u64).unwrap();
        assert!(spill.given_up().is_some() && !spill.has_pending());
        // As long as that, it is one that was replayed and not removed.
        std::fs::write(&path, &whole[..replayed]).unwrap();
        let spill = Spill::open(&dir, 1, replayed as u64).unwrap();
        assert_eq!((spill.given_up(), files(&dir)), (None, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// It kept the disk full, and every new batch was lost.
    #[test]
    fn a_replayed_file_is_removed_when_the_next_append_fails() {
        let dir = dir("frees-space");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 2)).unwrap();
        collect(&mut spill);
        spill.committed((1, spill.position()));
        // A handle that cannot write fails as a full disk does.
        spill.append = Some(std::fs::File::open(file(&dir, 1)).unwrap());
        assert!(spill.append(&batch(3, 2)).is_err());
        assert_eq!(files(&dir), 0);
        spill.append(&batch(5, 2)).unwrap();
        assert_eq!(stamps(&mut spill), [5, 6]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn finishing_removes_nothing_that_waits() {
        let dir = dir("finish-waits");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 2)).unwrap();
        spill.finish();
        assert_eq!(stamps(&mut spill), [1, 2]);
        spill.finish();
        assert_eq!(files(&dir), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The generation of a file that cannot be read is not known: new files
    /// have to be behind it for good.
    #[test]
    fn a_file_of_unknown_generation_never_comes_back_after_newer_ones() {
        let dir = dir("unknown");
        // A directory of that name can be neither read nor removed.
        std::fs::create_dir_all(dir.join(OLD_NAME)).unwrap();
        let mut spill = Spill::open(&dir, 3, 0).unwrap();
        let lost = spill.given_up().unwrap();
        assert!(lost.position.0 > 1_000 && lost.own == 0);
        spill.append(&batch(50, 2)).unwrap();
        assert_eq!(stamps(&mut spill), [50, 51]);
        assert!(spill.generation() > lost.position.0);
        drop(spill);
        std::fs::remove_dir(dir.join(OLD_NAME)).unwrap();
        let elsewhere = super::tests::dir("unknown-old");
        let (path, _) = written(&elsewhere, 2);
        std::fs::rename(&path, dir.join(OLD_NAME)).unwrap();
        let mut again = Spill::open(&dir, lost.position.0, lost.position.1).unwrap();
        assert_eq!(stamps(&mut again), [50, 51]);
        std::fs::remove_dir_all(&elsewhere).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_generation_that_has_a_file_is_not_used_again() {
        let dir = dir("left-behind");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        spill.append(&batch(1, 5)).unwrap();
        collect(&mut spill);
        let left = std::fs::read(file(&dir, 1)).unwrap();
        spill.finish();
        // As if removing it had failed, and one that nobody knows of.
        std::fs::write(file(&dir, 1), &left).unwrap();
        std::fs::write(file(&dir, 2), &left).unwrap();
        spill.append(&batch(100, 2)).unwrap();
        assert_eq!(spill.generation(), 3);
        assert_eq!(stamps(&mut spill), [100, 101]);
        assert_eq!(spill.given_up(), None);
        assert_eq!(std::fs::read(file(&dir, 2)).unwrap(), left);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_read_error_keeps_the_record_and_giving_up_says_how_many_were_own() {
        let dir = dir("read-error");
        written(&dir, 1);
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        for first in [50, 60, 70] {
            spill.append(&batch(first, 2)).unwrap();
        }
        let mut into = Batch::with_capacity(64, 4096);
        assert!(!spill.is_own());
        assert!(spill.next(&mut into).unwrap().is_some());
        // Its own files follow once the one of the previous run is committed.
        assert_eq!(spill.next(&mut into).unwrap(), None);
        spill.committed((1, spill.position()));
        assert!(spill.is_own());
        let away = dir.join("away");
        std::fs::rename(file(&dir, 2), &away).unwrap();
        for failures in 1..=2 {
            assert!(spill.next(&mut into).is_err());
            assert_eq!(spill.read_failures(), failures);
        }
        assert_eq!((spill.position(), spill.given_up()), (8, None));
        std::fs::rename(&away, file(&dir, 2)).unwrap();
        assert!(spill.next(&mut into).unwrap().is_some());
        assert_eq!(spill.read_failures(), 0);
        // Read and not committed, then read again.
        spill.rewind(8, 1);
        assert!(spill.next(&mut into).unwrap().is_some());
        spill.give_up();
        assert!(!spill.has_pending());
        assert_eq!(spill.pending_bytes(), 0);
        let lost = spill.given_up().unwrap();
        assert_eq!((lost.own, lost.position), (2, (2, BEHIND_ALL)));
        assert!(file(&dir, 2).exists(), "the loss is not committed");
        spill.committed(lost.position);
        assert_eq!((spill.given_up(), files(&dir)), (None, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn whole_records_stops_at_the_last_complete_record() {
        let dir = dir("whole-bound");
        let mut spill = Spill::open(&dir, 0, 0).unwrap();
        let (first, second) = (batch(1, 3), batch(10, 4));
        spill.append(&first).unwrap();
        spill.append(&second).unwrap();
        drop(spill);
        // The file starts with an 8-byte header of its own.
        let start = 8;
        let first_end = start + record_len(&first) as u64;
        let end = first_end + record_len(&second) as u64;
        let mut file = std::fs::File::open(file(&dir, 1)).unwrap();
        assert_eq!(file.metadata().unwrap().len(), end);

        assert_eq!(whole_records(&mut file, start, end).unwrap(), end);
        assert_eq!(whole_records(&mut file, first_end, end).unwrap(), end);
        // A cut inside the second header or payload, with the bytes still
        // in the file: the bound alone decides.
        for cut in [first_end + 5, first_end + 8, end - 1] {
            assert_eq!(
                whole_records(&mut file, start, cut).unwrap(),
                first_end,
                "{cut}"
            );
        }
        assert_eq!(
            whole_records(&mut file, start, first_end - 1).unwrap(),
            start
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
