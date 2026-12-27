use super::{Error, Properties, integer, optional, required};
use zbus::{OwnedVariant, Variant};

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn _properties(
    name: &str,
    value: Variant<'_>,
) -> Result<Properties, zbus::Error> {
    Ok(Properties::from([(
        name.to_owned(),
        OwnedVariant::try_from(value)?,
    )]))
}

#[test]
fn absent_optional_is_none_and_absent_required_is_missing() -> Outcome
{
    let empty = Properties::new();
    assert_eq!(optional::<String>(&empty, "Name")?, None);
    assert!(matches!(
        required::<String>(&empty, "Name"),
        Err(Error::Missing { .. })
    ));
    Ok(())
}

#[test]
fn wrong_typed_property_is_invalid_not_absent() -> Outcome {
    let properties = _properties("Name", Variant::U32(7))?;
    assert!(matches!(
        optional::<String>(&properties, "Name"),
        Err(Error::Invalid { .. })
    ));
    Ok(())
}

#[test]
fn integers_decode_from_any_width() -> Outcome {
    for value in [
        Variant::U8(42),
        Variant::I16(42),
        Variant::U16(42),
        Variant::I32(42),
        Variant::U32(42),
        Variant::I64(42),
        Variant::U64(42),
    ] {
        let properties = _properties("Frequency", value)?;
        assert_eq!(
            integer::<u32>(&properties, "Frequency")?,
            Some(42)
        );
    }
    Ok(())
}

#[test]
fn integer_out_of_range_or_not_numeric_is_an_error() -> Outcome {
    let negative = _properties("RSSI", Variant::I32(-70_000))?;
    assert!(matches!(
        integer::<i16>(&negative, "RSSI"),
        Err(Error::Range { value: -70_000, .. })
    ));
    let text = _properties("RSSI", Variant::from("loud"))?;
    assert!(matches!(
        integer::<i16>(&text, "RSSI"),
        Err(Error::NotInteger { .. })
    ));
    Ok(())
}
