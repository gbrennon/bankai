use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bankai_core::{
    Bump, CratePublisherPort, ManifestReaderPort, Project, ProjectDiscoveryPort,
    ProjectMetadataUpdaterPort, VersionPort,
};

pub struct PublishDryRunFake {
    pub project: Project,
    pub publishes: Rc<RefCell<Vec<(String, bool)>>>,
}

impl ManifestReaderPort for PublishDryRunFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }
}

impl ProjectDiscoveryPort for PublishDryRunFake {
    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.project.clone())
    }
}

impl VersionPort for PublishDryRunFake {
    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        _current: &str,
        _bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        Err("publish scenario should not bump a version".into())
    }
}

impl ProjectMetadataUpdaterPort for PublishDryRunFake {
    fn update_project_versions(
        &self,
        _project: &Project,
        _target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        Err("publish scenario should not update versions".into())
    }
}

impl CratePublisherPort for PublishDryRunFake {
    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes
            .borrow_mut()
            .push((project.packages()[0].name.clone(), dry_run));
        Ok(())
    }
}
