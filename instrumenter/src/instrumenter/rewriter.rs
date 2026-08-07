use std::sync::Arc;
use rustc_span::source_map::FileLoader;
use std::{fs, io};
use std::path::{Path, PathBuf};
use super::offset_callsites::{OFFSET_CALLSITES, Location};

pub(super) struct VirtualFileLoader;

impl FileLoader for VirtualFileLoader {
    fn file_exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        Rewriter::rewrite_file(path)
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
    const IMPORT_STMT: &str = "use runtime_logger::RawPtrLoggerExt as _;\n";

    // TODO: `IMPORT_STMT` is not currently inserted into nested modules that require the runtime.
    // Add implementation here if C2Rust supports emitting nested modules.
    fn rewrite_file(path: &Path) -> io::Result<String> {
        let mut content = fs::read_to_string(path)?;

        let Some(mut locations) = Self::get_locations(path) else {
            return Ok(content);
        };

        locations.sort_by(|a, b| b.lo.cmp(&a.lo));

        let mut file_changed = false;

        for location in &locations {
            assert!(location.lo <= location.hi && location.hi <= content.len());

            content.replace_range(location.lo..location.hi, "tracking_offset");
            file_changed = true;
        }

        if file_changed {
            content.insert_str(0usize, Self::IMPORT_STMT);
            println!("Rewrote {} raw pointer offset(s) in '{:?}'", locations.len(), path);
        }

        Ok(content)
    }

    fn get_locations(path: &Path) -> Option<Vec<Location>> {
        let mut offset_callsites = OFFSET_CALLSITES.lock().unwrap();
        let container = offset_callsites.as_mut()?; 
        container.remove(path)
    }
}
