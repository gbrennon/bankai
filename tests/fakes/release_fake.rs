use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bankai_core::{
    Bump, CratePublisherPort, ManifestReaderPort, Project, ProjectDiscoveryPort,
    ProjectMetadataUpdaterPort, VersionPort,
};

pub struct ReleaseFake {
    pub projects: RefCell<Vec<Project>>,
    pub updates: Rc<RefCell<Vec<String>>>,
    pub publishes: Rc<RefCell<Vec<(String, bool)>>>,
}

impl ManifestReaderPort for ReleaseFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }
}

impl ProjectDiscoveryPort for ReleaseFake {
    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.projects.borrow_mut().remove(0))
    }
}

impl VersionPort for ReleaseFake {
    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        _current: &str,
        _bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        Err("release scenario should use the explicit version".into())
    }
}

impl ProjectMetadataUpdaterPort for ReleaseFake {
    fn update_project_versions(
        &self,
        _project: &Project,
        target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.updates.borrow_mut().push(target.to_owned());
        Ok(())
    }
}

impl CratePublisherPort for ReleaseFake {
    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes
            .borrow_mut()
            .push((project.packages()[0].version.clone(), dry_run));
        Ok(())
    }
}
