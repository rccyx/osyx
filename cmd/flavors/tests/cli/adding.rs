use crate::fixture::{
    COLORS, Fixture, Outcome, Repo, failure, flavor, names, success,
    write,
};
use std::{fs, os::unix::fs::symlink};

#[test]
fn added_flavor_becomes_the_active_one() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.publish(&Repo {
        name: "Egypt",
        files: &[("desktop.toml", COLORS)],
    })?;
    success(&fixture.flavors(&["add", "someone/Egypt"])?)?;
    assert_eq!(names(&fixture.personal())?, ["egypt"]);
    assert_eq!(fixture.switches(), ["egypt"]);
    Ok(())
}

#[test]
fn only_flavor_files_are_kept() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.publish(&Repo {
        name: "egypt",
        files: &[
            ("desktop.toml", COLORS),
            ("texture.glsl", "vec3 surface(vec2 p) {}"),
            ("login.conf", "[General]\n"),
            ("background.png", "image"),
            ("background.mp4", "video"),
            ("install.sh", "rm -rf ~"),
            ("README.md", "# egypt"),
        ],
    })?;
    success(&fixture.flavors(&["add", "someone/egypt"])?)?;
    assert_eq!(
        names(&fixture.personal().join("egypt"))?,
        [
            "background.mp4",
            "background.png",
            "desktop.toml",
            "login.conf",
            "texture.glsl",
        ]
    );
    Ok(())
}

#[test]
fn links_to_files_outside_the_repo_are_left_out() -> Outcome {
    let fixture = Fixture::new()?;
    let repo = fixture.publish(&Repo {
        name: "egypt",
        files: &[("desktop.toml", COLORS)],
    })?;
    symlink("/etc/passwd", repo.join("login.conf"))?;
    fixture.commit(&repo)?;
    success(&fixture.flavors(&["add", "someone/egypt"])?)?;
    assert_eq!(
        names(&fixture.personal().join("egypt"))?,
        ["desktop.toml"]
    );
    Ok(())
}

#[test]
fn shipped_name_is_refused() -> Outcome {
    let fixture = Fixture::new()?;
    flavor(&fixture.shipped().join("amber"))?;
    fixture.publish(&Repo {
        name: "amber",
        files: &[("desktop.toml", COLORS)],
    })?;
    failure(
        fixture.flavors(&["add", "someone/amber"])?,
        "amber is already here",
    )?;
    assert!(names(&fixture.personal())?.is_empty());
    Ok(())
}

#[test]
fn personal_flavor_is_never_overwritten() -> Outcome {
    let fixture = Fixture::new()?;
    let mine = fixture.personal().join("egypt");
    flavor(&mine)?;
    fs::write(mine.join("texture.glsl"), "mine")?;
    fixture.publish(&Repo {
        name: "egypt",
        files: &[
            ("desktop.toml", COLORS),
            ("texture.glsl", "theirs"),
        ],
    })?;
    failure(
        fixture.flavors(&["add", "someone/egypt"])?,
        "egypt is already here",
    )?;
    assert_eq!(
        fs::read_to_string(mine.join("texture.glsl"))?,
        "mine"
    );
    Ok(())
}

#[test]
fn command_hidden_in_a_color_is_refused() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.publish(&Repo {
        name: "egypt",
        files: &[(
            "desktop.toml",
            "[tmux]\nhost_bg = \"#(rm -rf ~)\"\n",
        )],
    })?;
    failure(
        fixture.flavors(&["add", "someone/egypt"])?,
        "tmux.host_bg in desktop.toml isn't a color",
    )?;
    assert!(names(&fixture.personal())?.is_empty());
    assert!(fixture.switches().is_empty());
    Ok(())
}

#[test]
fn broken_colors_file_is_refused() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.publish(&Repo {
        name: "egypt",
        files: &[("desktop.toml", "[mako\n")],
    })?;
    failure(
        fixture.flavors(&["add", "someone/egypt"])?,
        "can't parse desktop.toml",
    )?;
    assert!(names(&fixture.personal())?.is_empty());
    Ok(())
}

#[test]
fn repo_that_is_not_a_flavor_is_refused() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.publish(&Repo {
        name: "dotfiles",
        files: &[("README.md", "# dotfiles")],
    })?;
    failure(
        fixture.flavors(&["add", "someone/dotfiles"])?,
        "no desktop.toml",
    )?;
    assert!(names(&fixture.personal())?.is_empty());
    Ok(())
}

#[test]
fn missing_repo_leaves_nothing_behind() -> Outcome {
    let fixture = Fixture::new()?;
    failure(
        fixture.flavors(&["add", "someone/deleted"])?,
        "can't download https://github.com/someone/deleted",
    )?;
    assert!(names(&fixture.personal())?.is_empty());
    Ok(())
}

#[test]
fn flavor_that_cannot_be_applied_is_taken_out_again() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.publish(&Repo {
        name: "egypt",
        files: &[("desktop.toml", COLORS)],
    })?;
    for name in ["first", "second"] {
        write(
            &fixture.shipped_template(name).join("home/.colors"),
            "same file",
        )?;
    }
    failure(
        fixture.flavors(&["add", "someone/egypt"])?,
        "the first and second templates both write .colors",
    )?;
    assert!(names(&fixture.personal())?.is_empty());
    Ok(())
}
