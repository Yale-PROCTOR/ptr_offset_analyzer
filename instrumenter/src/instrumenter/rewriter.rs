use rustc_index::IndexVec;
use rustc_middle::mir::{
    visit::MutVisitor, Local, LocalDecl, Location, Operand, Terminator, TerminatorKind,
};
use rustc_middle::ty::{Ty, TyCtxt, TyKind, Mutability};
use rustc_span::def_id::DefId;
use rustc_span::{sym, Symbol};

/// The pointer methods of `core` that can move a pointer backward. Each has a
/// stand-in in the runtime, `tracking_<method>_<const|mut|nonnull>`, with the
/// method's own signature. `NonNull` has the first six only.
const TRACKED_METHODS: &[&str] = &[
    "offset", "byte_offset", "add", "byte_add", "sub", "byte_sub",
    "wrapping_offset", "wrapping_byte_offset", "wrapping_add", "wrapping_byte_add",
    "wrapping_sub", "wrapping_byte_sub",
];

pub(super) struct OffsetRewriter<'a, 'tcx> {
    tcx: TyCtxt<'tcx>,
    local_decls: &'a IndexVec<Local, LocalDecl<'tcx>>,
    tracked: Vec<Symbol>,
    non_null: Option<DefId>,
}

impl<'a, 'tcx> OffsetRewriter<'a, 'tcx> {
    pub(super) fn new(tcx: TyCtxt<'tcx>, local_decls: &'a IndexVec<Local, LocalDecl<'tcx>>) -> Self {
        Self {
            tcx,
            local_decls,
            tracked: TRACKED_METHODS.iter().map(|name| Symbol::intern(name)).collect(),
            non_null: tcx.get_diagnostic_item(sym::NonNull),
        }
    }

    /// The tracked method `callee` is, if it is one of `core`'s.
    fn tracked_method(&self, callee_def_id: DefId) -> Option<Symbol> {
        if self.tcx.crate_name(callee_def_id.krate) != sym::core {
            return None;
        }
        let name = self.tcx.item_name(callee_def_id);
        self.tracked.contains(&name).then_some(name)
    }

    /// The receiver's pointee and the stand-in's suffix: `const` or `mut` for a
    /// raw pointer, `nonnull` for `NonNull`. `None` for any other receiver, such
    /// as the integers' `wrapping_add`.
    fn receiver(&self, ty: Ty<'tcx>) -> Option<(Ty<'tcx>, &'static str)> {
        match *ty.kind() {
            TyKind::RawPtr(pointee, Mutability::Not) => Some((pointee, "const")),
            TyKind::RawPtr(pointee, Mutability::Mut) => Some((pointee, "mut")),
            TyKind::Adt(adt, args) if Some(adt.did()) == self.non_null => {
                Some((args.type_at(0), "nonnull"))
            }
            _ => None,
        }
    }

    fn rewrite_offset_terminator(&self, terminator: &mut Terminator<'tcx>, location: Location) -> Option<()> {
        let TerminatorKind::Call { func, args, .. } = &mut terminator.kind else {
            return None;
        };

        let (callee_def_id, _) = func.const_fn_def()?;
        let method = self.tracked_method(callee_def_id)?;
        let receiver = args.first()?;
        let (pointee_ty, kind) = self.receiver(receiver.node.ty(self.local_decls, self.tcx))?;

        let item = Symbol::intern(&format!("tracking_{method}_{kind}"));
        let target_def_id = self.tcx.get_diagnostic_item(item).unwrap_or_else(|| {
            panic!("the runtime has no `{item}` for `{:?}`", callee_def_id)
        });
        let tracking_args = self.tcx.mk_args(&[pointee_ty.into()]);

        *func = Operand::function_handle(
            self.tcx,
            target_def_id,
            tracking_args,
            terminator.source_info.span,
        );

        println!("Rewrote raw pointer {method} in '{:?}' of '{:?}'", location.block, callee_def_id);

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
