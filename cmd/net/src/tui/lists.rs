use super::state::{Observed, State};
use crate::{
    model::{Advertisement, Peer, Security, Signal, signal_bars},
    readout,
};
use ratatui::{
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem},
};
use tui::{Highlight, Panel, Theme, escape_control};

pub(super) fn networks(state: &State, theme: Theme) -> List<'static> {
    let items = state
        .visible()
        .map(|network| {
            let active = network.connected && state.stale.is_none();
            let color = if active {
                theme.success
            } else {
                theme.foreground
            };
            let signal_color = match network.signal.map(Signal::level)
            {
                Some(3 | 4) => theme.success,
                Some(2) => theme.warning,
                Some(_) => theme.error,
                None => theme.muted,
            };
            ListItem::new(Line::from(vec![
                Span::styled(
                    if active {
                        "● "
                    } else if network.known.is_some() {
                        "◇ "
                    } else {
                        "  "
                    },
                    Style::new().fg(color),
                ),
                Span::styled(
                    signal_bars(network.signal),
                    Style::new().fg(signal_color),
                ),
                Span::styled(
                    format!(
                        " {:>4} ",
                        readout::signal_short(network.signal)
                    ),
                    theme.muted_style(),
                ),
                Span::raw(if network.security == Security::Open {
                    "○ "
                } else {
                    "🔒 "
                }),
                Span::styled(
                    escape_control(&network.name),
                    Style::new().fg(color),
                ),
            ]))
        })
        .collect::<Vec<_>>();
    _list(
        items,
        ListView {
            title: " Available networks ",
            theme,
            empty: "No networks · r scan",
            summary: None,
        },
    )
}

pub(super) fn saved(state: &State, theme: Theme) -> List<'static> {
    let items = state
        .snapshot
        .known
        .iter()
        .map(|known| {
            let active =
                state.snapshot.networks.iter().any(|network| {
                    network.connected
                        && network.matches_profile(known)
                });
            ListItem::new(Line::from(vec![
                Span::styled(
                    if active && state.stale.is_none() {
                        "● "
                    } else {
                        "  "
                    },
                    Style::new().fg(theme.success),
                ),
                Span::styled(
                    if known.autoconnect { "↻ " } else { "  " },
                    theme.muted_style(),
                ),
                Span::raw(escape_control(&known.name)),
                Span::styled(
                    format!(
                        "  {}",
                        escape_control(known.security.as_str())
                    ),
                    theme.muted_style(),
                ),
            ]))
        })
        .collect::<Vec<_>>();
    _list(
        items,
        ListView {
            title: " Saved networks ",
            theme,
            empty: "No saved networks",
            summary: None,
        },
    )
}

pub(super) fn devices(state: &State, theme: Theme) -> List<'static> {
    let items = state
        .discovered()
        .map(|entry| match entry {
            Observed::Peer(peer) => _peer_row(peer, theme),
            Observed::Advertised(device) => {
                _advertised_row(device, theme)
            }
        })
        .collect();
    let empty = if state.discovery_ready() {
        "No other devices observed"
    } else if state
        .device()
        .and_then(|device| state.snapshot.connected(device))
        .is_some()
    {
        "Waiting for device observations"
    } else {
        "Connect to Wi-Fi first"
    };
    _list(
        items,
        ListView {
            title: " Observed on Wi-Fi ",
            theme,
            empty,
            summary: state
                .connected_link()
                .and_then(readout::headcount),
        },
    )
}

struct ListView {
    title: &'static str,
    empty: &'static str,
    theme: Theme,
    summary: Option<String>,
}

fn _list(
    mut items: Vec<ListItem<'static>>,
    view: ListView,
) -> List<'static> {
    let ListView {
        title,
        empty,
        theme,
        summary,
    } = view;
    if items.is_empty() {
        items.push(ListItem::new(empty).style(theme.muted_style()));
    }
    let mut block = theme.panel(Panel {
        title,
        focused: true,
    });
    if let Some(summary) = summary {
        block = block.title_bottom(format!(" {summary} "));
    }
    theme.select(Highlight {
        list: List::new(items).block(block),
        focused: true,
    })
}

// a new device gets a red dot so it stands out from the baseline
fn _peer_row(peer: &Peer, theme: Theme) -> ListItem<'static> {
    let marker = if peer.new {
        Span::styled("● ", Style::new().fg(theme.error))
    } else {
        Span::raw("  ")
    };
    let address =
        peer.ipv4().map(|ip| ip.to_string()).unwrap_or_default();
    ListItem::new(Line::from(vec![
        marker,
        Span::styled(format!("{address:<15} "), theme.muted_style()),
        Span::raw(readout::label(peer)),
        Span::styled(
            format!("  {}", readout::tags(peer)),
            theme.muted_style(),
        ),
    ]))
}

fn _advertised_row(
    device: &Advertisement,
    theme: Theme,
) -> ListItem<'static> {
    let kind = readout::kind(device.identity.kind);
    ListItem::new(Line::from(vec![
        Span::raw("  "),
        Span::styled(
            format!("{:<15} ", "mDNS only"),
            theme.muted_style(),
        ),
        Span::raw(escape_control(&device.hostname)),
        Span::styled(format!("  {kind}"), theme.muted_style()),
    ]))
}
