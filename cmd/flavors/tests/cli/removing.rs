use crate::fixture::{
    Fixture, Outcome, failure, flavor, names, success,
};

#[test]
fn removing_the_active_flavor_moves_to_the_next_one() -> Outcome {
    let fixture = Fixture::new()?;
    for name in ["amber", "sable"] {
        flavor(&fixture.shipped().join(name))?;
    }
    flavor(&fixture.personal().join("lava"))?;
    fixture.activate("lava")?;
    success(&fixture.flavors(&["remove", "lava"])?)?;
    assert!(names(&fixture.personal())?.is_empty());
    assert_eq!(fixture.switches(), ["sable"]);
    Ok(())
}

#[test]
fn removing_the_last_one_alphabetically_starts_over() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    flavor(&fixture.personal().join("water"))?;
    fixture.activate("water")?;
    success(&fixture.flavors(&["remove", "water"])?)?;
    assert_eq!(fixture.switches(), ["amber"]);
    Ok(())
}

#[test]
fn removing_another_flavor_keeps_the_desktop() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    flavor(&fixture.personal().join("lava"))?;
    fixture.activate("amber")?;
    success(&fixture.flavors(&["remove", "lava"])?)?;
    assert!(names(&fixture.personal())?.is_empty());
    assert!(fixture.switches().is_empty());
    Ok(())
}

#[test]
fn removing_a_personal_copy_brings_back_the_shipped_one() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    flavor(&fixture.personal().join("amber"))?;
    fixture.activate("amber")?;
    success(&fixture.flavors(&["remove", "amber"])?)?;
    assert_eq!(names(&fixture.shipped())?, ["amber"]);
    assert_eq!(fixture.switches(), ["amber"]);
    Ok(())
}

#[test]
fn shipped_flavors_stay() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("cinnabar"))?;
    failure(
        fixture.flavors(&["remove", "cinnabar"])?,
        "cinnabar isn't in ~/.config/osyx",
    )?;
    assert_eq!(names(&fixture.shipped())?, ["cinnabar"]);
    Ok(())
}

#[test]
fn path_instead_of_a_name_deletes_nothing() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.personal().join("lava"))?;
    for path in ["../flavors/lava", ".", "", "lava/"] {
        failure(
            fixture.flavors(&["remove", path])?,
            "isn't in ~/.config/osyx",
        )?;
    }
    assert_eq!(names(&fixture.personal())?, ["lava"]);
    Ok(())
}
