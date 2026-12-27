use std::error::Error;
use std::path::{Path, PathBuf};

use crate::{Bump, Project};

pub trait ApplicationPort {
    fn find_manifest(&self, start: &Path) -> Result<PathBuf, Box<dyn Error>>;
    fn discover_project(&self, manifest: &Path) -> Result<Project, Box<dyn Error>>;
    fn validate_version(&self, version: &str) -> Result<(), Box<dyn Error>>;
    fn bump_version(&self, current: &str, bump: Bump) -> Result<String, Box<dyn Error>>;
    fn update_project_versions(
        &self,
        project: &Project,
        target_version: &str,
    ) -> Result<(), Box<dyn Error>>;
    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>>;
}
