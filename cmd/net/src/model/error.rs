use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("no wireless interface found"))]
    NoInterface,

    #[snafu(display("wireless interface {name:?} not found"))]
    UnknownInterface { name: String },

    #[snafu(display(
        "multiple wireless interfaces, select one with --device"
    ))]
    MultipleInterfaces,

    #[snafu(display(
        "{ssid:?} has multiple security types, select one with --security"
    ))]
    Ambiguous { ssid: String },

    #[snafu(display("saved network {ssid:?} not found"))]
    UnknownSaved { ssid: String },

    #[snafu(display(
        "SSID must contain 1 to 32 bytes, got {length}"
    ))]
    SsidLength { length: usize },

    #[snafu(display("SSID contains control characters"))]
    SsidControl,

    #[snafu(display("connect to a Wi-Fi network first"))]
    NotConnected,

    #[snafu(display("selected network is no longer connected"))]
    Disconnected,
}
