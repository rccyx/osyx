use super::{Error, error::CapacitySnafu};
use nix::sys::statvfs::statvfs;
use snafu::ResultExt;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Space {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub reserved: u64,
}

pub fn capacity(path: &Path) -> Result<Space, Error> {
    let stats = statvfs(path).context(CapacitySnafu { path })?;
    let block = stats.fragment_size();
    let total = stats.blocks().saturating_mul(block);
    let free = stats.blocks_free().saturating_mul(block);
    let available = stats.blocks_available().saturating_mul(block);
    Ok(Space {
        total,
        used: total.saturating_sub(free),
        available,
        reserved: free.saturating_sub(available),
    })
}
