pub use gpg_store::{InvalidName, Name};
pub use input::{Error as InputError, Source};
pub use store::{Error as StoreError, Store};
pub use validate::Error as ValidationError;

pub mod input;
mod store;
pub mod validate;

#[derive(Clone, Copy)]
pub struct Plaintext<'a> {
    pub name: &'a Name,
    pub config: &'a [u8],
}

#[derive(Clone, Debug)]
pub struct Rename {
    pub from: Name,
    pub to: Name,
}
