use std::sync::{Mutex, Arc};
use rustc_span::source_map::FileLoader;
use std::{fs, io};
use std::path::{Path, PathBuf};
use super::offset_callsites::{OffsetCallSites, Location};

pub(super) struct VirtualFileLoader {
    pub offset_callsites: Mutex<OffsetCallSites>,
}

impl VirtualFileLoader {
    fn get_locations(&self, path: &Path) -> Option<Vec<Location>> {
        let mut offset_callsites = self.offset_callsites.lock().ok()?;
        offset_callsites.remove(path)
    }
}

impl FileLoader for VirtualFileLoader {
    fn file_exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        let locations = self.get_locations(path);
        Rewriter::rewrite_file(path, locations)
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        Ok(fs::read(path)?.into())
    }

    fn current_directory(&self) -> io::Result<PathBuf> {
        std::env::current_dir()
    }
}

struct Rewriter;

impl Rewriter {
    const IMPORT_STMT: &str = "use runtime_logger::RawPtrLoggerExt as _;";

    // TODO: `IMPORT_STMT` is not currently inserted into nested modules that require the runtime.
    // Add implementation here if C2Rust supports emitting nested modules.
    fn rewrite_file(path: &Path, locations: Option<Vec<Location>>) -> io::Result<String> {
        let mut content = fs::read_to_string(path)?;

        let Some(mut locations) = locations else {
            return Ok(content);
        };

        locations.sort_by(|a, b| b.lo.cmp(&a.lo));

        let mut file_changed = false;

        for location in &locations {
            assert!(location.lo <= location.hi && location.hi() <= content.len());

            content.replace_range(location.lo()..location.hi(), "trkoff");
            file_changed = true;
        }

        if file_changed {
            content.push_str(&format!("\n{}\n", Self::IMPORT_STMT));
            println!("Rewrote {} raw pointer offset(s) in '{:?}'", locations.len(), path);
        }

        Ok(content)
    }
}
