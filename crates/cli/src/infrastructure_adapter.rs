use std::error::Error;
use std::path::{Path, PathBuf};

use bankai_core::{ApplicationPort, Bump, Project};
use bankai_infrastructure as infrastructure;

#[derive(Debug, Default)]
pub struct InfrastructureAdapter;

impl ApplicationPort for InfrastructureAdapter {
    fn find_manifest(&self, start: &Path) -> Result<PathBuf, Box<dyn Error>> {
        Ok(infrastructure::find_manifest(start)?)
    }

    fn discover_project(&self, manifest: &Path) -> Result<Project, Box<dyn Error>> {
        Ok(infrastructure::discover_project(manifest)?)
    }

    fn validate_version(&self, version: &str) -> Result<(), Box<dyn Error>> {
        infrastructure::validate_version(version)
    }

    fn bump_version(&self, current: &str, bump: Bump) -> Result<String, Box<dyn Error>> {
        Ok(infrastructure::bump_version(current, bump)?)
    }

    fn update_project_versions(
        &self,
        project: &Project,
        target_version: &str,
    ) -> Result<(), Box<dyn Error>> {
        Ok(infrastructure::update_project_versions(
            project,
            target_version,
        )?)
    }

    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>> {
        infrastructure::publish(project, dry_run)
    }
}
