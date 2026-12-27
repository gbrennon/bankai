use std::error::Error;
use std::path::{Path, PathBuf};

use bankai_core::{
    Bump, CratePublisherPort, ManifestReaderPort, Project, ProjectDiscoveryPort,
    ProjectMetadataUpdaterPort, VersionPort,
};
use bankai_infrastructure as infrastructure;

#[derive(Debug, Default)]
pub struct InfrastructureAdapter;

impl ManifestReaderPort for InfrastructureAdapter {
    fn find_manifest(&self, start: &Path) -> Result<PathBuf, Box<dyn Error>> {
        Ok(infrastructure::find_manifest(start)?)
    }
}

impl ProjectDiscoveryPort for InfrastructureAdapter {
    fn discover_project(&self, manifest: &Path) -> Result<Project, Box<dyn Error>> {
        Ok(infrastructure::discover_project(manifest)?)
    }
}

impl VersionPort for InfrastructureAdapter {
    fn validate_version(&self, version: &str) -> Result<(), Box<dyn Error>> {
        infrastructure::validate_version(version)
    }

    fn bump_version(&self, current: &str, bump: Bump) -> Result<String, Box<dyn Error>> {
        Ok(infrastructure::bump_version(current, bump)?)
    }
}

impl ProjectMetadataUpdaterPort for InfrastructureAdapter {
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
}

impl CratePublisherPort for InfrastructureAdapter {
    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>> {
        infrastructure::publish(project, dry_run)
    }
}
