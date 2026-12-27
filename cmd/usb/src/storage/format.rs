use super::{
    BLOCK, Block, BlockKind, Bus, Error, Format, Options, TABLE,
    Table,
    bus::Endpoint,
    error::{
        FormatSnafu, NoPartitionSnafu, NotPartitionSnafu,
        ParentGoneSnafu, PartitionSnafu, TableSnafu,
    },
    guard,
};
use snafu::{OptionExt, ResultExt, ensure};
use zbus::{OwnedObjectPath, Variant};

pub struct FormatRequest<'a> {
    pub target: &'a Block,
    pub format: Format,
    pub label: &'a str,
}

pub struct PrepareRequest<'a> {
    pub format: FormatRequest<'a>,
    pub table: Table,
}

// one MiB keeps the first partition aligned for every common erase block
const PARTITION_OFFSET: u64 = 1_048_576;

impl Bus {
    pub async fn format(
        &self,
        request: FormatRequest<'_>,
    ) -> Result<(), Error> {
        let storage = self.snapshot().await?;
        let block = storage.volume(&request.target.device)?;
        request.target.same(block)?;
        let device = &block.device;
        ensure!(
            block.kind == BlockKind::Partition || block.mountable,
            NotPartitionSnafu { device }
        );
        let drive = storage
            .drives
            .iter()
            .find(|drive| {
                drive
                    .volumes
                    .iter()
                    .any(|volume| volume.object == block.object)
            })
            .context(ParentGoneSnafu { device })?;
        guard::idle(drive, true)?;
        self.proxy(Endpoint {
            path: block.object.as_str(),
            interface: BLOCK,
        })
        .await?
        .call(
            "Format",
            &(request.format.native(), _label(request.label)),
        )
        .await
        .context(FormatSnafu { device })
    }

    pub async fn prepare(
        &self,
        request: PrepareRequest<'_>,
    ) -> Result<(), Error> {
        let target = request.format.target;
        let device = &target.device;
        let storage = self.snapshot().await?;
        let drive = storage.drive(device)?;
        target.same(&drive.block)?;
        guard::idle(drive, true)?;
        self.proxy(Endpoint {
            path: drive.block.object.as_str(),
            interface: BLOCK,
        })
        .await?
        .call::<_, _, ()>(
            "Format",
            &(request.table.native(), Options::new()),
        )
        .await
        .context(TableSnafu { device })?;
        self._partition(&request.format).await
    }

    async fn _partition(
        &self,
        request: &FormatRequest<'_>,
    ) -> Result<(), Error> {
        let device = &request.target.device;
        let storage = self.snapshot().await?;
        let current = storage.drive(device)?;
        request.target.same(&current.block)?;
        guard::idle(current, true)?;
        let object: OwnedObjectPath = self
            .proxy(Endpoint {
                path: current.block.object.as_str(),
                interface: TABLE,
            })
            .await?
            .call(
                "CreatePartitionAndFormat",
                &(
                    PARTITION_OFFSET,
                    0_u64,
                    "",
                    "",
                    Options::new(),
                    request.format.native(),
                    _label(request.label),
                ),
            )
            .await
            .context(PartitionSnafu { device })?;
        ensure!(object.as_str() != "/", NoPartitionSnafu { device });
        Ok(())
    }
}

fn _label(label: &str) -> Options<'_> {
    if label.is_empty() {
        Options::new()
    } else {
        Options::from([("label", Variant::from(label))])
    }
}
