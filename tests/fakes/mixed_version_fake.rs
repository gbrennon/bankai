use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bankai_core::{
    Bump, CratePublisherPort, ManifestReaderPort, Project, ProjectDiscoveryPort,
    ProjectMetadataUpdaterPort, VersionPort,
};

pub struct MixedVersionFake {
    pub project: Project,
    pub bumped: Rc<RefCell<Vec<(String, Bump)>>>,
    pub updates: Rc<RefCell<Vec<String>>>,
    pub publishes: Rc<RefCell<Vec<bool>>>,
}

impl ManifestReaderPort for MixedVersionFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }
}

impl ProjectDiscoveryPort for MixedVersionFake {
    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.project.clone())
    }
}

impl VersionPort for MixedVersionFake {
    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        current: &str,
        bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        self.bumped.borrow_mut().push((current.to_owned(), bump));
        Ok("2.0.0".to_owned())
    }
}

impl ProjectMetadataUpdaterPort for MixedVersionFake {
    fn update_project_versions(
        &self,
        _project: &Project,
        target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.updates.borrow_mut().push(target.to_owned());
        Ok(())
    }
}

impl CratePublisherPort for MixedVersionFake {
    fn publish(&self, _project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes.borrow_mut().push(dry_run);
        Ok(())
    }
}
