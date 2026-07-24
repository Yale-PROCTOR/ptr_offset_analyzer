#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

struct DriverCallbacks;

impl rustc_driver::Callbacks for DriverCallbacks {}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: ptr_offset_analyzer [OPTIONS] <PROJECT_PATH>");
        return;
    }

    let mut callbacks = DriverCallbacks;
    rustc_driver::run_compiler(&args[1..], &mut callbacks);
}
