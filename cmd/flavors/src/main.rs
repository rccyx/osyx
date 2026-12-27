mod cli;
mod error;
mod gallery;
mod library;
mod notice;
mod palette;
mod places;
mod switch;

use clap::Parser;
use cli::{Action, Args};
use error::{Error, HomeSnafu, PrintSnafu};
use library::Library;
use palette::Catalog;
use places::Places;
use snafu::{OptionExt, ResultExt};
use std::{
    env,
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

fn main() -> ExitCode {
    match _run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            notice::warn(&tui::error_chain(&error));
            ExitCode::FAILURE
        }
    }
}

fn _run() -> Result<(), Error> {
    let args = Args::parse();
    let home =
        env::var_os("HOME").map(PathBuf::from).context(HomeSnafu)?;
    let places = Places::new(home);
    let library = Library::new(&places);
    let action = match args.action {
        Some(action) => action,
        None => match _pick(&library)? {
            Some(name) => Action::Switch { name: Some(name) },
            None => return Ok(()),
        },
    };

    // two quick rotates wait for each other instead of landing on the same one
    let _lock = switch::lock(&places)?;
    match action {
        Action::Switch { name: Some(name) } => {
            switch::apply(&places, &library.find(&name)?)?;
        }
        Action::Switch { name: None } => {
            switch::apply(&places, &library.current()?)?;
        }
        Action::Rotate => {
            switch::apply(&places, &library.next()?)?;
        }
        Action::Add { source } => _add(&places, &source)?,
        Action::Remove { name } => {
            if let Some(next) = library.remove(&name)? {
                switch::apply(&places, &next)?;
            }
            _print(&format!("{name} removed"))?;
        }
    }
    Ok(())
}

fn _pick(library: &Library) -> Result<Option<String>, Error> {
    let active = library.active()?;
    let catalog =
        Catalog::new(&library.flavors()?, active.as_deref());
    Ok(gallery::pick(&catalog)?.map(str::to_owned))
}

fn _add(places: &Places, source: &str) -> Result<(), Error> {
    let library = Library::new(places);
    let flavor = library.add(source)?;
    if let Err(error) = switch::apply(places, &flavor) {
        library.remove(&flavor.name)?;
        return Err(error.into());
    }
    _print(&format!("{} added", flavor.name))
}

fn _print(text: &str) -> Result<(), Error> {
    writeln!(io::stdout().lock(), "{text}").context(PrintSnafu)
}
