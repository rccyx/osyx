use crate::fixture::{
    Fixture, Outcome, failure, flavor, script, success, warning,
    write,
};

#[test]
fn colors_fill_the_blanks() -> Outcome {
    let fixture = Fixture::new()?;
    write(
        &fixture.shipped().join("amber/desktop.toml"),
        "[btop]\ntext = \"#0a10ff\"\n",
    )?;
    fixture.templates(
        "{# write ~/.config/btop/colors #}\n\
         {{ flavor }} #{{ btop_text }} {{ btop_text_rgb }} \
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
fn every_section_goes_to_its_own_file() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.templates(
        "{# all my apps #}\n\n\
         {# write ~/.config/btop/colors #}\nfirst\n\nsecond\n\n\
         {# write ~/.notifications #}\n{{ notifications_bg }}\n",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.read(".config/btop/colors")?,
        "first\n\nsecond\n"
    );
    assert_eq!(fixture.read(".notifications")?, "080b05\n");
    Ok(())
}

#[test]
fn missing_color_names_it_and_leaves_only_that_app() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.templates(
        "{# write ~/.config/btop/colors #}\n{{ btop_text }}\n\
         {# write ~/.notifications #}\n{{ notifications_bg }}\n",
    )?;
    write(&fixture.path().join(".config/btop/colors"), "before")?;
    warning(fixture.flavors(&["switch", "amber"])?, "btop_text")?;
    assert_eq!(fixture.read(".config/btop/colors")?, "before");
    assert_eq!(fixture.read(".notifications")?, "080b05\n");
    Ok(())
}

#[test]
fn backup_color_is_used_when_the_first_is_missing() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.templates(
        "{# write ~/.config/btop/colors #}\n\
         {{ btop_text | default(notifications_bg) }}\n",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read(".config/btop/colors")?, "080b05\n");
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
    fixture.templates(
        "{# write ~/.config/btop/colors #}\n\
         {{ btop_text }} {{ btop_border }}\n",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.read(".config/btop/colors")?,
        "333333 222222\n"
    );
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
    fixture.templates(
        "{# write ~/.config/btop/colors #}\n{{ wallpaper }}\n",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(
        fixture.read(".config/btop/colors")?,
        format!("{}\n", mine.display())
    );
    Ok(())
}

#[test]
fn two_sections_for_one_file_stop_before_writing() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.templates(
        "{# write ~/.config/btop/colors #}\nfirst\n\
         {# write ~/.config/btop/colors #}\nsecond\n",
    )?;
    failure(
        fixture.flavors(&["switch", "amber"])?,
        "templates.j2 writes ~/.config/btop/colors twice",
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
fn hooks_run_after_every_file_is_written() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.templates(
        "{# write ~/.config/btop/colors #}\n{{ flavor }}\n\
         {# write ~/.zsh-colors #}\n{{ notifications_bg }}\n",
    )?;
    script(
        &fixture.hook("btop"),
        "cat \"$HOME/.config/btop/colors\" \"$HOME/.zsh-colors\" \
         > \"$HOME/seen\"",
    )?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read("seen")?, "amber\n080b05\n");
    Ok(())
}

#[test]
fn text_around_the_blanks_stays_the_same() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    let text = "a = \"#[fg=#1] #{?x,#[bold],} %b <b> & 'q'\"\n";
    fixture.templates(&format!(
        "{{# write ~/.config/btop/colors #}}\n{text}"
    ))?;
    success(&fixture.flavors(&["switch", "amber"])?)?;
    assert_eq!(fixture.read(".config/btop/colors")?, text);
    Ok(())
}

#[test]
fn section_outside_home_leaves_the_others_alone() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.templates(
        "{# write .config/zellij/theme #}\ntheme\n\
         {# write ~/.config/btop/colors #}\n{{ flavor }}\n",
    )?;
    warning(
        fixture.flavors(&["switch", "amber"])?,
        ".config/zellij/theme needs to start with ~/",
    )?;
    assert_eq!(fixture.read(".config/btop/colors")?, "amber\n");
    Ok(())
}
