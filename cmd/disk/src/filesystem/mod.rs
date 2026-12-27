use std::path::Path;

pub use error::Error;
pub use space::{Space, capacity};
pub use topology::{Device, Mount, mounts};

mod error;
mod space;
mod topology;

pub struct Snapshot {
    pub space: Space,
    pub placement: Result<Placement, Error>,
}

pub struct Placement {
    pub mount: Mount,
    pub devices: Result<Vec<Device>, Error>,
}

// capacity is the one reading the dashboard can't go without, so a
// failed mount or drive lookup stays inside the snapshot and shows in place
pub fn read(path: &Path) -> Result<Snapshot, Error> {
    let space = capacity(path)?;
    let placement = topology::mount_for(path).map(|mount| {
        let devices = topology::devices(&mount.source);
        Placement { mount, devices }
    });
    Ok(Snapshot { space, placement })
}

impl Snapshot {
    pub fn devices(&self) -> &[Device] {
        let Ok(placement) = &self.placement else {
            return &[];
        };
        placement.devices.as_deref().unwrap_or_default()
    }
}
