use super::rewriter::Rewriter;
use super::visitor::OffsetVisitor;

use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

pub struct DriverCallbacks;

impl Callbacks for DriverCallbacks {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let mut visitor = OffsetVisitor::new(tcx);

        tcx.hir_visit_all_item_likes_in_crate(&mut visitor);

        Rewriter::apply_rewrites(tcx, visitor.offset_callsites());

        Compilation::Stop
    }
}
