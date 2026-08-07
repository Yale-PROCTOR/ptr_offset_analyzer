use super::rewriter::VirtualFileLoader;
use super::visitor::OffsetVisitor;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::{interface::Compiler, Config};
use rustc_middle::ty::TyCtxt;

// Probe cargo invocations and noop if needed (e.g. rustc --print=cfg)
pub struct PassthroughCallbacks;
impl rustc_driver::Callbacks for PassthroughCallbacks {}

pub struct AnalyzerCallbacks;

impl Callbacks for AnalyzerCallbacks {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let mut visitor = OffsetVisitor::new(tcx);
        tcx.hir_visit_all_item_likes_in_crate(&mut visitor);
        visitor.write_data();

        Compilation::Stop
    }
}

pub struct RewriterCallbacks;

impl Callbacks for RewriterCallbacks {
    fn config(&mut self, config: &mut Config) {
        config.file_loader = Some(Box::new(VirtualFileLoader));
    }

    fn after_analysis<'tcx>(
        &mut self,
        _compiler: &rustc_interface::interface::Compiler,
        _tcx: rustc_middle::ty::TyCtxt<'tcx>,
    ) -> Compilation {
        Compilation::Continue
    }
}
