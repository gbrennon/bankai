use std::error::Error;

use crate::Project;

pub trait CratePublisherPort {
    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>>;
}
