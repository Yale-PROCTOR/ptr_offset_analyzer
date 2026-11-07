#![feature(rustc_private)]
#![allow(internal_features)]
#![feature(rustc_attrs)]
#![feature(core_intrinsics, const_eval_select)]

use std::fs::OpenOptions;
use std::intrinsics::const_eval_select;
use std::io::{self, BufWriter, Write};
use std::backtrace::Backtrace;
use serde::Serialize;
use std::collections::BTreeSet;
use std::panic::Location;
use std::ptr::NonNull;
use std::sync::{LazyLock, Mutex};
use std::env;

#[derive(Serialize)]
struct NegativeOffsetInfo {
    file: &'static str,
    line: u32,
    col: u32,
    /// The pointer method called, e.g. `offset`, `sub` or `wrapping_byte_add`.
    method: &'static str,
    /// The move as a signed count, negative: elements, or bytes for the
    /// `byte_` methods.
    value: isize,
    bt: String,
}

/// The signed count a method moves its pointer by.
mod displacement {
    /// `offset`-like: the count is already signed.
    pub(super) const fn signed(count: isize) -> isize {
        count
    }

    /// `add`-like: a negative count cast to `usize` moves backward.
    pub(super) const fn add(count: usize) -> isize {
        count as isize
    }

    /// `sub`-like: a backward move, unless the count is a negative cast to
    /// `usize` (then `wrapping_sub` moves forward).
    pub(super) const fn sub(count: usize) -> isize {
        (count as isize).wrapping_neg()
    }
}

/// Defines a stand-in for a pointer method, with the method's own signature,
/// that the instrumenter calls instead of it. It logs the call if it moves the
/// pointer backward, then calls the method. The diagnostic item is
/// `tracking_<method>_<const|mut|nonnull>`, which the instrumenter resolves.
///
/// It is a `const fn`, as the methods are, so that calls evaluated at compile
/// time (in a `const` item, or a `const fn` called from one) still compile:
/// those only move the pointer, and only runtime calls are logged.
macro_rules! tracking {
    ($item:expr, $name:ident, [$($generics:tt)*], $ptr:ty, $method:ident, $count:ty, $kind:ident) => {
        #[track_caller]
        #[rustc_diagnostic_item = $item]
        #[allow(unused_unsafe)]
        pub const unsafe fn $name<$($generics)*>(ptr: $ptr, count: $count) -> $ptr {
            let value = displacement::$kind(count);
            if value < 0 {
                const_eval_select(
                    (Location::caller(), stringify!($method), value),
                    at_compile_time,
                    log_negative_offset,
                );
            }
            unsafe { ptr.$method(count) }
        }
    };
}

/// The methods of `*const T` and `*mut T` that move the pointer: a module per
/// method, with its `tracking_const` and `tracking_mut`.
macro_rules! tracking_raw {
    ($method:ident, $count:ty, $kind:ident, [$($generics:tt)*]) => {
        pub mod $method {
            use super::*;
            tracking!(
                concat!("tracking_", stringify!($method), "_const"),
                tracking_const, [$($generics)*], *const T, $method, $count, $kind
            );
            tracking!(
                concat!("tracking_", stringify!($method), "_mut"),
                tracking_mut, [$($generics)*], *mut T, $method, $count, $kind
            );
        }
    };
}

tracking_raw!(offset, isize, signed, [T]);
tracking_raw!(byte_offset, isize, signed, [T: ?Sized]);
tracking_raw!(wrapping_offset, isize, signed, [T]);
tracking_raw!(wrapping_byte_offset, isize, signed, [T: ?Sized]);
tracking_raw!(add, usize, add, [T]);
tracking_raw!(byte_add, usize, add, [T: ?Sized]);
tracking_raw!(wrapping_add, usize, add, [T]);
tracking_raw!(wrapping_byte_add, usize, add, [T: ?Sized]);
tracking_raw!(sub, usize, sub, [T]);
tracking_raw!(byte_sub, usize, sub, [T: ?Sized]);
tracking_raw!(wrapping_sub, usize, sub, [T]);
tracking_raw!(wrapping_byte_sub, usize, sub, [T: ?Sized]);

/// The methods of `NonNull<T>` that move the pointer.
pub mod nonnull {
    use super::*;
    tracking!("tracking_offset_nonnull", offset, [T], NonNull<T>, offset, isize, signed);
    tracking!("tracking_byte_offset_nonnull", byte_offset, [T: ?Sized], NonNull<T>, byte_offset, isize, signed);
    tracking!("tracking_add_nonnull", add, [T], NonNull<T>, add, usize, add);
    tracking!("tracking_byte_add_nonnull", byte_add, [T: ?Sized], NonNull<T>, byte_add, usize, add);
    tracking!("tracking_sub_nonnull", sub, [T], NonNull<T>, sub, usize, sub);
    tracking!("tracking_byte_sub_nonnull", byte_sub, [T: ?Sized], NonNull<T>, byte_sub, usize, sub);
}

/// A backward move evaluated at compile time: nothing to log.
const fn at_compile_time(_: &'static Location<'static>, _: &'static str, _: isize) {}

/// The sites logged so far by this process, as `(file, line, column)`.
static LOGGED: Mutex<BTreeSet<(&'static str, u32, u32)>> = Mutex::new(BTreeSet::new());

/// Log the first backward move at each site, once per process: a record with
/// its method, value and backtrace. Later hits at the site log nothing, so the
/// log and its cost follow the number of sites, not of hits (a hot loop
/// reached 24 M hits, 69 GiB, for two sites). Since every test vector runs
/// in its own process, each vector reaching a site still logs it.
#[inline(never)]
fn log_negative_offset(caller: &'static Location<'static>, method: &'static str, value: isize) {
    let site = (caller.file(), caller.line(), caller.column());
    if !LOGGED.lock().unwrap_or_else(|e| e.into_inner()).insert(site) {
        return;
    }

    let result = write_log(NegativeOffsetInfo {
        file: caller.file(),
        line: caller.line(),
        col: caller.column(),
        method,
        value,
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
