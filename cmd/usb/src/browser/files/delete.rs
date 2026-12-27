use super::{
    _entry, Control, Error, Fingerprint, Progress, entries,
    error::{
        DeleteCanceledSnafu, DeleteChangedSnafu, FlushDirectorySnafu,
        InspectEntrySnafu, LengthSnafu, NoNameSnafu, NoParentSnafu,
        NothingToDeleteSnafu, RemoveSnafu, ReviewChangedSnafu,
        ScanChangedSnafu, ScanEntryChangedSnafu,
    },
    usb_directory, writable,
};
use nix::unistd::{UnlinkatFlags, unlinkat};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

#[derive(Clone)]
pub struct DeletePlan {
    _roots: Vec<Selected>,
}

#[derive(Clone)]
pub struct Selected {
    pub name: OsString,
    pub directory: bool,
    identity: Fingerprint,
}

pub struct DeleteRequest {
    pub dir: File,
    pub plan: DeletePlan,
}

struct Node {
    path: PathBuf,
    identity: Fingerprint,
    directory: bool,
}

struct Opened<'a> {
    node: &'a Node,
    dir: File,
}

struct Scan<'a, 'b> {
    _root: &'a File,
    _nodes: Vec<Node>,
    _control: &'a Control<'b>,
}

struct Removal<'a, 'b> {
    nodes: &'a [Node],
    control: Control<'b>,
}

pub fn plan_delete(
    dir: &File,
    names: Vec<OsString>,
) -> Result<DeletePlan, Error> {
    writable(dir)?;
    ensure!(!names.is_empty(), NothingToDeleteSnafu);
    let roots = names
        .into_iter()
        .map(|name| {
            let meta = _metadata(dir, &name)?;
            Ok(Selected {
                directory: meta.is_dir(),
                identity: Fingerprint::_read(&meta),
                name,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok(DeletePlan { _roots: roots })
}

pub fn delete(
    requests: &[DeleteRequest],
    control: &mut Control<'_>,
) -> Result<usize, Error> {
    let groups = requests
        .iter()
        .map(|request| _scan(request, control))
        .collect::<Result<Vec<_>, Error>>()?;
    for (request, nodes) in requests.iter().zip(&groups) {
        for node in nodes {
            _cancel(control)?;
            _check(&request.dir, node)?;
        }
    }
    let mut count = 0_usize;
    for (request, nodes) in requests.iter().zip(&groups) {
        count = count.saturating_add(_remove(
            &request.dir,
            &mut Removal {
                nodes,
                control: Control {
                    cancel: control.cancel,
                    report: &mut *control.report,
                },
            },
        )?);
    }
    Ok(count)
}

impl DeletePlan {
    pub fn roots(&self) -> &[Selected] {
        &self._roots
    }
}

impl Scan<'_, '_> {
    fn _walk(&mut self, path: PathBuf) -> Result<(), Error> {
        _cancel(self._control)?;
        let parent = _parent(self._root, &path)?;
        let name = path
            .file_name()
            .context(NoNameSnafu { path: &path })?
            .to_os_string();
        let meta = _metadata(&parent, &name)?;
        let node = Node {
            path,
            identity: Fingerprint::_read(&meta),
            directory: meta.is_dir(),
        };
        if node.directory {
            self._descend(&Opened {
                node: &node,
                dir: usb_directory(&parent, Path::new(&name))?,
            })?;
        }
        self._nodes.push(node);
        Ok(())
    }

    // the directory must stay the same one on both sides of its listing
    fn _descend(&mut self, opened: &Opened<'_>) -> Result<(), Error> {
        _unchanged(opened)?;
        for entry in entries(&opened.dir)? {
            self._walk(opened.node.path.join(entry.name))?;
        }
        _unchanged(opened)
    }
}

fn _scan(
    request: &DeleteRequest,
    control: &Control<'_>,
) -> Result<Vec<Node>, Error> {
    writable(&request.dir)?;
    let mut scan = Scan {
        _root: &request.dir,
        _nodes: Vec::new(),
        _control: control,
    };
    for selected in request.plan.roots() {
        let meta = _metadata(&request.dir, &selected.name)?;
        ensure!(
            Fingerprint::_read(&meta) == selected.identity,
            ReviewChangedSnafu {
                path: &selected.name
            }
        );
        scan._walk(PathBuf::from(&selected.name))?;
    }
    for selected in request.plan.roots() {
        let meta = _metadata(&request.dir, &selected.name)?;
        ensure!(
            Fingerprint::_read(&meta) == selected.identity,
            ScanChangedSnafu
        );
    }
    Ok(scan._nodes)
}

fn _remove(
    root: &File,
    removal: &mut Removal<'_, '_>,
) -> Result<usize, Error> {
    let total =
        u64::try_from(removal.nodes.len()).context(LengthSnafu)?;
    for (index, node) in removal.nodes.iter().enumerate() {
        _cancel(&removal.control)?;
        let path = &node.path;
        let parent = _parent(root, path)?;
        let name = path.file_name().context(NoNameSnafu { path })?;
        let actual = Fingerprint::_read(&_metadata(&parent, name)?);
        let expected = node.identity;
        let same = if node.directory {
            actual.dev == expected.dev && actual.ino == expected.ino
        } else {
            actual == expected
        };
        ensure!(same, DeleteChangedSnafu { path });
        let flags = if node.directory {
            UnlinkatFlags::RemoveDir
        } else {
            UnlinkatFlags::NoRemoveDir
        };
        unlinkat(&parent, Path::new(name), flags)
            .context(RemoveSnafu { path })?;
        let done = u64::try_from(index).context(LengthSnafu)?;
        (removal.control.report)(Progress {
            name: path.display().to_string(),
            done: done.saturating_add(1),
            total,
        });
    }
    root.sync_all().context(FlushDirectorySnafu)?;
    Ok(removal.nodes.len())
}

fn _check(root: &File, node: &Node) -> Result<(), Error> {
    let path = &node.path;
    let parent = _parent(root, path)?;
    let name = path.file_name().context(NoNameSnafu { path })?;
    let actual = Fingerprint::_read(&_metadata(&parent, name)?);
    ensure!(actual == node.identity, ScanEntryChangedSnafu { path });
    Ok(())
}

fn _parent(root: &File, path: &Path) -> Result<File, Error> {
    usb_directory(
        root,
        path.parent().context(NoParentSnafu { path })?,
    )
}

fn _unchanged(opened: &Opened<'_>) -> Result<(), Error> {
    let path = &opened.node.path;
    let current =
        opened.dir.metadata().context(InspectEntrySnafu { path })?;
    ensure!(
        Fingerprint::_read(&current) == opened.node.identity,
        ScanEntryChangedSnafu { path }
    );
    Ok(())
}

fn _metadata(
    dir: &File,
    name: &OsStr,
) -> Result<std::fs::Metadata, Error> {
    _entry(dir, name)?
        .metadata()
        .context(InspectEntrySnafu { path: name })
}

fn _cancel(control: &Control<'_>) -> Result<(), Error> {
    ensure!(
        !control.cancel.load(Ordering::Relaxed),
        DeleteCanceledSnafu
    );
    Ok(())
}

#[cfg(test)]
#[path = "../../../tests/unit/browser/deletion.rs"]
mod tests;
