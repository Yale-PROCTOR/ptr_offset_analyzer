use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, FileName, source_map::SourceMap};
use std::collections::{hash_map, HashMap};
use std::fs;

pub(super) struct Rewriter;

impl Rewriter {
    const IMPORT_STMT: &str = "use runtime_logger::RawPtrLoggerExt as _;\n";

    pub(super) fn apply_rewrites(tcx: TyCtxt<'_>, offset_callsites: OffsetCallSites) {
        
        for (file_name, mut spans) in offset_callsites {
            let source_map = tcx.sess.source_map();
            
            let file_name = source_map
                .filename_for_diagnostics(&file_name)
                .to_string();

            spans.sort_by(|a, b| b.lo().cmp(&a.lo()));

            Self::rewrite_file(source_map, file_name, spans);
        }
    }

    // TODO: `IMPORT_STMT` is not currently inserted into nested modules that require the runtime.
    // Add implementation here if C2Rust supports emitting nested modules.
    fn rewrite_file(source_map: &SourceMap, file_name: String, spans: Vec<Span>) {
        let Ok(mut content) = fs::read_to_string(&file_name) else {
            return;
        };

        let mut file_changed = false;

        for span in &spans {
            let lo = source_map.lookup_byte_offset(span.lo()).pos.0 as usize;
            let hi = source_map.lookup_byte_offset(span.hi()).pos.0 as usize;

            assert!(lo <= hi && hi <= content.len());
            
            content.replace_range(lo..hi, "custom_ptr_offset");
            file_changed = true;
        }

        if file_changed {
            content.insert_str(0usize, Self::IMPORT_STMT);
            println!("Rewrote {} raw pointer offset(s) in '{}'", spans.len(), file_name);
            fs::write(&file_name, content).unwrap();
        }
    }
}

pub(super) struct OffsetCallSites {
    map: HashMap<FileName, Vec<Span>>,
}

impl OffsetCallSites {
    pub(super) fn new() -> Self { 
        Self { map: HashMap::new() }
    }

    pub(super) fn push(&mut self, file_name: FileName, span: Span) {
        self.map.entry(file_name).or_default().push(span);
    }
}

impl IntoIterator for OffsetCallSites {
    type Item = (FileName, Vec<Span>);
    type IntoIter = hash_map::IntoIter<FileName, Vec<Span>>;

    fn into_iter(self) -> Self::IntoIter {
        self.map.into_iter()
    }
}
