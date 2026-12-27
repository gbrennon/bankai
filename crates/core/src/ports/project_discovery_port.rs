use std::error::Error;
use std::path::Path;

use crate::Project;

pub trait ProjectDiscoveryPort {
    fn discover_project(&self, manifest: &Path) -> Result<Project, Box<dyn Error>>;
}
