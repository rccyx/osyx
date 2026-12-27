use super::{
    BLOCK, Block, Bus, Error, Options,
    bus::Endpoint,
    error::{
        DescriptorMismatchSnafu, InspectDescriptorSnafu,
        OpenDeviceSnafu,
    },
    guard,
};
use nix::fcntl::OFlag;
use snafu::{ResultExt, ensure};
use std::{
    fs::File,
    os::unix::fs::{FileTypeExt, MetadataExt},
};
use zbus::{OwnedFd, Variant};

pub struct ImageRequest<'a> {
    pub target: &'a Block,
    pub write: bool,
}

pub struct ImageDevice {
    pub file: File,
    pub size: u64,
    pub number: u64,
}

impl Bus {
    pub async fn open_image(
        &self,
        request: ImageRequest<'_>,
    ) -> Result<ImageDevice, Error> {
        let ImageRequest { target, write } = request;
        let storage = self.snapshot().await?;
        let drive = storage.drive(&target.device)?;
        target.same(&drive.block)?;
        guard::idle(drive, write)?;
        let device = &drive.block.device;
        let flags = OFlag::O_EXCL
            | OFlag::O_CLOEXEC
            | if write { OFlag::O_SYNC } else { OFlag::empty() };
        let options =
            Options::from([("flags", Variant::from(flags.bits()))]);
        let fd: OwnedFd = self
            .proxy(Endpoint {
                path: drive.block.object.as_str(),
                interface: BLOCK,
            })
            .await?
            .call(
                "OpenDevice",
                &(if write { "rw" } else { "r" }, options),
            )
            .await
            .context(OpenDeviceSnafu { device })?;
        let file = File::from(std::os::fd::OwnedFd::from(fd));
        let meta = file
            .metadata()
            .context(InspectDescriptorSnafu { device })?;
        ensure!(
            meta.file_type().is_block_device()
                && meta.rdev() == drive.block.number,
            DescriptorMismatchSnafu { device }
        );
        guard::device(&drive.block)?;
        Ok(ImageDevice {
            file,
            size: drive.block.size,
            number: drive.block.number,
        })
    }
}
