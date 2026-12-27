use crate::model::{Known, Network, Security};
use error::{
    DimensionSnafu, EmptySnafu, EncodeSnafu, NoStateDirectorySnafu,
    UnshareableSnafu,
};
use qrcode::{QrCode, render::unicode::Dense1x2};
use snafu::{OptionExt, ResultExt, ensure};
use std::path::Path;
use zeroize::Zeroizing;

pub use error::Error;

mod error;
mod profile;

pub struct Code {
    pub name: String,
    pub image: Zeroizing<String>,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Copy)]
pub struct Wifi<'a> {
    pub name: &'a str,
    pub security: &'a Security,
    pub hidden: bool,
}

pub fn share(
    wifi: Wifi<'_>,
    directory: Option<&Path>,
) -> Result<Code, Error> {
    let password = if wifi.requires_passphrase()? {
        profile::password(
            wifi.name,
            directory.context(NoStateDirectorySnafu)?,
        )?
    } else {
        Zeroizing::new(String::new())
    };
    encode(wifi, &password)
}

pub fn encode(
    wifi: Wifi<'_>,
    passphrase: &str,
) -> Result<Code, Error> {
    let payload = _payload(wifi, passphrase);
    let code =
        QrCode::new(payload.as_bytes()).context(EncodeSnafu)?;
    let image = Zeroizing::new(
        code.render::<Dense1x2>()
            .module_dimensions(1, 1)
            .quiet_zone(true)
            .build(),
    );
    let widest = image
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or_default();
    let width = u16::try_from(widest).context(DimensionSnafu)?;
    let height = u16::try_from(image.lines().count())
        .context(DimensionSnafu)?;
    ensure!(width > 0 && height > 0, EmptySnafu);
    Ok(Code {
        name: wifi.name.to_owned(),
        image,
        width,
        height,
    })
}

impl<'a> Wifi<'a> {
    pub fn connected(
        network: &'a Network,
        profile: Option<&Known>,
    ) -> Self {
        Self {
            name: &network.name,
            security: &network.security,
            hidden: profile.is_some_and(|known| known.hidden),
        }
    }

    pub fn requires_passphrase(self) -> Result<bool, Error> {
        match self.security {
            Security::Open => Ok(false),
            Security::Psk => Ok(true),
            security => UnshareableSnafu {
                security: security.clone(),
            }
            .fail(),
        }
    }
}

impl<'a> From<&'a Known> for Wifi<'a> {
    fn from(known: &'a Known) -> Self {
        Self {
            name: &known.name,
            security: &known.security,
            hidden: known.hidden,
        }
    }
}

fn _payload(wifi: Wifi<'_>, passphrase: &str) -> Zeroizing<String> {
    let security = if *wifi.security == Security::Open {
        "nopass"
    } else {
        "WPA"
    };
    let mut payload = Zeroizing::new(format!("WIFI:T:{security};S:"));
    _escape(&mut payload, wifi.name);
    payload.push_str(";P:");
    _escape(&mut payload, passphrase);
    payload.push_str(if wifi.hidden {
        ";H:true;;"
    } else {
        ";H:false;;"
    });
    payload
}

fn _escape(output: &mut String, value: &str) {
    for ch in value.chars() {
        if "\\;,:\"".contains(ch) {
            output.push('\\');
        }
        output.push(ch);
    }
}

#[cfg(test)]
#[path = "../../tests/unit/qr.rs"]
mod tests;
