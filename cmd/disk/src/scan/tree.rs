use super::{Error, error::OrphanSnafu};
use snafu::OptionExt;
use std::{
    collections::HashSet,
    ffi::{OsStr, OsString},
    fs::Metadata,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

pub struct Record {
    pub name: OsString,
    pub parent: Option<usize>,
    pub directory: Option<usize>,
    pub metadata: Metadata,
    pub boundary: bool,
}

// a node keeps its own name only, full paths are rebuilt on demand so a
// scan of millions of entries stays small
pub struct Node {
    pub name: Box<OsStr>,
    pub directory: bool,
    pub symlink: bool,
    pub boundary: bool,
    pub allocated: u64,
    pub apparent: u64,
    pub files: u64,
    pub links: u64,
    _parent: Option<usize>,
    _children: Vec<usize>,
}

// base None walks up to the root, whose name is the whole scan path
#[derive(Clone, Copy)]
pub struct Span {
    pub index: usize,
    pub base: Option<usize>,
}

pub struct Tree {
    _nodes: Vec<Node>,
    _directories: Vec<Option<usize>>,
    _inodes: HashSet<Inode>,
    _revision: u64,
}

#[derive(Eq, Hash, PartialEq)]
struct Inode {
    _device: u64,
    _number: u64,
}

struct Sizes {
    _allocated: u64,
    _apparent: u64,
    _files: u64,
}

struct Slot {
    _directory: usize,
    _index: usize,
}

struct Credit {
    _index: usize,
    _sizes: Sizes,
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        let node = Node {
            name: root.into_os_string().into_boxed_os_str(),
            directory: true,
            symlink: false,
            boundary: false,
            allocated: 0,
            apparent: 0,
            files: 0,
            links: 0,
            _parent: None,
            _children: Vec::new(),
        };
        Self {
            _nodes: vec![node],
            _directories: Vec::new(),
            _inodes: HashSet::new(),
            _revision: 0,
        }
    }

    // the walk yields parents first, so a parent's directory id is
    // always registered before its children arrive
    pub fn insert(&mut self, record: Record) -> Result<usize, Error> {
        let sizes = self._measure(&record);
        let directory = record.directory;
        let index = self._attach(record)?;
        if let Some(directory) = directory {
            self._register(&Slot {
                _directory: directory,
                _index: index,
            });
        }
        self._account(&Credit {
            _index: index,
            _sizes: sizes,
        });
        self._revision = self._revision.wrapping_add(1);
        Ok(index)
    }

    pub fn node(&self, index: usize) -> Option<&Node> {
        self._nodes.get(index)
    }

    pub fn children(&self, index: usize) -> &[usize] {
        self._nodes
            .get(index)
            .map_or(&[], |node| node._children.as_slice())
    }

    pub fn parent(&self, index: usize) -> Option<usize> {
        self._nodes.get(index)?._parent
    }

    pub const fn count(&self) -> usize {
        self._nodes.len()
    }

    pub const fn revision(&self) -> u64 {
        self._revision
    }

    pub fn path(&self, index: usize) -> PathBuf {
        self.relative(&Span { index, base: None })
    }

    pub fn relative(&self, span: &Span) -> PathBuf {
        let Span { index, base } = *span;
        let mut names = Vec::new();
        let mut cursor = Some(index);
        while let Some(current) =
            cursor.filter(|current| Some(*current) != base)
            && let Some(node) = self._nodes.get(current)
        {
            names.push(&*node.name);
            cursor = node._parent;
        }
        names.iter().rev().map(Path::new).collect()
    }

    fn _measure(&mut self, record: &Record) -> Sizes {
        let Record {
            metadata, boundary, ..
        } = record;
        let boundary = *boundary;
        // a hard-linked file's blocks count once, on its first path
        let duplicate = metadata.is_file()
            && metadata.nlink() > 1
            && !self._inodes.insert(Inode {
                _device: metadata.dev(),
                _number: metadata.ino(),
            });
        let allocated = if duplicate || boundary {
            0
        } else {
            metadata.blocks().saturating_mul(512)
        };
        let apparent = if boundary || metadata.is_dir() {
            0
        } else {
            metadata.len()
        };
        Sizes {
            _allocated: allocated,
            _apparent: apparent,
            _files: u64::from(metadata.is_file() && !boundary),
        }
    }

    // the root's record arrives without a parent and lands on node 0
    fn _attach(&mut self, record: Record) -> Result<usize, Error> {
        let Record {
            name,
            parent,
            metadata,
            boundary,
            ..
        } = record;
        let Some(parent) = parent else {
            return Ok(0);
        };
        let orphan = || OrphanSnafu {
            name: name.to_string_lossy(),
        };
        let parent = self
            ._directories
            .get(parent)
            .copied()
            .flatten()
            .with_context(orphan)?;
        let index = self._nodes.len();
        self._nodes
            .get_mut(parent)
            .with_context(orphan)?
            ._children
            .push(index);
        self._nodes.push(Node {
            name: name.into_boxed_os_str(),
            directory: metadata.is_dir(),
            symlink: metadata.is_symlink(),
            boundary,
            allocated: 0,
            apparent: 0,
            files: 0,
            links: metadata.nlink(),
            _parent: Some(parent),
            _children: Vec::new(),
        });
        Ok(index)
    }

    fn _register(&mut self, slot: &Slot) {
        let Slot {
            _directory: directory,
            _index: index,
        } = *slot;
        if self._directories.len() <= directory {
            self._directories
                .resize(directory.saturating_add(1), None);
        }
        if let Some(entry) = self._directories.get_mut(directory) {
            *entry = Some(index);
        }
    }

    fn _account(&mut self, credit: &Credit) {
        let Credit {
            _index: index,
            _sizes: sizes,
        } = credit;
        let mut cursor = Some(*index);
        while let Some(node) =
            cursor.and_then(|current| self._nodes.get_mut(current))
        {
            node.allocated =
                node.allocated.saturating_add(sizes._allocated);
            node.apparent =
                node.apparent.saturating_add(sizes._apparent);
            node.files = node.files.saturating_add(sizes._files);
            cursor = node._parent;
        }
    }
}
