#![feature(rustc_private)]
#![allow(internal_features)]
#![feature(rustc_attrs)]

use std::fs::OpenOptions;
use std::io::{self, BufWriter, Write};
use std::backtrace::Backtrace;
use serde::Serialize;
use std::panic::Location;
use std::{env, sync::LazyLock};

// TODO: Logging can be expensive. If performance becomes an issue, try
// skipping backtraces, buffering logs, using cheaper JSON serialization,
// or skipping hot paths.

#[derive(Serialize)]
struct NegativeOffsetInfo {
    file: &'static str,
    line: u32,
    col: u32,
    value: isize,
    bt: String,
}

#[track_caller]
#[rustc_diagnostic_item = "tracking_offset_const"]
pub unsafe fn tracking_offset_const<T>(ptr: *const T, count: isize) -> *const T {
    if count < 0 {
        log_negative_offset(Location::caller(), count);
    }
    unsafe { ptr.offset(count) }
}

#[track_caller]
#[rustc_diagnostic_item = "tracking_offset_mut"]
pub unsafe fn tracking_offset_mut<T>(ptr: *mut T, count: isize) -> *mut T {
    if count < 0 {
        log_negative_offset(Location::caller(), count);
    }
    unsafe { ptr.offset(count) }
}

#[inline(never)]
fn log_negative_offset(caller: &'static Location<'static>, count: isize) {
    let result = write_log(NegativeOffsetInfo {
        file: caller.file(),
        line: caller.line(),
        col: caller.column(),
        value: count,
        bt: format!("{}", Backtrace::force_capture()),
    });

    result.unwrap_or_else(|err| {
        eprintln!("Failed to write analyzer log: {err}");
    });
}

static LOG_FILE: LazyLock<String> = LazyLock::new(|| {
    env::var("ANALYZER_LOG_FILE")
        .unwrap_or_else(|_| "PTR_ANALYSIS.jsonl".into())
});

fn write_log(info: NegativeOffsetInfo) -> io::Result<()> {
    let log_file = LOG_FILE.as_str();

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file)?;

    let mut writer = BufWriter::new(file);

    serde_json::to_writer(&mut writer, &info)?;
    writer.write_all(b"\n")?;
    writer.flush()?;

    Ok(())
}
