use super::{
    BLOCK, Block, BlockKind, DRIVE, Drive, Error, FS, Interfaces,
    Objects, PARTITION, Properties, Storage, TABLE,
    error::{
        InvalidDeviceSnafu, MissingBlockSnafu, MissingPropertySnafu,
    },
    guard::sequence,
};
use snafu::{OptionExt, ensure};
use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
use zbus::{OwnedObjectPath, OwnedVariant};

#[derive(Clone, Copy)]
struct DriveObject<'a> {
    path: &'a OwnedObjectPath,
    props: &'a Properties,
}

#[derive(Default)]
struct Children {
    root: Option<Block>,
    volumes: Vec<Block>,
    table: String,
}

#[derive(Clone, Copy)]
struct Required<'a> {
    object: &'a OwnedObjectPath,
    name: &'static str,
}

pub(super) fn storage(objects: &Objects) -> Result<Storage, Error> {
    let mut drives = Vec::new();
    for (path, interfaces) in objects {
        let Some(props) = interfaces.get(DRIVE) else {
            continue;
        };
        if _property::<String>(props, "ConnectionBus").as_deref()
            != Some("usb")
        {
            continue;
        }
        if let Some(drive) =
            _drive(DriveObject { path, props }, objects)?
        {
            drives.push(drive);
        }
    }
    drives.sort_by(|a, b| a.block.device.cmp(&b.block.device));
    Ok(Storage { drives })
}

fn _drive(
    drive: DriveObject<'_>,
    objects: &Objects,
) -> Result<Option<Drive>, Error> {
    let DriveObject { path, props } = drive;
    let Children {
        root,
        mut volumes,
        table,
    } = _children(path, objects)?;
    let Some(block) = root else {
        return Ok(None);
    };
    volumes.sort_by(|a, b| a.device.cmp(&b.device));
    let vendor =
        _property::<String>(props, "Vendor").unwrap_or_default();
    let model =
        _property::<String>(props, "Model").unwrap_or_default();
    let name = format!("{vendor} {model}").trim().to_owned();
    Ok(Some(Drive {
        object: path.clone(),
        name: if name.is_empty() {
            block.device.display().to_string()
        } else {
            name
        },
        serial: _property(props, "Serial").unwrap_or_default(),
        vendor,
        sibling: _property(props, "SiblingId").unwrap_or_default(),
        power_off: _property(props, "CanPowerOff").unwrap_or(false),
        block,
        volumes,
        table,
    }))
}

fn _children(
    drive: &OwnedObjectPath,
    objects: &Objects,
) -> Result<Children, Error> {
    let mut children = Children::default();
    for (path, interfaces) in objects {
        let Some(props) = interfaces.get(BLOCK) else {
            continue;
        };
        if _property::<OwnedObjectPath>(props, "Drive").as_ref()
            != Some(drive)
        {
            continue;
        }
        let block = _block(path, interfaces)?;
        if block.kind == BlockKind::Partition {
            children.volumes.push(block);
            continue;
        }
        if let Some(props) = interfaces.get(TABLE) {
            children.table = _property::<String>(props, "Type")
                .unwrap_or_default();
        }
        if block.mountable {
            children.volumes.push(block.clone());
        }
        children.root = Some(block);
    }
    Ok(children)
}

fn _block(
    path: &OwnedObjectPath,
    interfaces: &Interfaces,
) -> Result<Block, Error> {
    let props = interfaces.get(BLOCK).context(MissingBlockSnafu {
        object: path.as_str(),
    })?;
    let required = |name| Required { object: path, name };
    let device =
        _path(_required::<Vec<u8>>(props, required("Device"))?);
    ensure!(
        device.starts_with("/dev"),
        InvalidDeviceSnafu { device }
    );
    let number = _required(props, required("DeviceNumber"))?;
    Ok(Block {
        object: path.clone(),
        device,
        number,
        sequence: sequence(number),
        size: _required(props, required("Size"))?,
        readonly: _required(props, required("ReadOnly"))?,
        system: _property(props, "HintSystem").unwrap_or(true),
        filesystem: _property(props, "IdType").unwrap_or_default(),
        label: _property(props, "IdLabel").unwrap_or_default(),
        uuid: _property(props, "IdUUID").unwrap_or_default(),
        mounts: interfaces
            .get(FS)
            .and_then(|fs| {
                _property::<Vec<Vec<u8>>>(fs, "MountPoints")
            })
            .unwrap_or_default()
            .into_iter()
            .map(_path)
            .collect(),
        mountable: interfaces.contains_key(FS),
        kind: if interfaces.contains_key(PARTITION) {
            BlockKind::Partition
        } else {
            BlockKind::Whole
        },
    })
}

fn _required<T: TryFrom<OwnedVariant>>(
    props: &Properties,
    required: Required<'_>,
) -> Result<T, Error> {
    _property(props, required.name).context(MissingPropertySnafu {
        object: required.object.as_str(),
        name: required.name,
    })
}

fn _property<T: TryFrom<OwnedVariant>>(
    props: &Properties,
    key: &str,
) -> Option<T> {
    T::try_from(props.get(key)?.try_clone().ok()?).ok()
}

fn _path(mut bytes: Vec<u8>) -> PathBuf {
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    PathBuf::from(OsString::from_vec(bytes))
}
