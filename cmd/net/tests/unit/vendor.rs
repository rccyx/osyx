use super::{_entries, Prefix, Registry, address, prefix, private};
use crate::{model::Maker, wireless::link::inventory::Error};
use std::{collections::HashMap, path::Path};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const CSV: &str = concat!(
    "Registry,Assignment,Organization Name,Organization Address\n",
    "MA-L,286FB9,\"Nokia Shanghai Bell Co., Ltd.\",\"No.388, CN\"\n",
    "MA-L,10E992,INGRAM MICRO SERVICES,100 CHEMIN FR\r\n",
    "MA-S,8C1F64AFA,\"DATA \"\"ELECTRONIC\"\" DEVICES\",US\n",
);
const TEXT: &str = concat!(
    "OUI/MA-L      Organization\r\n",
    "\r\n",
    "10-E9-92   (hex)\t\tINGRAM MICRO SERVICES\r\n",
    "10E992     (base 16)\t\tINGRAM MICRO SERVICES\r\n",
    "\t\t\t\t100 CHEMIN DE BAILLOT\r\n",
);
const NMAP: &str =
    "# comment\n000000 Xerox\n8C1F64AFA Data Devices\n";

fn _registry(text: &str) -> Result<Registry, Error> {
    let prefixes: HashMap<Prefix, String> =
        _entries(Path::new("list"), text)?
            .into_iter()
            .map(|entry| (entry.prefix, entry.name))
            .collect();
    Ok(Registry {
        _prefixes: prefixes,
    })
}

#[test]
fn ieee_csv_rows_keep_quoted_commas_and_quotes() -> Outcome {
    let registry = _registry(CSV)?;
    assert_eq!(
        registry.maker("28:6f:b9:00:00:01"),
        Maker::Named("Nokia Shanghai Bell Co., Ltd.".into())
    );
    assert_eq!(
        registry.maker("10:e9:92:aa:bb:cc"),
        Maker::Named("INGRAM MICRO SERVICES".into())
    );
    Ok(())
}

#[test]
fn the_longest_assigned_prefix_wins() -> Outcome {
    let registry = _registry(concat!(
        "Registry,Assignment,Organization Name,Organization Address\n",
        "MA-L,8C1F64,IEEE Registration Authority,US\n",
        "MA-S,8C1F64AFA,Small Block,US\n",
    ))?;
    assert_eq!(
        registry.maker("8c:1f:64:af:a1:23"),
        Maker::Named("Small Block".into())
    );
    assert_eq!(
        registry.maker("8c:1f:64:00:00:01"),
        Maker::Named("IEEE Registration Authority".into())
    );
    assert_eq!(registry.maker("00:11:22:33:44:55"), Maker::Unlisted);
    Ok(())
}

#[test]
fn ieee_text_reads_only_the_hex_lines() -> Outcome {
    let registry = _registry(TEXT)?;
    assert_eq!(
        registry.maker("10:e9:92:00:00:00"),
        Maker::Named("INGRAM MICRO SERVICES".into())
    );
    Ok(())
}

#[test]
fn nmap_prefixes_of_every_width_load() -> Outcome {
    let registry = _registry(NMAP)?;
    assert_eq!(
        registry.maker("00:00:00:12:34:56"),
        Maker::Named("Xerox".into())
    );
    assert_eq!(
        registry.maker("8c:1f:64:af:a0:00"),
        Maker::Named("Data Devices".into())
    );
    Ok(())
}

#[test]
fn a_row_in_no_known_format_names_its_line() {
    let broken =
        "Registry,Assignment,Name,Address\nMA-L,XYZ,Nobody,\n";
    assert!(matches!(
        _registry(broken),
        Err(Error::Entry { line: 2, .. })
    ));
}

#[test]
fn randomized_addresses_are_private() {
    assert!(private("da:a1:19:00:00:01"));
    assert!(private("02:00:00:00:00:00"));
    assert!(!private("28:6f:b9:00:00:01"));
    assert!(!private("not a mac"));
}

#[test]
fn addresses_and_prefixes_parse_strictly() {
    assert_eq!(address("00:00:00:00:01:ff"), Some(0x1ff));
    assert_eq!(address("00:00:00:00:01"), None);
    assert_eq!(address("00:00:00:00:01:zz"), None);
    assert_eq!(
        prefix("8C1F64AFA"),
        Some(Prefix {
            bits: 36,
            value: 0x0008_C1F6_4AFA
        })
    );
    assert_eq!(prefix("8C1F6"), None);
}
