//! Query-layer benchmarks at the scale of the budgets (#267, #26): the viewer
//! scrolls and filters a log of millions of rows.
//!
//! A store of this size takes minutes to build, so these benches do nothing
//! unless `PEEKBUDDY_QUERY_ROWS` says how many rows to make; the A/B and
//! trend runs of the other benches see no benchmark in this file. The
//! nightly `query bench` job runs it twice, with 1,000,000 and with
//! 10,000,000 rows. `PEEKBUDDY_QUERY_DIR` names a directory to keep the
//! store in between runs (it is reused when it holds the same number of rows).
//!
//! | bench | rows | budget row |
//! | --- | --- | --- |
//! | `query/page_keyset_10m` | 10M | `bench.query.page_keyset_10m` (<= 2 ms) |
//! | `query/fts_lookup_10m` | 10M | `bench.query.fts_lookup_10m` |
//! | `query/subtree_resolve_10m` | 10M | `bench.query.subtree_resolve_10m` |
//! | `query/regex_post_filter_1m` | 1M | `bench.query.regex_post_filter_1m` |
//! | `query/regex_post_filter_1m_pages` | 1M | `bench.query.regex_post_filter_1m_pages` |
//! | `query/hidden_count_1m` | 1M | `bench.query.hidden_count_1m` |
//! | `query/hidden_count_10m` | 10M | `bench.query.hidden_count_10m` |
//! | `query/filtered_first_1m` | 1M | `bench.query.filtered_first_1m` (<= 100 ms) |
//! | `query/changes_since_1m` | 1M | `bench.query.changes_since_1m` (<= 2 s) |
//! | `query/page_keyset_default_10m` | 10M | `bench.query.page_keyset_default_10m` |
//! | `query/page_newest_default_1m` | 1M | `bench.query.page_newest_default_1m` |
//! | `query/filtered_first_default_1m` | 1M | `bench.query.filtered_first_default_1m` |
//! | `query/fts_lookup_root_1m` | 1M | `bench.query.fts_lookup_root_1m` |
//! | `query/broad_name_rare_kind_1m` | 1M | `bench.query.broad_name_rare_kind_1m` |
//! | `query/{subtree_root,name_dat,name_e1}_first_1m` | 1M | `bench.query.<name>` |
//! | `query/{subtree_root,name_dat,name_e1}_scroll_1m` | 1M | `bench.query.<name>` |
//! | `query/{subtree_root,name_dat,name_e1}_poll_1m` | 1M | `bench.query.<name>` |
//! | `query/export_name_1m_rows` | 1M | `bench.query.export_name_1m_rows` |
//! | `query/days336_*` | 1M in 336 day files | `bench.query.days336_*` |
//!
//! With `PEEKBUDDY_DAYS` the log is in that many day files and only the
//! `days<n>_` benches run: what a log of a year costs over one of a day.

use std::sync::Arc;

use criterion::{Criterion, Throughput};
use peekbuddy_core::event::Kind;
use peekbuddy_core::export::{Format, Options};
use peekbuddy_core::filter::{FilterSet, KindSet, Pattern, Rule};
use peekbuddy_core::query::{CancelFlag, Direction, Filter, PageRequest};
use peekbuddy_store::export::{Job, Progress, export_file};
use peekbuddy_store::read::Reader;

#[path = "support/store.rs"]
mod fixture;

use fixture::{ROOT, days, store, units};

/// The id a page from the middle of the log starts at.
fn middle(reader: &Reader, cancel: &CancelFlag, rows: u64) -> Option<i64> {
    let newest = reader
        .page(&PageRequest::newest(0, Filter::default()), cancel)
        .ok()?
        .newest_id()?;
    newest.checked_sub(i64::try_from(rows / 2).ok()?)
}

fn page_request(cursor: Option<i64>, filter: Filter) -> PageRequest {
    PageRequest {
        generation: 1,
        filter,
        cursor,
        direction: Direction::Older,
        limit: 200,
    }
}

/// "What changed since": one pass over every row, folded per file (#82). A
/// million raw rows over a million distinct paths is the worst case for the
/// fold's memory.
fn changes_since(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    reader: &Reader,
    cancel: &CancelFlag,
    rows: u64,
) {
    group.throughput(Throughput::Elements(rows));
    group.bench_function("changes_since_1m", |b| {
        b.iter(|| {
            reader
                .changes_since(0, cancel, &mut |_| {})
                .map(|set| set.summary.rows.len())
        });
    });
}

/// A CSV export of every row, to a file in `dir`: the read of the rows (one
/// run of pages, the segment kept open between them), the formatting and the
/// disk (`export.1m_rows`).
fn export_all(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    reader: &Reader,
    cancel: &CancelFlag,
    rows: u64,
    dir: &std::path::Path,
) {
    let job = Job {
        filter: Filter::default(),
        format: Format::Csv,
        options: Options::default(),
    };
    let target = dir.join("export-bench.csv");
    let offset = |_: u64| 0_i32;
    group.throughput(Throughput::Elements(rows));
    group.sample_size(10);
    group.bench_function("export_1m_rows", |b| {
        b.iter(|| export_file(reader, &job, &target, &offset, cancel, &Progress::default()));
    });
    let _ = std::fs::remove_file(&target);
}

/// The "N hidden" count of the default view over the whole log (#658).
fn hidden_count(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    reader: &Reader,
    cancel: &CancelFlag,
    name: &str,
) {
    let view = Filter::default_view();
    group.throughput(Throughput::Elements(1));
    group.sample_size(10);
    group.bench_function(name, |b| {
        b.iter(|| reader.hidden(&view, cancel));
    });
}

/// Calls of `request` until one has rows or the log ends.
fn first_rows(reader: &Reader, request: &PageRequest, cancel: &CancelFlag) -> usize {
    let mut request = request.clone();
    loop {
        let Ok(page) = reader.page(&request, cancel) else {
            return 0;
        };
        if !page.rows.is_empty() {
            return page.rows.len();
        }
        match page.resume {
            Some(next) => request.cursor = Some(next),
            None => return 0,
        }
    }
}

/// Broad node filters (#657): a subtree at the watch root, a name every file
/// has and a two-letter name. For each: the calls to the first rows with a
/// new reader (the node set is built on the way), one scroll page from the
/// middle of the log and an empty poll for newer rows at the head, both with
/// the set built.
fn node_filters(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    dir: &std::path::Path,
    cancel: &CancelFlag,
    at: Option<i64>,
    newest: Option<i64>,
) {
    let filters = [
        (
            "subtree_root",
            Filter {
                subtree: Some(units(r"C:\Watched")),
                ..Filter::default()
            },
        ),
        (
            "name_dat",
            Filter {
                name: Some(String::from("dat")),
                ..Filter::default()
            },
        ),
        (
            "name_e1",
            Filter {
                name: Some(String::from("e1")),
                ..Filter::default()
            },
        ),
    ];
    group.throughput(Throughput::Elements(1));
    for (label, filter) in filters {
        let first = page_request(None, filter.clone());
        // Each call builds the node set from nothing.
        group.sample_size(10);
        group.bench_function(format!("{label}_first_1m"), |b| {
            b.iter(|| first_rows(&Reader::new(dir), &first, cancel));
        });
        let warm = Reader::new(dir);
        first_rows(&warm, &first, cancel);
        let scroll = page_request(at, filter.clone());
        group.sample_size(100);
        group.bench_function(format!("{label}_scroll_1m"), |b| {
            b.iter(|| warm.page(&scroll, cancel));
        });
        let poll = PageRequest {
            direction: Direction::Newer,
            ..page_request(newest, filter)
        };
        group.bench_function(format!("{label}_poll_1m"), |b| {
            b.iter(|| warm.page(&poll, cancel));
        });
    }
}

/// A CSV export of every row whose name has `file` (all of them): the walk
/// of the node set's rows instead of the whole log (#657).
fn export_name(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    reader: &Reader,
    cancel: &CancelFlag,
    rows: u64,
    dir: &std::path::Path,
) {
    let job = Job {
        filter: Filter {
            name: Some(String::from("file")),
            ..Filter::default()
        },
        format: Format::Csv,
        options: Options::default(),
    };
    let target = dir.join("export-name-bench.csv");
    let offset = |_: u64| 0_i32;
    group.throughput(Throughput::Elements(rows));
    group.sample_size(10);
    group.bench_function("export_name_1m_rows", |b| {
        b.iter(|| export_file(reader, &job, &target, &offset, cancel, &Progress::default()));
    });
    let _ = std::fs::remove_file(&target);
}

/// A log of many day files: what opening it, reading over its day borders
/// and looking through all of it costs.
fn day_files(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    dir: &std::path::Path,
    cancel: &CancelFlag,
    days: u64,
) {
    group.throughput(Throughput::Elements(1));
    // What a viewer does first: the ends of the log, and the newest page.
    group.bench_function(format!("days{days}_open"), |b| {
        b.iter(|| {
            let reader = Reader::new(dir);
            let extent = reader.extent();
            (
                extent,
                reader.page(&page_request(None, Filter::default_view()), cancel),
            )
        });
    });
    // 200 pages on, one reader: more than a dozen days of 336.
    group.sample_size(10);
    group.bench_function(format!("days{days}_scroll_200_pages"), |b| {
        b.iter(|| {
            let reader = Reader::new(dir);
            let mut request = page_request(None, Filter::default_view());
            let mut rows = 0;
            for _ in 0..200 {
                let Ok(page) = reader.page(&request, cancel) else {
                    break;
                };
                rows += page.rows.len();
                request.cursor = page.rows.last().map(|row| row.id).or(page.resume);
            }
            rows
        });
    });
    // A name no file has: every day is looked through.
    let nowhere = Filter {
        name: Some(String::from("no-such-name")),
        ..Filter::default_view()
    };
    group.bench_function(format!("days{days}_name_nowhere"), |b| {
        b.iter(|| {
            first_rows(
                &Reader::new(dir),
                &page_request(None, nowhere.clone()),
                cancel,
            )
        });
    });
    let view = Filter::default_view();
    group.bench_function(format!("days{days}_hidden_count"), |b| {
        b.iter(|| Reader::new(dir).hidden(&view, cancel));
    });
}

#[expect(
    clippy::too_many_lines,
    reason = "a list of benches, one after the other"
)]
fn main() {
    let Some(rows) = std::env::var("PEEKBUDDY_QUERY_ROWS")
        .ok()
        .and_then(|text| text.parse::<u64>().ok())
        .filter(|rows| *rows > 0)
    else {
        return;
    };
    let Some((dir, _guard)) = store(rows, 0) else {
        return;
    };
    let reader = Reader::new(&dir);
    let cancel = CancelFlag::new();
    let mut c = Criterion::default().configure_from_args();
    let mut group = c.benchmark_group("query");
    if std::env::var_os("PEEKBUDDY_DAYS").is_some() {
        day_files(&mut group, &dir, &cancel, days());
        group.finish();
        c.final_summary();
        return;
    }
    let at = middle(&reader, &cancel, rows);

    if rows >= 10_000_000 {
        // A keyset page from the middle of the log: 200 rows, paths built.
        group.throughput(Throughput::Elements(200));
        let request = page_request(at, Filter::default());
        group.bench_function("page_keyset_10m", |b| {
            b.iter(|| reader.page(&request, &cancel));
        });
        // The same page in the viewer's default view, which hides cloud
        // churn and so walks windows of ids (#654).
        let default_view = page_request(at, Filter::default_view());
        group.bench_function("page_keyset_default_10m", |b| {
            b.iter(|| reader.page(&default_view, &cancel));
        });
        // A word that one row in a thousand has: the first page of hits, found
        // through the trigram index and ordered by id without a sort.
        let fts = page_request(
            None,
            Filter {
                name: Some(String::from("rareword")),
                ..Filter::default()
            },
        );
        group.bench_function("fts_lookup_10m", |b| {
            b.iter(|| reader.page(&fts, &cancel));
        });
        // One directory in ten thousand: the subtree is resolved and its rows
        // are found by walking the ids.
        let subtree = page_request(
            None,
            Filter {
                subtree: Some(units(r"C:\Watched\top5\sub5")),
                ..Filter::default()
            },
        );
        group.bench_function("subtree_resolve_10m", |b| {
            b.iter(|| reader.page(&subtree, &cancel));
        });
        hidden_count(&mut group, &reader, &cancel, "hidden_count_10m");
    }

    if rows <= 2_000_000 {
        let newest = reader
            .page(&PageRequest::newest(0, Filter::default()), &cancel)
            .ok()
            .and_then(|page| page.newest_id());
        node_filters(&mut group, &dir, &cancel, at, newest);
        // The newest page of the default view: what the viewer asks first
        // and on every tail poll (#654).
        let newest = page_request(None, Filter::default_view());
        group.throughput(Throughput::Elements(200));
        group.bench_function("page_newest_default_1m", |b| {
            b.iter(|| reader.page(&newest, &cancel));
        });
        // A watch and a word one row in a thousand has (#666): the rows come
        // from the name index with the root checked per row, not from a
        // walk of the whole root through `event_root`.
        let rooted = page_request(
            None,
            Filter {
                root: Some(units(ROOT)),
                name: Some(String::from("rareword")),
                ..Filter::default()
            },
        );
        group.throughput(Throughput::Elements(1));
        group.bench_function("fts_lookup_root_1m", |b| {
            b.iter(|| reader.page(&rooted, &cancel));
        });
        // A name every file has and a kind no row has (#667): one call ends
        // at the scan budget with a resume instead of probing every event.
        let broad = page_request(
            None,
            Filter {
                name: Some(String::from("file")),
                kinds: Some(KindSet::of(&[Kind::SecurityChanged])),
                ..Filter::default()
            },
        );
        group.bench_function("broad_name_rare_kind_1m", |b| {
            b.iter(|| reader.page(&broad, &cancel));
        });
        let regex = FilterSet::compile(&[Rule::include(Pattern::Regex(String::from(
            r"file\d*50007-rareword\.dat$",
        )))]);
        if let Ok(set) = regex {
            let filter = Filter {
                pattern: Some(Arc::new(set)),
                ..Filter::default()
            };
            // The whole log through a regex, in time boxed steps: rows per
            // second of the post-filter.
            group.throughput(Throughput::Elements(rows));
            group.sample_size(10);
            group.bench_function("regex_post_filter_1m", |b| {
                b.iter(|| {
                    let mut cursor = None;
                    loop {
                        let Ok(page) = reader.page(&page_request(cursor, filter.clone()), &cancel)
                        else {
                            return 0;
                        };
                        match page.resume {
                            Some(next) => cursor = Some(next),
                            None => return page.scanned,
                        }
                    }
                });
            });
            // The same scan over one `Pages`, as the viewer's worker reads a
            // job since #663: the catalog and the segment stay open.
            group.bench_function("regex_post_filter_1m_pages", |b| {
                b.iter(|| {
                    let mut pages = reader.pages();
                    let mut cursor = None;
                    loop {
                        let Ok(page) = pages.page(&page_request(cursor, filter.clone()), &cancel)
                        else {
                            return 0;
                        };
                        match page.resume {
                            Some(next) => cursor = Some(next),
                            None => return page.scanned,
                        }
                    }
                });
            });
            hidden_count(&mut group, &reader, &cancel, "hidden_count_1m");
            changes_since(&mut group, &reader, &cancel, rows);
            export_all(&mut group, &reader, &cancel, rows, &dir);
            export_name(&mut group, &reader, &cancel, rows, &dir);
            // Time to the first filtered rows with a glob that one row in a
            // thousand matches: calls until one has a row.
            let glob =
                FilterSet::compile(&[Rule::include(Pattern::Glob(String::from("*-rareword.dat")))]);
            let Ok(glob) = glob else {
                return;
            };
            let glob = Filter {
                pattern: Some(Arc::new(glob)),
                ..Filter::default()
            };
            let glob_default = Filter {
                hide: Filter::default_view().hide,
                ..glob.clone()
            };
            group.throughput(Throughput::Elements(1));
            group.bench_function("filtered_first_default_1m", |b| {
                b.iter(|| {
                    let mut cursor = None;
                    loop {
                        let Ok(page) =
                            reader.page(&page_request(cursor, glob_default.clone()), &cancel)
                        else {
                            return 0;
                        };
                        if !page.rows.is_empty() {
                            return page.rows.len();
                        }
                        match page.resume {
                            Some(next) => cursor = Some(next),
                            None => return 0,
                        }
                    }
                });
            });
            group.bench_function("filtered_first_1m", |b| {
                b.iter(|| {
                    let mut cursor = None;
                    loop {
                        let Ok(page) = reader.page(&page_request(cursor, glob.clone()), &cancel)
                        else {
                            return 0;
                        };
                        if !page.rows.is_empty() {
                            return page.rows.len();
                        }
                        match page.resume {
                            Some(next) => cursor = Some(next),
                            None => return 0,
                        }
                    }
                });
            });
        }
    }
    group.finish();
    c.final_summary();
}
