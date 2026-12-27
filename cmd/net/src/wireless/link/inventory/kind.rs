use crate::model::Kind;

struct Rule {
    kind: Kind,
    words: &'static [&'static str],
}

// the order settles hints that point two ways, a printer that also runs
// a web server is still a printer
const RULES: [Rule; 7] = [
    Rule {
        kind: Kind::Printer,
        words: &[
            "_ipp.",
            "_ipps.",
            "_printer.",
            "_pdl-datastream.",
            "printer",
        ],
    },
    Rule {
        kind: Kind::Router,
        words: &["internetgatewaydevice", "wanconnection", "router"],
    },
    Rule {
        kind: Kind::Tv,
        words: &[
            "_googlecast.",
            "_androidtvremote",
            "appletv",
            "bravia",
            "roku",
            "firetv",
            "webos",
            "tizen",
            "-tv",
            "tv-",
            "television",
        ],
    },
    Rule {
        kind: Kind::Speaker,
        words: &[
            "_raop.",
            "_spotify-connect.",
            "sonos",
            "homepod",
            "speaker",
        ],
    },
    Rule {
        kind: Kind::Tablet,
        words: &["ipad", "tablet"],
    },
    Rule {
        kind: Kind::Phone,
        words: &["iphone", "android", "pixel", "galaxy", "phone"],
    },
    Rule {
        kind: Kind::Computer,
        words: &[
            "_workstation.",
            "_ssh.",
            "_sftp-ssh.",
            "_smb.",
            "_rdp.",
            "macbook",
            "imac",
            "macmini",
            "thinkpad",
            "laptop",
            "desktop",
        ],
    },
];

pub(super) fn guess<'a, I>(hints: I) -> Kind
where
    I: IntoIterator<Item = &'a str>,
{
    let hints: Vec<String> =
        hints.into_iter().map(str::to_ascii_lowercase).collect();
    RULES
        .iter()
        .find(|rule| {
            hints.iter().any(|hint| {
                rule.words.iter().any(|word| hint.contains(word))
            })
        })
        .map_or(Kind::Unknown, |rule| rule.kind)
}
