use std::error::Error;

use crate::Project;

pub trait ProjectMetadataUpdaterPort {
    fn update_project_versions(
        &self,
        project: &Project,
        target_version: &str,
    ) -> Result<(), Box<dyn Error>>;
}
