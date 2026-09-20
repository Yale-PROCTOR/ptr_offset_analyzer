use rustc_index::IndexVec;
use rustc_middle::mir::{
    visit::MutVisitor, Local, LocalDecl, Location, Operand, Terminator, TerminatorKind,
};
use rustc_middle::ty::{TyCtxt, TyKind, Mutability};
use rustc_span::def_id::DefId;
use rustc_span::{sym, Symbol};

pub(super) struct OffsetRewriter<'a, 'tcx> {
    tcx: TyCtxt<'tcx>,
    local_decls: &'a IndexVec<Local, LocalDecl<'tcx>>,
    tracking_def_id_const: DefId,
    tracking_def_id_mut: DefId,
    offset_sym: Symbol,
}

impl<'a, 'tcx> OffsetRewriter<'a, 'tcx> {
    const OFFSET_FN_NAME: &'static str = "offset";

    pub(super) fn new(tcx: TyCtxt<'tcx>, local_decls: &'a IndexVec<Local, LocalDecl<'tcx>>, tracking_def_id_const: DefId, tracking_def_id_mut: DefId) -> Self {
        Self {
            tcx,
            local_decls,
            tracking_def_id_const,
            tracking_def_id_mut,
            offset_sym: Symbol::intern(Self::OFFSET_FN_NAME),
        }
    }

    fn is_offset_fn(&self, callee_def_id: DefId) -> bool {
        self.tcx.item_name(callee_def_id) == self.offset_sym
            && self.tcx.crate_name(callee_def_id.krate) == sym::core
    }

    fn rewrite_offset_terminator(&self, terminator: &mut Terminator<'tcx>, location: Location) -> Option<()> {
        let TerminatorKind::Call { func, args, .. } = &mut terminator.kind else {
            return None;
        };

        let (callee_def_id, _) = func.const_fn_def()?;
        
        if self.is_offset_fn(callee_def_id) {
            let receiver = args.first()?;

            let arg_ty = receiver.node.ty(self.local_decls, self.tcx);

            if let TyKind::RawPtr(pointee_ty, mutable) = *arg_ty.kind() {
                let tracking_args = self.tcx.mk_args(&[pointee_ty.into()]);
                
                let target_def_id = match mutable {
                    Mutability::Not => self.tracking_def_id_const,
                    Mutability::Mut => self.tracking_def_id_mut,
                };

                *func = Operand::function_handle(
                    self.tcx,
                    target_def_id,
                    tracking_args,
                    terminator.source_info.span,
                );

                println!("Rewrote raw pointer offset in '{:?}' of '{:?}'", location.block, callee_def_id);
            }
        }

        Some(())
    }
}

impl<'a, 'tcx> MutVisitor<'tcx> for OffsetRewriter<'a, 'tcx> {
    fn tcx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn visit_terminator(&mut self, terminator: &mut Terminator<'tcx>, location: Location) {
        self.rewrite_offset_terminator(terminator, location);
        self.super_terminator(terminator, location);
    }
}