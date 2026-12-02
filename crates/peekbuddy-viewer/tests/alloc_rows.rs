//! Heap blocks and bytes of one grid row (#662): the worker makes 200 of
//! them per page and the view holds up to 12,800, so what each one allocates
//! decides a good part of the viewer's memory. `harness = false`: libtest
//! itself allocates.

use std::alloc::System;
use std::io::Write as _;
use std::process::ExitCode;

use peekbuddy_alloc::{CountingAlloc, answer_nextest_list, measure};
use peekbuddy_viewer::rows::GridRow;
use peekbuddy_viewer::source::fake::FakeLog;

#[global_allocator]
static ALLOC: CountingAlloc<System> = CountingAlloc::new(System);

/// Rows built per measurement.
const ROWS: u64 = 1_000;
/// At most this many heap blocks per row, counted as allocations (the
/// display escaping's own buffers included). It was 17 before #662.
const MAX_BLOCKS: u64 = 7;
/// At most this many bytes allocated per row for a path of 120 characters.
/// It was 496 before #662.
const MAX_BYTES: u64 = 300;

fn main() -> ExitCode {
    if answer_nextest_list("a_grid_row_allocates_little") {
        return ExitCode::SUCCESS;
    }
    let path: Vec<u16> = format!(r"C:\Users\someone\Documents\{}\report.docx", "x".repeat(81))
        .encode_utf16()
        .collect();
    assert_eq!(path.len(), 120);
    let mut stored: Vec<_> = (0..ROWS)
        .map(|id| {
            let mut row = FakeLog::row(i64::try_from(id).unwrap_or(0));
            row.path.clone_from(&path);
            row.name = path.get(path.len() - 11..).unwrap_or_default().to_vec();
            row
        })
        .collect();
    let mut grid = Vec::with_capacity(stored.len());
    let delta = measure(0, 1, || {
        for row in stored.drain(..) {
            grid.push(GridRow::new(row, &|_| 0));
        }
    });
    let (blocks, bytes) = (delta.allocs / ROWS, delta.bytes / ROWS);
    let _ = writeln!(
        std::io::stdout(),
        "a grid row with a 120-character path: {blocks} heap blocks, {bytes} bytes"
    );
    if grid.len() as u64 == ROWS && blocks <= MAX_BLOCKS && bytes <= MAX_BYTES {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
