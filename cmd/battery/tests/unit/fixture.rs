use std::{fs, io, path::Path};
use tempfile::TempDir;

pub struct Fixture {
    _root: TempDir,
}

#[derive(Clone, Copy)]
pub struct Supply<'a> {
    pub id: &'a str,
    pub fields: &'a [(&'a str, &'a str)],
}

impl Fixture {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            _root: tempfile::tempdir()?,
        })
    }

    pub fn supply(&self, supply: Supply<'_>) -> io::Result<()> {
        let path = self.root().join(supply.id);
        fs::create_dir_all(&path)?;
        for (field, value) in supply.fields {
            fs::write(path.join(field), value)?;
        }
        Ok(())
    }

    pub fn root(&self) -> &Path {
        self._root.path()
    }
}
