use super::{
    Error,
    error::{JsonSnafu, OpenSnafu, UsageSnafu},
};
use serde_json::Value;
use snafu::{ResultExt, ensure};

#[cfg(test)]
#[path = "../../tests/unit/health.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Passed,
    Failed,
    Unknown,
}

pub struct Reading {
    pub label: &'static str,
    pub value: String,
}

pub struct Report {
    pub status: Status,
    pub readings: Vec<Reading>,
    pub note: Option<String>,
}

struct Field {
    _label: &'static str,
    _pointer: &'static str,
    _suffix: &'static str,
}

struct Source {
    _base: &'static str,
    _fields: &'static [Field],
}

struct Attribute {
    _id: u64,
    _label: &'static str,
}

// smartctl's exit status is a bit mask, see smartctl(8) RETURN VALUES
const USAGE: i32 = 1;
const OPEN: i32 = 1 << 1;
const COMMANDS: i32 = 1 << 2;
const FAILING: i32 = 1 << 3;

const GENERAL: [Field; 3] = [
    Field {
        _label: "Temperature",
        _pointer: "/temperature/current",
        _suffix: " °C",
    },
    Field {
        _label: "Power-on",
        _pointer: "/power_on_time/hours",
        _suffix: " h",
    },
    Field {
        _label: "Power cycles",
        _pointer: "/power_cycle_count",
        _suffix: "",
    },
];

const NVME: [Field; 6] = [
    Field {
        _label: "Endurance used",
        _pointer: "/percentage_used",
        _suffix: "%",
    },
    Field {
        _label: "Spare available",
        _pointer: "/available_spare",
        _suffix: "%",
    },
    Field {
        _label: "Critical warnings",
        _pointer: "/critical_warning",
        _suffix: "",
    },
    Field {
        _label: "Media errors",
        _pointer: "/media_errors",
        _suffix: "",
    },
    Field {
        _label: "Error log entries",
        _pointer: "/num_err_log_entries",
        _suffix: "",
    },
    Field {
        _label: "Unsafe shutdowns",
        _pointer: "/unsafe_shutdowns",
        _suffix: "",
    },
];

const SOURCES: [Source; 2] = [
    Source {
        _base: "",
        _fields: &GENERAL,
    },
    Source {
        _base: "/nvme_smart_health_information_log",
        _fields: &NVME,
    },
];

const ATTRIBUTES: [Attribute; 3] = [
    Attribute {
        _id: 5,
        _label: "Reallocated sectors",
    },
    Attribute {
        _id: 197,
        _label: "Pending sectors",
    },
    Attribute {
        _id: 198,
        _label: "Uncorrectable sectors",
    },
];

pub(super) fn parse(
    bytes: &[u8],
    code: i32,
) -> Result<Report, Error> {
    let data: Value =
        serde_json::from_slice(bytes).context(JsonSnafu)?;
    let messages = _messages(&data);
    let reason =
        || messages.clone().unwrap_or_else(|| "no reason".into());
    ensure!(code & USAGE == 0, UsageSnafu { reason: reason() });
    ensure!(code & OPEN == 0, OpenSnafu { reason: reason() });
    let status = match data
        .pointer("/smart_status/passed")
        .and_then(Value::as_bool)
    {
        Some(false) => Status::Failed,
        Some(true) => Status::Passed,
        None if code & FAILING != 0 => Status::Failed,
        None => Status::Unknown,
    };
    let mut readings = _fields(&data);
    readings.extend(_attributes(&data));
    let note = if code & COMMANDS == 0 {
        messages
    } else {
        let detail = messages.unwrap_or_default();
        Some(format!("Some SMART commands failed. {detail}"))
    };
    Ok(Report {
        status,
        readings,
        note,
    })
}

fn _messages(data: &Value) -> Option<String> {
    let joined = data
        .pointer("/smartctl/messages")?
        .as_array()?
        .iter()
        .filter_map(|message| message.get("string")?.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    (!joined.is_empty()).then_some(joined)
}

fn _fields(data: &Value) -> Vec<Reading> {
    SOURCES
        .iter()
        .flat_map(|source| {
            source._fields.iter().filter_map(|field| {
                let pointer =
                    format!("{}{}", source._base, field._pointer);
                let value = data
                    .pointer(&pointer)
                    .filter(|value| value.is_number())?;
                Some(Reading {
                    label: field._label,
                    value: format!("{value}{}", field._suffix),
                })
            })
        })
        .collect()
}

fn _attributes(data: &Value) -> Vec<Reading> {
    let Some(table) = data
        .pointer("/ata_smart_attributes/table")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    ATTRIBUTES
        .iter()
        .filter_map(|attribute| {
            let value = table
                .iter()
                .find(|row| {
                    row.get("id").and_then(Value::as_u64)
                        == Some(attribute._id)
                })?
                .pointer("/raw/value")?;
            Some(Reading {
                label: attribute._label,
                value: value.to_string(),
            })
        })
        .collect()
}
