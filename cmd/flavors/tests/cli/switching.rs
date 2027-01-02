use crate::fixture::{
    Fixture, Outcome, failure, flavor, script, success, warning,
    write,
};
use std::fs;

#[test]
fn switching_remembers_the_flavor() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("malachite"))?;
    success(&fixture.flavors(&["switch", "malachite"])?)?;
    assert_eq!(
        fixture.read(".local/state/osyx/theming/active")?,
        "malachite\n"
    );
    assert_eq!(fixture.switches(), ["malachite"]);
    Ok(())
}

#[test]
fn unknown_flavor_changes_nothing() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    failure(
        fixture.flavors(&["switch", "../amber"])?,
        "no flavor called",
    )?;
    assert!(fixture.switches().is_empty());
    Ok(())
}

#[test]
fn switching_without_a_name_applies_the_same_one_again() -> Outcome {
    let fixture = Fixture::new()?;
    for name in ["amber", "cinnabar"] {
        flavor(&fixture.shipped().join(name))?;
    }
    success(&fixture.flavors(&["switch"])?)?;
    fixture.activate("amber")?;
    success(&fixture.flavors(&["switch"])?)?;
    assert_eq!(fixture.switches(), ["cinnabar", "amber"]);
    Ok(())
}

#[test]
fn rotating_goes_through_all_of_them_and_starts_over() -> Outcome {
    let fixture = Fixture::new()?;
    for name in ["amber", "sable"] {
        flavor(&fixture.shipped().join(name))?;
    }
    flavor(&fixture.personal().join("lava"))?;
    for _ in 0..4 {
        success(&fixture.flavors(&["rotate"])?)?;
    }
    assert_eq!(
        fixture.switches(),
        ["amber", "lava", "sable", "amber"]
    );
    Ok(())
}

#[test]
fn broken_flavor_is_skipped_with_a_warning() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    write(
        &fixture.personal().join("lava/desktop.toml"),
        "[notifications\n",
    )?;
    warning(fixture.flavors(&["rotate"])?, "lava is skipped")?;
    assert_eq!(fixture.switches(), ["amber"]);
    Ok(())
}

#[test]
fn wallpaper_and_login_follow_the_flavor() -> Outcome {
    let fixture = Fixture::new()?;
    let amber = fixture.shipped().join("amber");
    flavor(&amber)?;
    write(&amber.join("background.jpg"), "image")?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.calls(),
        [
            format!(
                "wallpaper set {}",
                amber.join("background.jpg").display()
            ),
            "thyx pick amber".to_owned(),
        ]
    );
    Ok(())
}

#[test]
fn flavor_without_a_login_design_gets_cinder() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    script(
        &fixture.program("thyx"),
        "echo \"$2\" >> \"$HOME/calls\"\n[ \"$2\" = cinder ]",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.calls(), ["amber", "cinder"]);
    Ok(())
}

#[test]
fn failing_hook_does_not_stop_the_next_one() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    script(&fixture.hook("broken"), "exit 3")?;
    warning(fixture.flavors(&["switch", "amber"])?, "broken")?;
    assert_eq!(fixture.switches(), ["amber"]);
    Ok(())
}

#[test]
fn hook_that_is_not_executable_is_ignored() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    let notes =
        fixture.path().join(".config/osyx/theming/hooks/notes");
    fs::write(notes, "#!/bin/sh\ntouch \"$HOME/ran\"\n")?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert!(!fixture.path().join("ran").exists());
    Ok(())
}
