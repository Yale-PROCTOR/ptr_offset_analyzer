use rustc_middle::ty::TyCtxt;
use rustc_hir::intravisit::{self, Visitor};
use rustc_middle::hir::nested_filter;
use rustc_hir::{Expr, ExprKind};
use super::rewriter::OffsetCallSites;

pub(super) struct OffsetVisitor<'tcx> {
    tcx: TyCtxt<'tcx>,
    offset_callsites: OffsetCallSites,
}

impl<'tcx> OffsetVisitor<'tcx> {
    pub(super) fn new(tcx: TyCtxt<'tcx>) -> Self {
        Self { 
            tcx, 
            offset_callsites: OffsetCallSites::new()
        }
    }

    pub(super) fn offset_callsites(self) -> OffsetCallSites {
        self.offset_callsites
    }
}

impl<'tcx> Visitor<'tcx> for OffsetVisitor<'tcx> {
    type NestedFilter = nested_filter::OnlyBodies;

    fn maybe_tcx(&mut self) -> Self::MaybeTyCtxt {
        self.tcx
    }

    fn visit_expr(&mut self, expr: &'tcx Expr<'tcx>) {
        
        if let ExprKind::MethodCall(seg, receiver, ..) = expr.kind {
            
            if seg.ident.as_str() == "offset" && !expr.span.from_expansion() {
                let body_owner_id = self.tcx.hir_enclosing_body_owner(expr.hir_id);
                let typeck_results = self.tcx.typeck(body_owner_id);
                let receiver_ty = typeck_results.expr_ty(receiver);

                if receiver_ty.is_raw_ptr() {
                    let source_map = self.tcx.sess.source_map();
                    let filename = source_map.span_to_filename(seg.ident.span);
                    self.offset_callsites.push(filename, seg.ident.span);
                }
            }
        }
        intravisit::walk_expr(self, expr);
    }
}
