#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

mod instrumenter;
use instrumenter::{AnalyzerCallbacks, RewriterCallbacks, PassthroughCallbacks};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: ptr_offset_analyzer [OPTIONS] <PROJECT_PATH>");
        std::process::exit(1);
    }

    if args.iter().any(|a| a.starts_with("--print")) {
        let mut passthrough = PassthroughCallbacks;
        rustc_driver::run_compiler(&args[1..], &mut passthrough);
        return;
    }

    let mut callbacks = AnalyzerCallbacks;
    rustc_driver::run_compiler(&args[1..], &mut callbacks);

    let mut callbacks = RewriterCallbacks;
    rustc_driver::run_compiler(&args[1..], &mut callbacks);
}
