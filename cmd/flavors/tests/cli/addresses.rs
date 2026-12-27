use crate::fixture::{
    COLORS, Fixture, Outcome, Repo, failure, names, success,
};

#[test]
fn two_words_mean_github() -> Outcome {
    let fixture = Fixture::new()?;
    failure(
        fixture.flavors(&["add", "rccyx/egypt"])?,
        "can't download https://github.com/rccyx/egypt",
    )
}

#[test]
fn host_in_front_replaces_github() -> Outcome {
    let fixture = Fixture::new()?;
    failure(
        fixture.flavors(&["add", "gitlab.com/group/team/egypt"])?,
        "can't download https://gitlab.com/group/team/egypt",
    )
}

#[test]
fn full_addresses_reach_git_unchanged() -> Outcome {
    let fixture = Fixture::new()?;
    for address in [
        "https://codeberg.org/rccyx/egypt.git",
        "ssh://git@git.example.com:2222/rccyx/egypt",
        "git@github.com:rccyx/egypt.git",
        "git@box:egypt",
        "../missing/egypt",
        "/missing/egypt.git",
    ] {
        failure(
            fixture.flavors(&["add", address])?,
            &format!("can't download {address}\n"),
        )?;
    }
    Ok(())
}

#[test]
fn repo_name_becomes_the_flavor_name() -> Outcome {
    let fixture = Fixture::new()?;
    let repo = fixture.publish(&Repo {
        name: "Night_Owl-2.git",
        files: &[("desktop.toml", COLORS)],
    })?;
    let address = format!("{}/", repo.display());
    success(&fixture.flavors(&["add", &address])?)?;
    assert_eq!(names(&fixture.personal())?, ["night_owl-2"]);
    Ok(())
}

#[test]
fn text_that_names_no_repo_is_refused() -> Outcome {
    let fixture = Fixture::new()?;
    for text in ["", "/", "egypt", "rccyx/", "a/b/c"] {
        failure(
            fixture.flavors(&["add", text])?,
            "isn't a git repo",
        )?;
    }
    Ok(())
}

#[test]
fn names_that_break_out_or_hide_are_refused() -> Outcome {
    let fixture = Fixture::new()?;
    for text in [
        "rccyx/..",
        "rccyx/.hidden",
        "rccyx/two words",
        "rccyx/-rf",
        "rccyx/egypt\n",
    ] {
        failure(
            fixture.flavors(&["add", text])?,
            "a flavor can't be called",
        )?;
    }
    Ok(())
}
