use std::error::Error;
use std::path::{Path, PathBuf};

pub trait ManifestReaderPort {
    fn find_manifest(&self, start: &Path) -> Result<PathBuf, Box<dyn Error>>;
}
