use super::rewriter::VirtualFileLoader;
use super::visitor::OffsetVisitor;
use super::offset_callsites::OffsetCallSites;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::{interface::Compiler, Config};
use rustc_middle::ty::TyCtxt;
use std::sync::Mutex;

// Probe cargo invocations and noop if needed (e.g. rustc --print=cfg)
pub struct PassthroughCallbacks;
impl rustc_driver::Callbacks for PassthroughCallbacks {}

pub struct AnalyzerCallbacks {
    offset_callsites: Option<OffsetCallSites>,
}

impl AnalyzerCallbacks {
    pub fn new() -> Self {
        Self { offset_callsites: None }
    }
}

impl Callbacks for AnalyzerCallbacks {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let mut visitor = OffsetVisitor::new(tcx);
        tcx.hir_visit_all_item_likes_in_crate(&mut visitor);
        self.offset_callsites = Some(visitor.offset_callsites());

        Compilation::Stop
    }
}

pub struct RewriterCallbacks {
    offset_callsites: Option<OffsetCallSites>,
}

impl RewriterCallbacks {
    pub fn new(mut analyzer: AnalyzerCallbacks) -> Self {
        let offset_callsites = analyzer.offset_callsites.take();
        Self { offset_callsites }
    }
}

impl Callbacks for RewriterCallbacks {
    fn config(&mut self, config: &mut Config) {
        config.file_loader = Some(Box::new(VirtualFileLoader {
            offset_callsites: Mutex::new(self.offset_callsites.take().unwrap())
        }))
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, _tcx: TyCtxt<'tcx>) -> Compilation {
        Compilation::Continue
    }
}
