# How the store writes

The engine records every captured change as one SQLite row (ADR 0004, F3).
This page explains the path from capture to disk: batching, durability, the
spill file and what is deliberately not done. The code is in
`peekbuddy-store` (`batch`, `policy`, `writer`, `pipeline`, `spill`) and
`peekbuddy-engine::store_win`.

## The path

```text
capture thread --Batch--> ring --> writer thread --> segment.db (WAL)
                  |
                  +-- ring full / spill active --> overflow --> spill thread --> spill/spill-N.bin
                                                                   (replayed in order by the writer)
```

- Capture fills a **batch** (up to 256 events and 16 Ki name units, storage
  reserved once) and pushes it. Pushing takes a lock for a pointer move and
  never touches the disk. A used batch comes back empty from the writer, so
  the capture path allocates nothing per event (F10).
- One thread owns the connection. It takes the next batch, then keeps taking
  whatever else is queued until the commit policy says stop, and writes the
  group in **one transaction**: events, `stats` upserts, the capture cursors
  and (for replayed records) the spill position.
- Names are paths relative to the watch root. The writer interns every
  component (`node` table, in-memory map) and stores the node id on the row.

## Group commit

A group is committed when it holds 1,000 events, or 5 ms after its **first**
event, and never later than 100 ms (`policy::Policy`). Restarting the 5 ms at
every event would never fire under steady arrivals: the spike measured p50
51 ms for that reading and 3.2 ms for the first-event reading (report 0005).
While events keep coming at less than 1,000 a second the wait is 50 ms, or
until the group holds 64 events: at 5 ms nearly every one of 200 changes a
second had a commit of its own, 16 % of a core. The first event after a pause
of 200 ms, and a faster stream, are committed after 5 ms.
The wait exists only while events are pending; an idle writer sleeps without a
timeout. After a commit the writer arms one 1 s wait to run a single `PASSIVE`
checkpoint when the burst is over; a live log above 4 MiB is checkpointed between
batches (the writer commits nothing meanwhile, so the threshold is small: see
`WAL_CHECKPOINT_BYTES`).

## What "durable" means

Pragmas: `journal_mode=WAL`, `synchronous=NORMAL`. A commit is in the WAL, so
it survives a **process crash**; the last transactions can be lost on **power
loss**. That is acceptable because the capture cursor is written in the same
transaction as the events it covers: after a crash the cursor never points past
a committed row, and the USN replay and the reconcile scan (#46, #47) refill
the gap. A debug build asserts this after every commit.

On quit the engine flushes the queue (at most 5 s, F19), stops the writer,
runs `wal_checkpoint(TRUNCATE)` and closes the file.

## Back-pressure and the spill file

If the writer stalls (a slow disk, a long checkpoint, Defender scanning the
WAL) the ring fills. From then on batches go to an in-memory overflow list and
a second thread appends them to `spill/spill-<generation>.bin` as `length |
CRC-32 | payload` records. While a spill is active **everything** goes there, so
ids stay in order; once the ring and the overflow are empty the writer replays
the file record by record and removes it.

- The replay position (file generation and byte offset) is committed in the
  same transaction as the replayed rows (`meta.spill_gen`, `meta.spill_offset`).
  After a crash or a quit in the middle of a replay the next start resumes
  exactly after the last record that reached the database: no record is
  committed twice. (A property test found the duplicate this prevents.)
- Every generation has a file of its own, and a generation is never used twice.
  The file of an earlier run is replayed, never appended to, and a file is
  removed only after a position behind it was committed.
- What cannot be read is given up from the first bad record to the end of the
  file: a torn tail (a crash in the middle of an append), damage, a file that
  another program does not let go for 5 seconds. The whole records before it are
  committed first. The loss is counted in `lost_batches` when the position
  behind the file is committed; until then the file stays as it is, so a crash
  in between neither hides the loss nor loses a file that is only locked.
- A commit that fails (a full disk: `SQLITE_FULL`, a file that refuses writes)
  is not given up. The writer keeps the group, retries every 100 ms and
  reports `Stats::failing` and `commit_failures`; pushes fill the ring and then
  overflow to the spill file as in a stall, so nothing is dropped. The first
  commit that works clears the state and the backlog drains in order. If the
  pipeline is closed while the writer is failing, the group it holds is
  appended to the spill file and replayed at the next start; ids around that
  shutdown may then not follow capture order (the `ts` column does).
- A reader that holds a snapshot keeps the WAL from being reset. Ingest goes
  on and the log grows; when a passive checkpoint cannot catch up with the log
  and the log is past twice `wal_checkpoint_bytes` (4 MiB by default),
  `Stats::wal_blocked` is set. It clears with the first checkpoint that
  catches up after the reader has let go.
- If the spill cannot be written either (disk full), the batch is dropped and
  counted in `lost_batches`. Once the writer commits again, the capture sink
  sees the count grow and raises a `RingFull` gap on every watch: one
  `Overflow(RingFull)` row each and a reconcile, so a loss is allowed only
  when it is detected (F2, #622). An event whose name is longer than a
  standard batch holds (16 Ki units) gets a batch of its own.

## Day segments and retention (#54)

One file per local day, `events-YYYY-MM-DD.db` (and `events-YYYY-MM-DD.N.db`
when the size cap, 1 GiB, forces another rotation within a day), next to a
small `catalog.db`. The event id is **one sequence across all files**, so a
cursor works across them and retention only ever removes whole oldest files.
The catalog lists each segment with its id range, times, rows and size; it is
a cache and is brought in line with the files at start. A sealed segment whose
file still has the size recorded at its seal is taken from the catalog; only
the open segment, new files and files of another size are read again (their
event table is scanned), so a start does not read the whole log (#665). The dictionary is repeated in
every segment (ADR 0017).

- **Rotation** happens when the first event of a later local day arrives, or
  when the file is over the cap: never on a timer. The writer checkpoints and
  closes the file, opens the next one with the same roots registered,
  carries the spill replay position and the capture cursors over, continues
  the ids and writes a `SegmentRotated` row first (its `usn` is the last id
  before, `size` the rows, the name the new file). A clock that moves back
  keeps writing in the open file; an empty file is dropped, not sealed.
- **Sealing** runs on a background thread with its own connection:
  `PRAGMA optimize`, then the segment is marked sealed in the catalog. A
  sealed segment is never written again.
- **Retention** (`[store] max_age_days`, `max_total_mb`, `max_rows`) runs
  after a rotation and at start, deleting the oldest sealed files. The newest
  segment and any unsealed one are never deleted. Each deletion is a
  `RetentionPurged` row (`usn` the first id, `size` the rows, `file_id` the
  bytes, the name the file), written with the next commit.
- **Retirement handshake**: before a file is deleted the viewer is asked to
  close it (`Retire::announce`); a delete that fails because the file is still
  open (Windows does not let SQLite's files be deleted while open) or that is
  not acknowledged is deferred, remembered in the catalog (`purge_pending`)
  and tried again at the next rotation or start. There is no viewer yet, so
  the engine uses a handshake that always acknowledges; the IPC message comes
  with the viewer (#65).
- **Readers** walk the catalog newest first with one read-only connection at a
  time (`segment::NewestFirst`). A segment that was retired in the meantime
  is a `Retired` step, not an error.
- **Start** reads the directory: a file with a segment name that is not a
  usable segment (garbage, a foreign `application_id`, a newer schema) is
  skipped, left untouched and written to `logs\segments.log`.

## How the viewer reads

`read::Reader` answers a `query::PageRequest` over all segments (#55). A page
is a keyset window on the event id, never an `OFFSET`: older rows are
`id < cursor`, newer rows `id > cursor` read ascending and reversed, so a
page is always newest first. Segments come from the catalog, one read-only
connection at a time. The catalog row of the segment being written lags, so
it is never ruled out by its `rows` or `last_id`.

| Filter | How the database answers it |
| --- | --- |
| kinds | `kind / 256 IN (...)`, walking the id order |
| watch root | the root id of that segment by path, then `event_root` |
| time range | `stats.min_id/max_id` of the hours bound the ids, `ts` refines |
| directory subtree | the node set of the segment: recursive CTE over `node(parent_id)`, or the nodes in id order |
| name, 3+ characters | the node set: the trigram index (folds case and diacritics) |
| name, shorter | the node set: `LIKE` on `node` (folds ASCII case only) |
| hidden flags | `flags & mask = 0`; `Reader::hidden` counts the other side |

A glob or regex runs in Rust over the reconstructed path with the matcher of
the filter engine, 1000 rows at a time. Everything that cannot start from an
index (a pattern, kinds, a subtree, a name, hidden flags) is **time boxed**: it
walks the segment in windows of ids, and a call ends after about 4 ms
(`query::SCAN_BUDGET`) with what it has and a `resume` cursor. The window starts
at 4,096 ids, doubles while windows are cheap and halves when one takes more than
half the budget. A cancel flag is checked between windows and chunks. Each page
carries the generation of its request so the viewer can drop stale answers. A
segment deleted by retention shows up in `Page::retired` and is skipped.

The subtree and name filters do not go into the id walk's SQL. Through the
`event_node` index the plan found the matching nodes first and then had to sort
every matching event (`USE TEMP B-TREE FOR ORDER BY`) before it could return
the first page; as `+node_id IN (subquery)` beside the id walk, SQLite built the
whole set of matching nodes again at every execution, which cost a broad filter
hundreds of milliseconds to seconds per call, on every scroll page and every
idle tail poll (#657). Instead each segment's matching nodes become a **node
set** (`read::nodes::NodeSet`), a bitmap over the node ids, kept in the reader
with the segment's path cache:

- It is built in steps that end with the scan budget, and a call that only
  builds hands back a `resume` where it began. A small subtree (at most 2,048
  nodes) is one step through the recursive CTE, a larger one 8,192 node ids
  per step in id order (a node is in the subtree when its parent is; a parent
  is always written first). A name of three characters or more takes 2,048
  hits of the trigram index per step, so a rare name is one step; a shorter one
  goes through `LIKE`, 8,192 node ids per step. The name test stays the
  database's, so both statements match the same nodes.
- Nodes are never changed once written, so the set only grows. Nodes the
  writer adds to the open segment later are classified at the start of the
  next call, or within the call when a fetched row names one.
- The id walk reads the ids in order without a node clause, and a row whose
  node is not in the set is skipped before its other columns are read. A page
  that finds its rows early costs what an unfiltered page costs; a rare filter
  pays one window per step.
- While the set has at most `SELECTIVE_EVENTS` (20,000) nodes, the build also
  counts their events up to that number. Few events take the index statement
  (`event_node` and a sort of at most that many) instead of the walk. The
  verdict is kept with the set. In the segment being written old nodes can
  gain events, so a set with few counts the rows written since its last call
  (at most 65,536 ids at once; more, and it is taken for one with many).
- Memory: one bit per node id from the subtree's directory on (two bitmaps for
  a subtree and a name together), about 125 KiB per million nodes, one set per
  segment for the current filter.

The plans of every query shape are snapshot tested
(`tests/snapshots/read__page_query_plans.snap`), and the test fails on any
`TEMP B-TREE`.

Each row carries its leaf node with it (a `LEFT JOIN node` by primary key), and a
`Reader` keeps the directories it has seen per segment (up to 65,536 nodes each,
eight segments) between calls: a scan in 4 ms steps otherwise looked up the same
directories again at the start of every step, which was most of its cost. Measured
at 1M rows on the developer PC (Intel N150, the slowest machine in the project):
34 s for a full regex scan before, 15.6 s after; the first filtered rows at 26 ms.

A reader opens the catalog read-only (`Catalog::open_for_reading`): the writer's
open sets pragmas, runs the schema statements and writes `user_version` on
every call, which was two thirds of the time of a page (12.8 ms to 4.3 ms for a
keyset page of 200 rows at 10M rows on the same PC; the rest is opening the
segment, about 2 ms of schema parsing, which ADR 0017 asks for on every call).
An export asks page after page through one `Reader::pages` run, which keeps the
catalog and the segment its last page ended in open with their prepared
statements (one segment at a time; ADR 0020 already counts an export as the long
reader that can make a delete wait). Segments are opened with `NO_MUTEX`: without
it every column read took and released the connection's mutex, which was more
than half of the cost of fetching a row. A row's path is one lookup of its
parent's full path (kept per segment, at most 65,536 directories and 2 MiB of
units), not one lookup per component. The CSV export of 1M rows went from 6.7 to
7.1 s to 4.7 to 5.0 s on the developer PC (#358); the read of the rows is 1.3 to
2 s of that, most of the rest is the formatting.
At 10M rows (a million files, ten events each) the first page of a rare name
costs 49 ms and of a rare subtree 15 ms, through the index; before the
two-statement choice the id walk needed 880 ms and 830 ms for them.

## What this layer does not do

- No coalescing or de-duplication: one row per raw record.
- No export (#56).
- Settings changes are not applied to the capture layer yet (#68).
