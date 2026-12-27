use std::error::Error;

use crate::Bump;

pub trait VersionPort {
    fn validate_version(&self, version: &str) -> Result<(), Box<dyn Error>>;
    fn bump_version(&self, current: &str, bump: Bump) -> Result<String, Box<dyn Error>>;
}
