use std::sync::Mutex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use rustc_span::{Span, source_map::SourceMap};

pub(super) static OFFSET_CALLSITES: Mutex<Option<OffsetCallSites>> = Mutex::new(None);

pub(super) struct OffsetCallSites {
    map: HashMap<PathBuf, Vec<Location>>,
}

impl OffsetCallSites {
    pub(super) fn new() -> Self { 
        Self { map: HashMap::new() }
    }

    pub(super) fn push(&mut self, path: PathBuf, location: Location) {
        self.map.entry(path).or_default().push(location);
    }

    pub(super) fn remove(&mut self, path: &Path) -> Option<Vec<Location>> {
        self.map.remove(path)
    }
}

pub(super) struct Location {
    pub lo: u32,
    pub hi: u32,
}

impl Location {
    pub(super) fn new(span: Span, source_map: &SourceMap) -> Self {
        Self {
            lo: source_map.lookup_byte_offset(span.lo()).pos.0,
            hi: source_map.lookup_byte_offset(span.hi()).pos.0,
        }
    }

    pub(super) fn lo(&self) -> usize {
        self.lo as usize
    }
    pub(super) fn hi(&self) -> usize {
        self.hi as usize
    }
}
