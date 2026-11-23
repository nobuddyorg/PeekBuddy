//! The data folder on a drive that goes away (#85): an engine whose data
//! lives on a virtual disk quits through its normal shutdown when the disk is
//! detached, so the detach is not held up and nothing is left running.
//!
//! Needs an elevated token and `diskpart`, so it only runs when
//! `PEEKBUDDY_VHD_TESTS=1` is set (the nightly vdisk job), like the engine's
//! `fs_serial_vhd`.
#![cfg(windows)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] fns may unwrap"
)]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use peekbuddy_engine::Names;
use peekbuddy_win::window::WindowHandle;

const EXE: &str = env!("CARGO_BIN_EXE_peekbuddy");

fn enabled() -> bool {
    std::env::var_os("PEEKBUDDY_VHD_TESTS").is_some() && peekbuddy_win::token::is_admin().unwrap()
}

/// Runs a diskpart script: its output on success, on failure too.
fn diskpart(script: &str) -> Result<String, String> {
    let path = std::env::temp_dir().join(format!("pbvhd-data-{}.txt", std::process::id()));
    std::fs::File::create(&path)
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let output = Command::new("diskpart.exe")
        .arg("/s")
        .arg(&path)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if output.status.success() {
        Ok(text)
    } else {
        Err(format!("{}: {text}", output.status))
    }
}

/// The path with its long names, without the verbatim prefix diskpart rejects
/// (the runner's temp folder is an 8.3 path).
fn long_path(path: &Path) -> PathBuf {
    let canonical = std::fs::canonicalize(path).unwrap();
    let text = canonical.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn an_engine_with_its_data_on_a_detached_disk_quits_cleanly() {
    if !enabled() {
        return;
    }
    let short = std::env::temp_dir().join(format!("pbvhd-data-{}", std::process::id()));
    std::fs::create_dir_all(short.join("mount")).unwrap();
    let base = long_path(&short);
    let mount = base.join("mount");
    let vhd = base.join("disk.vhd");
    let made = diskpart(&format!(
        "create vdisk file=\"{}\" maximum=64 type=expandable\nattach vdisk\ncreate partition primary\nformat fs=ntfs quick label=pbdata\nassign mount=\"{}\"\n",
        vhd.display(),
        mount.display()
    ));
    assert!(made.is_ok(), "diskpart failed: {made:?}");

    let data = mount.join("data");
    let mut engine = Kill(
        Command::new(EXE)
            .args(["--headless", "--data-dir"])
            .arg(&data)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let class = Names::new(Some(&data)).window_class;
    let deadline = Instant::now() + Duration::from_secs(30);
    while WindowHandle::find(&class).is_none() {
        assert!(
            engine.0.try_wait().unwrap().is_none(),
            "the engine exited before its window appeared"
        );
        assert!(Instant::now() < deadline, "no engine window after 30 s");
        std::thread::sleep(Duration::from_millis(50));
    }
    // The engine holds its database on the disk now.
    assert!(data.join("segments").exists());

    let detached = diskpart(&format!(
        "select vdisk file=\"{}\"\ndetach vdisk\n",
        vhd.display()
    ));
    let already = detached
        .as_ref()
        .err()
        .is_some_and(|text| text.contains("already detached"));
    assert!(
        detached.is_ok() || already,
        "detach failed (the engine may still hold the disk): {detached:?}"
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = engine.0.try_wait().unwrap() {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "the engine still runs 30 s after its data disk was detached ({detached:?})"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(status.success(), "{status:?}");
    let _ = std::fs::remove_dir_all(&base);
}
