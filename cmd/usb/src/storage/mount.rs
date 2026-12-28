use super::{
    Block, Bus, DRIVE, Drive, Error, FS, Options, Storage,
    bus::Endpoint,
    error::{
        AlreadyMountedSnafu, MountSnafu, NotMountableSnafu,
        NotMountedSnafu, ParentGoneSnafu, PowerOffSnafu,
        SharedEnclosureSnafu, StillMountedSnafu, SystemDriveSnafu,
        UnmountSnafu,
    },
    guard,
};
use snafu::{OptionExt, ResultExt, ensure};
use zbus::Variant;

pub struct MountRequest<'a> {
    pub target: &'a Block,
    pub readonly: bool,
}

impl Bus {
    pub async fn mount(
        &self,
        request: MountRequest<'_>,
    ) -> Result<String, Error> {
        let storage = self.snapshot().await?;
        let block = storage.volume(&request.target.device)?;
        request.target.same(block)?;
        guard::device(block)?;
        let device = &block.device;
        ensure!(block.mountable, NotMountableSnafu { device });
        ensure!(
            block.mounts.is_empty(),
            AlreadyMountedSnafu { device }
        );
        let mut options = Options::new();
        if request.readonly {
            options.insert("options", Variant::from("ro"));
        }
        self.proxy(Endpoint {
            path: block.object.as_str(),
            interface: FS,
        })
        .await?
        .call("Mount", &(options,))
        .await
        .context(MountSnafu { device })
    }

    pub async fn unmount(
        &self,
        expected: &Block,
    ) -> Result<(), Error> {
        let storage = self.snapshot().await?;
        let block = storage.volume(&expected.device)?;
        expected.same(block)?;
        self._unmount(block).await
    }

    // reading or writing a whole drive needs all of it unmounted
    pub async fn release(&self, target: &Block) -> Result<(), Error> {
        let storage = self.snapshot().await?;
        target.same(storage.target(&target.device)?)?;
        let device = &target.device;
        let drive = storage
            .drives
            .iter()
            .find(|drive| {
                drive.block.device == *device
                    || drive
                        .volumes
                        .iter()
                        .any(|volume| volume.device == *device)
            })
            .context(ParentGoneSnafu { device })?;
        ensure!(!drive.block.system, SystemDriveSnafu { device });
        for block in &drive.volumes {
            guard::can_unmount(block)?;
        }
        for block in drive
            .volumes
            .iter()
            .filter(|block| !block.mounts.is_empty())
        {
            self._unmount(block).await?;
        }
        Ok(())
    }

    pub async fn eject(
        &self,
        expected: &Block,
    ) -> Result<String, Error> {
        let storage = self.snapshot().await?;
        let drive = storage.drive(&expected.device)?;
        expected.same(&drive.block)?;
        _ejectable(&storage, drive)?;
        for block in drive
            .volumes
            .iter()
            .filter(|block| !block.mounts.is_empty())
        {
            self._unmount(block).await?;
        }
        let storage = self.snapshot().await?;
        let current = storage.drive(&expected.device)?;
        expected.same(&current.block)?;
        ensure!(
            current
                .volumes
                .iter()
                .all(|block| block.mounts.is_empty()),
            StillMountedSnafu {
                device: &expected.device
            }
        );
        guard::idle(current, false)?;
        if !current.power_off {
            return Ok(
                "Volumes unmounted. Drive does not support power-off."
                    .into(),
            );
        }
        self._power_off(current).await?;
        Ok("Drive powered off. Safe to remove.".into())
    }

    async fn _unmount(&self, block: &Block) -> Result<(), Error> {
        guard::device(block)?;
        guard::can_unmount(block)?;
        let device = &block.device;
        ensure!(!block.mounts.is_empty(), NotMountedSnafu { device });
        self.proxy(Endpoint {
            path: block.object.as_str(),
            interface: FS,
        })
        .await?
        .call("Unmount", &(Options::new(),))
        .await
        .context(UnmountSnafu { device })
    }

    async fn _power_off(&self, drive: &Drive) -> Result<(), Error> {
        self.proxy(Endpoint {
            path: drive.object.as_str(),
            interface: DRIVE,
        })
        .await?
        .call("PowerOff", &(Options::new(),))
        .await
        .context(PowerOffSnafu {
            device: &drive.block.device,
        })
    }
}

fn _ejectable(storage: &Storage, drive: &Drive) -> Result<(), Error> {
    guard::device(&drive.block)?;
    let device = &drive.block.device;
    ensure!(!drive.block.system, SystemDriveSnafu { device });
    let shared = storage.drives.iter().any(|other| {
        other.object != drive.object && other.sibling == drive.sibling
    });
    ensure!(
        drive.sibling.is_empty() || !shared,
        SharedEnclosureSnafu { device }
    );
    for block in &drive.volumes {
        guard::can_unmount(block)?;
    }
    Ok(())
}
