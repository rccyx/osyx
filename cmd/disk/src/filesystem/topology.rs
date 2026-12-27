use super::{
    Error,
    error::{
        FailedSnafu, JsonSnafu, ResolveSnafu, SpawnSnafu,
        UnmountedSnafu,
    },
};
use serde::{Deserialize, de::DeserializeOwned};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(test)]
#[path = "../../tests/unit/filesystem.rs"]
mod tests;

#[derive(Clone, Debug, Deserialize)]
pub struct Mount {
    pub target: PathBuf,
    pub source: String,
    pub fstype: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Device {
    pub path: PathBuf,
    #[serde(rename = "type")]
    pub kind: String,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub size: Option<u64>,
    pub tran: Option<String>,
    pub rota: Option<bool>,
    #[serde(default)]
    pub children: Vec<Self>,
}

#[derive(Deserialize)]
struct Filesystems {
    filesystems: Vec<Mount>,
}

#[derive(Deserialize)]
struct Devices {
    blockdevices: Vec<Device>,
}

pub fn mount_for(path: &Path) -> Result<Mount, Error> {
    let mut command = Command::new("findmnt");
    command
        .args([
            "--json",
            "--output",
            "TARGET,SOURCE,FSTYPE",
            "--target",
        ])
        .arg(path);
    _json::<Filesystems>(&mut command)?
        .filesystems
        .into_iter()
        .next()
        .context(UnmountedSnafu { path })
}

pub fn mounts() -> Result<Vec<Mount>, Error> {
    let mut command = Command::new("findmnt");
    command.args([
        "--json",
        "--list",
        "--real",
        "--output",
        "TARGET,SOURCE,FSTYPE",
    ]);
    let mut mounts = _json::<Filesystems>(&mut command)?.filesystems;
    mounts.sort_by(|a, b| a.target.cmp(&b.target));
    Ok(mounts)
}

// a source outside /dev, like tmpfs or overlay, has no physical drive
pub fn devices(source: &str) -> Result<Vec<Device>, Error> {
    // btrfs names a subvolume mount /dev/x[/subvolume]
    let source = source.split('[').next().unwrap_or(source);
    if !source.starts_with("/dev/") {
        return Ok(Vec::new());
    }
    let named = Path::new(source);
    let resolved =
        named.canonicalize().context(ResolveSnafu { path: named })?;
    let mut command = Command::new("lsblk");
    command.args([
        "--json",
        "--tree",
        "--inverse",
        "--bytes",
        "--paths",
        "--output",
        "PATH,TYPE,MODEL,SERIAL,SIZE,TRAN,ROTA",
    ]);
    let topology = _json::<Devices>(&mut command)?;
    let mut pending: Vec<_> = topology.blockdevices.iter().collect();
    let mut found = BTreeMap::new();
    while let Some(device) = pending.pop() {
        if device.path == resolved || device.path == named {
            _physical(device, &mut found);
        } else {
            pending.extend(&device.children);
        }
    }
    Ok(found.into_values().collect())
}

// lsblk --inverse lists a partition's parents as its children, so the
// disks below a match are the drives holding it
fn _physical(root: &Device, found: &mut BTreeMap<PathBuf, Device>) {
    let mut pending = vec![root];
    while let Some(device) = pending.pop() {
        if matches!(device.kind.as_str(), "disk" | "rom") {
            found.insert(device.path.clone(), device.clone());
        }
        pending.extend(&device.children);
    }
}

fn _json<T: DeserializeOwned>(
    command: &mut Command,
) -> Result<T, Error> {
    let program =
        command.get_program().to_string_lossy().into_owned();
    let output =
        command.output().context(SpawnSnafu { program: &program })?;
    ensure!(
        output.status.success(),
        FailedSnafu {
            program: &program,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    serde_json::from_slice(&output.stdout)
        .context(JsonSnafu { program })
}
