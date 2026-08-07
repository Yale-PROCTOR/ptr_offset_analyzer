use rustc_middle::ty::TyCtxt;
use rustc_hir::intravisit::{self, Visitor};
use rustc_middle::hir::nested_filter;
use rustc_hir::{Expr, ExprKind};
use rustc_span::FileName;
use super::offset_callsites::{OFFSET_CALLSITES, OffsetCallSites, Location};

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

    pub(super) fn write_data(self) {
        *OFFSET_CALLSITES.lock().unwrap() = Some(self.offset_callsites);
    }

    fn analyze_expr(&mut self, expr: &'tcx Expr<'tcx>) {
        let ExprKind::MethodCall(seg, receiver, ..) = expr.kind else {
            return;
        };

        if seg.ident.as_str() != "offset" || expr.span.from_expansion() {
            return;
        }

        let typeck = self.tcx.typeck(self.tcx.hir_enclosing_body_owner(expr.hir_id));
        if !typeck.expr_ty(receiver).is_raw_ptr() {
            return;
        }

        let source_map = self.tcx.sess.source_map();
        let file_name = source_map.span_to_filename(seg.ident.span);

        let FileName::Real(file) = file_name else {
            return;
        };

        let Some(path) = file.local_path() else {
            return;
        };
        
        self.offset_callsites.push(
            path.into(),
            Location::new(seg.ident.span, source_map)
        );
    }
}

impl<'tcx> Visitor<'tcx> for OffsetVisitor<'tcx> {
    type NestedFilter = nested_filter::OnlyBodies;

    fn maybe_tcx(&mut self) -> Self::MaybeTyCtxt {
        self.tcx
    }

    fn visit_expr(&mut self, expr: &'tcx Expr<'tcx>) {
        self.analyze_expr(expr);
        intravisit::walk_expr(self, expr);
    }
}
