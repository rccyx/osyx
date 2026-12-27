use super::*;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn parses_combined_region_audio() -> Outcome {
    let args = Args::try_parse_from([
        "record",
        "region",
        "--mic",
        "--desktop",
        "--res=720",
    ])?;
    assert!(matches!(args.target, Some(Target::Region)));
    assert!(args.mic && args.desktop);
    assert_eq!(args.res.map(Resolution::height), Some(720));
    Ok(())
}

#[test]
fn rejects_unrequested_commands_and_options() {
    for argument in
        ["stop", "status", "--fps=60", "--output=DP-1", "--res=900"]
    {
        assert!(
            Args::try_parse_from(["record", argument]).is_err(),
            "{argument}"
        );
    }
}
