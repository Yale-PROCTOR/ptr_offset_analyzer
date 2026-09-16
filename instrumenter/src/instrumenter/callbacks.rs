use super::file_loader::VirtualFileLoader;
use super::rewriter::OffsetRewriter;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::{interface::Compiler, Config, DEFAULT_QUERY_PROVIDERS};
use rustc_middle::{mir::visit::MutVisitor, ty::TyCtxt};
use rustc_span::{def_id::LocalDefId, Symbol};

// Probe cargo invocations and noop if needed (e.g. rustc --print=cfg)
pub struct PassthroughCallbacks;
impl rustc_driver::Callbacks for PassthroughCallbacks {}

pub struct MirRewriterCallbacks;

impl MirRewriterCallbacks {
    const TRACKING_ITEM_NAME: &str = "tracking_offset";

    const REWRITTEN_MIR: for<'tcx> fn(TyCtxt<'tcx>, LocalDefId) -> &'tcx rustc_middle::mir::Body<'tcx> = |tcx, def| {
        let mut body = (DEFAULT_QUERY_PROVIDERS.optimized_mir)(tcx, def).clone();

        let tracking_sym = Symbol::intern(Self::TRACKING_ITEM_NAME);
        let tracking_def_id = tcx.get_diagnostic_item(tracking_sym).unwrap();
        
        let basic_blocks = body.basic_blocks.as_mut_preserves_cfg();
        let local_decls = &body.local_decls;
        let mut rewriter = OffsetRewriter::new(tcx, local_decls, tracking_def_id);
        for (block, data) in basic_blocks.iter_enumerated_mut() {
            rewriter.visit_basic_block_data(block, data);
        }

        tcx.arena.alloc(body)
    };
}

impl Callbacks for MirRewriterCallbacks {
    fn config(&mut self, config: &mut Config) {
        config.file_loader = Some(Box::new(VirtualFileLoader {}));
        config.override_queries = Some(|_session, queries| {
            queries.optimized_mir = Self::REWRITTEN_MIR;
        });
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, _tcx: TyCtxt<'tcx>) -> Compilation {
        Compilation::Continue
    }
}
