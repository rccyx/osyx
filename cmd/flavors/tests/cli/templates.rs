use crate::fixture::{
    Fixture, Outcome, btop, failure, flavor, script, success,
    warning, write,
};

#[test]
fn colors_fill_the_blanks() -> Outcome {
    let fixture = Fixture::new()?;
    write(
        &fixture.shipped().join("amber/desktop.toml"),
        "[btop]\ntext = \"#0a10ff\"\n",
    )?;
    btop(
        &fixture.shipped_template("btop"),
        "{{ flavor }} #{{ btop_text }} {{ btop_text_rgb }} \
         {{ btop_text_ansi }}\n",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.read(".config/btop/colors")?,
        "amber #0a10ff 10, 16, 255 10;16;255\n"
    );
    Ok(())
}

#[test]
fn missing_color_names_it_and_leaves_only_that_app() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    btop(&fixture.personal_template("btop"), "{{ btop_text }}")?;
    let mako = fixture.shipped_template("mako");
    write(&mako.join("colors"), "{{ mako_bg }}")?;
    write(
        &mako.join("template.toml"),
        "[files]\ncolors = \"~/.mako\"\n",
    )?;
    warning(fixture.flavors(&["switch", "amber"])?, "btop_text")?;
    assert!(!fixture.path().join(".config/btop/colors").exists());
    assert_eq!(fixture.read(".mako")?, "080b05");
    Ok(())
}

#[test]
fn backup_color_is_used_when_the_first_is_missing() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    btop(
        &fixture.personal_template("btop"),
        "{{ btop_text | default(mako_bg) }}",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read(".config/btop/colors")?, "080b05");
    Ok(())
}

#[test]
fn personal_template_replaces_ours() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    btop(&fixture.shipped_template("btop"), "ours")?;
    btop(&fixture.personal_template("btop"), "theirs")?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read(".config/btop/colors")?, "theirs");
    Ok(())
}

#[test]
fn personal_flavor_changes_one_color_and_keeps_the_rest() -> Outcome {
    let fixture = Fixture::new()?;
    write(
        &fixture.shipped().join("amber/desktop.toml"),
        "[btop]\ntext = \"111111\"\nborder = \"222222\"\n",
    )?;
    write(
        &fixture.personal().join("amber/desktop.toml"),
        "[btop]\ntext = \"333333\"\n",
    )?;
    btop(
        &fixture.shipped_template("btop"),
        "{{ btop_text }} {{ btop_border }}",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read(".config/btop/colors")?, "333333 222222");
    Ok(())
}

#[test]
fn personal_wallpaper_is_enough_to_change_ours() -> Outcome {
    let fixture = Fixture::new()?;
    let ours = fixture.shipped().join("amber");
    let mine = fixture.personal().join("amber/background.png");
    flavor(&ours)?;
    write(&ours.join("background.jpg"), "ours")?;
    write(&mine, "mine")?;
    btop(&fixture.shipped_template("btop"), "{{ wallpaper }}")?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.read(".config/btop/colors")?,
        mine.display().to_string()
    );
    Ok(())
}

#[test]
fn two_templates_for_one_file_stop_before_writing() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    btop(&fixture.shipped_template("btop"), "ours")?;
    btop(&fixture.personal_template("mine"), "theirs")?;
    failure(
        fixture.flavors(&["switch", "amber"])?,
        "the btop and mine templates both write .config/btop/colors",
    )?;
    assert!(!fixture.path().join(".config/btop/colors").exists());
    assert!(fixture.switches().is_empty());
    Ok(())
}

#[test]
fn dash_in_a_name_is_explained() -> Outcome {
    let fixture = Fixture::new()?;
    write(
        &fixture.shipped().join("amber/desktop.toml"),
        "[my-app]\ntext = \"111111\"\n",
    )?;
    warning(
        fixture.flavors(&["switch", "amber"])?,
        "my-app_text is skipped",
    )
}

#[test]
fn app_reloads_after_its_file_is_written() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    btop(&fixture.shipped_template("btop"), "{{ flavor }}")?;
    script(
        &fixture.shipped_template("btop/reload"),
        "cp \"$HOME/.config/btop/colors\" \"$HOME/seen\"",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read("seen")?, "amber");
    Ok(())
}

#[test]
fn text_around_the_blanks_stays_the_same() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    let text = "a = \"#[fg=#1] #{?x,#[bold],} %b <b> & 'q'\"\n\n";
    btop(&fixture.shipped_template("btop"), text)?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read(".config/btop/colors")?, text);
    Ok(())
}

#[test]
fn folder_goes_over_whole() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    let gtk = fixture.shipped_template("gtk");
    write(&gtk.join("icons/places/folder.svg"), "#{{ mako_bg }}")?;
    write(
        &gtk.join("template.toml"),
        "[files]\nicons = \"~/.icons/OSyx\"\n",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.read(".icons/OSyx/places/folder.svg")?,
        "#080b05"
    );
    Ok(())
}

#[test]
fn broken_template_leaves_the_others_alone() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    btop(&fixture.shipped_template("btop"), "{{ flavor }}")?;
    write(
        &fixture.personal_template("zellij/template.toml"),
        "[files]\ntheme = \".config/zellij/theme\"\n",
    )?;
    warning(
        fixture.flavors(&["switch", "amber"])?,
        "needs a path that starts with ~/",
    )?;
    assert_eq!(fixture.read(".config/btop/colors")?, "amber");
    Ok(())
}
