use super::file_loader::VirtualFileLoader;
use super::rewriter::OffsetRewriter;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::{interface::Compiler, Config, DEFAULT_QUERY_PROVIDERS};
use rustc_middle::{mir::visit::MutVisitor, ty::TyCtxt};
use rustc_span::{def_id::LocalDefId, Symbol};
use rustc_data_structures::steal::Steal;

// Probe cargo invocations and noop if needed (e.g. rustc --print=cfg)
pub struct PassthroughCallbacks;
impl rustc_driver::Callbacks for PassthroughCallbacks {}

pub struct MirRewriterCallbacks;

impl MirRewriterCallbacks {
    const TRACKING_ITEM_NAME_CONST: &str = "tracking_offset_const";
    const TRACKING_ITEM_NAME_MUT: &str = "tracking_offset_mut";

    const REWRITTEN_MIR: for<'tcx> fn(TyCtxt<'tcx>, LocalDefId) -> &'tcx Steal<rustc_middle::mir::Body<'tcx>> = |tcx, def| {
        let steal = (DEFAULT_QUERY_PROVIDERS.mir_drops_elaborated_and_const_checked)(tcx, def);
        let mut body = steal.steal();
        
        let tracking_sym_const = Symbol::intern(Self::TRACKING_ITEM_NAME_CONST);
        let tracking_def_id_const = tcx.get_diagnostic_item(tracking_sym_const).unwrap();

        let tracking_sym_mut = Symbol::intern(Self::TRACKING_ITEM_NAME_MUT);
        let tracking_def_id_mut = tcx.get_diagnostic_item(tracking_sym_mut).unwrap();
        
        let basic_blocks = body.basic_blocks.as_mut_preserves_cfg();
        let local_decls = &body.local_decls;
        let mut rewriter = OffsetRewriter::new(tcx, local_decls, tracking_def_id_const, tracking_def_id_mut);
        
        for (block, data) in basic_blocks.iter_enumerated_mut() {
            rewriter.visit_basic_block_data(block, data);
        }

        tcx.arena.alloc(Steal::new(body))
    };
}

impl Callbacks for MirRewriterCallbacks {
    fn config(&mut self, config: &mut Config) {
        config.file_loader = Some(Box::new(VirtualFileLoader {}));
        config.override_queries = Some(|_session, queries| {
            queries.mir_drops_elaborated_and_const_checked = Self::REWRITTEN_MIR;
        });
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, _tcx: TyCtxt<'tcx>) -> Compilation {
        Compilation::Continue
    }
}
