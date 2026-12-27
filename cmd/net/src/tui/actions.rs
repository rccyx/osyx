use super::{
    Error,
    error::{
        AlreadyConnectedSnafu, InterfaceGoneSnafu, NoInterfaceSnafu,
        NoNetworkSnafu, NoProfileSnafu, NoSavedSnafu,
        NotConnectedSnafu, ProfileDisconnectedSnafu,
        SelectedDisconnectedSnafu, StaleConfirmSnafu, StaleSnafu,
    },
    popup::Popup,
    state::{State, Tab},
};
use crate::model::{
    Autoconnect, ConnectedShare, Device, DeviceAction, Known,
    Network, ProfileAction, Request, validate_ssid,
};
use snafu::{OptionExt, ensure};

pub(super) fn device(
    state: &State,
    action: DeviceAction,
) -> Result<Request, Error> {
    _fresh(state)?;
    let device = state.device().context(NoInterfaceSnafu)?.clone();
    Ok(Request::Device {
        device: Box::new(device),
        action,
    })
}

pub(super) fn profile(
    state: &State,
    action: ProfileAction,
) -> Result<Request, Error> {
    _fresh(state)?;
    Ok(Request::Profile(action))
}

pub(super) fn enter(state: &State) -> Result<Option<Request>, Error> {
    match state.tab {
        Tab::Networks => _connect(state).map(Some),
        Tab::Saved => {
            let known = state.known().context(NoSavedSnafu)?.clone();
            device(state, DeviceAction::ConnectSaved(known)).map(Some)
        }
        Tab::Devices => Ok(None),
    }
}

pub(super) fn forget(state: &mut State) -> Result<(), Error> {
    let known = _known(state)?.clone();
    let title = format!(
        concat!(
            "Forget saved network {} ({})?\n",
            "Removes its Wi-Fi profile and credentials. ",
            "It may disconnect an active connection.",
        ),
        tui::escape_control(&known.name),
        tui::escape_control(known.security.as_str()),
    );
    let request = profile(state, ProfileAction::Forget(known))?;
    state.popup = Some(Popup::Confirm { title, request });
    Ok(())
}

pub(super) fn autoconnect(state: &State) -> Result<Request, Error> {
    let known = _known(state)?.clone();
    let enabled = !known.autoconnect;
    let change = Autoconnect { known, enabled };
    profile(state, ProfileAction::Autoconnect(change))
}

pub(super) fn share(state: &State) -> Result<Request, Error> {
    if state.tab == Tab::Saved {
        let known = _known(state)?.clone();
        return profile(state, ProfileAction::Share(known));
    }
    let network = _selected_network(state)?;
    ensure!(network.connected, NotConnectedSnafu);
    let share = ConnectedShare {
        selected: Some(network.clone()),
        directory: None,
    };
    device(state, DeviceAction::Share(share))
}

pub(super) fn disconnect(state: &State) -> Result<Request, Error> {
    let network = if state.tab == Tab::Saved {
        let known = _known(state)?;
        state
            .device()
            .and_then(|device| state.snapshot.connected(device))
            .filter(|network| network.matches_profile(known))
            .context(ProfileDisconnectedSnafu)?
    } else {
        let network = _selected_network(state)?;
        ensure!(network.connected, SelectedDisconnectedSnafu);
        network
    };
    device(state, DeviceAction::Disconnect(Some(network.clone())))
}

// a failed check leaves the popup open so the person can fix the input
pub(super) fn submit(
    state: &mut State,
) -> Result<Option<Request>, Error> {
    let Some(popup) = state.popup.take() else {
        return Ok(None);
    };
    if let Err(error) = _validate(&popup) {
        state.popup = Some(popup);
        return Err(error);
    }
    match popup {
        Popup::Auth { prompt, fields } => {
            prompt.answer(fields)?;
            Ok(None)
        }
        Popup::Hidden { fields, device } => {
            _review_device(state, &device)?;
            let action = DeviceAction::Hidden(fields.name);
            Ok(Some(Request::Device {
                device: Box::new(device),
                action,
            }))
        }
        Popup::Confirm { request, .. } => {
            ensure!(state.stale.is_none(), StaleConfirmSnafu);
            Ok(Some(request))
        }
        Popup::Qr(_) => Ok(None),
    }
}

fn _validate(popup: &Popup) -> Result<(), Error> {
    match popup {
        Popup::Auth { fields, .. } => fields.validate()?,
        Popup::Hidden { fields, .. } => validate_ssid(&fields.name)?,
        Popup::Confirm { .. } | Popup::Qr(_) => (),
    }
    Ok(())
}

fn _fresh(state: &State) -> Result<(), Error> {
    ensure!(
        state.stale.is_none() && state.observed.is_some(),
        StaleSnafu
    );
    Ok(())
}

fn _review_device(
    state: &State,
    device: &Device,
) -> Result<(), Error> {
    ensure!(state.stale.is_none(), StaleSnafu);
    let present = state.snapshot.devices.iter().any(|current| {
        current.path == device.path
            && current.address == device.address
    });
    ensure!(present, InterfaceGoneSnafu);
    Ok(())
}

fn _connect(state: &State) -> Result<Request, Error> {
    let network = state.network().context(NoNetworkSnafu)?;
    ensure!(
        !network.connected || network.known.is_none(),
        AlreadyConnectedSnafu
    );
    device(state, DeviceAction::Connect(network.clone()))
}

fn _selected_network(state: &State) -> Result<&Network, Error> {
    state.network().context(NoNetworkSnafu)
}

fn _known(state: &State) -> Result<&Known, Error> {
    if state.tab == Tab::Saved {
        return state.known().context(NoSavedSnafu);
    }
    let network = _selected_network(state)?;
    state.snapshot.profile(network).context(NoProfileSnafu)
}
