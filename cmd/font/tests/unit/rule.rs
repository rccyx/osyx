use super::{FontRule, edit};
use crate::settings::Target;
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;

const RULE: &str = "<!-- cmd font monospace -->\n  \
    <match target=\"pattern\">\n    \
    <test name=\"family\" qual=\"any\"><string>monospace</string></test>\n    \
    <edit name=\"family\" mode=\"prepend_first\" binding=\"strong\">\
    <string>Iosevka &amp; Co</string></edit>\n  \
    </match>\n  \
    <!-- /cmd font monospace -->";

fn _mono(text: &str) -> FontRule<'_> {
    FontRule {
        text,
        target: Target::Mono,
        family: "Iosevka & Co",
    }
}

#[test]
fn rule_is_added_before_the_root_closes() -> Outcome {
    let text = "<fontconfig>\n  <dir>~/fonts</dir>\n</fontconfig>\n";
    let expected = format!(
        "<fontconfig>\n  <dir>~/fonts</dir>\n  {RULE}\n</fontconfig>\n"
    );
    assert_eq!(edit(_mono(text))?, expected);
    Ok(())
}

#[test]
fn empty_root_is_opened_to_hold_the_rule() -> Outcome {
    let expected = format!("<fontconfig>\n  {RULE}\n</fontconfig>\n");
    assert_eq!(edit(_mono("<fontconfig/>\n"))?, expected);
    Ok(())
}

#[test]
fn existing_rule_is_replaced_in_place() -> Outcome {
    let once = edit(_mono("<fontconfig>\n</fontconfig>\n"))?;
    let twice = edit(_mono(&once))?;
    assert_eq!(twice, once);
    Ok(())
}

#[test]
fn second_root_is_rejected() {
    let text = "<fontconfig></fontconfig><fontconfig></fontconfig>";
    assert!(edit(_mono(text)).is_err());
}

#[test]
fn unclosed_marker_is_rejected() {
    let text = "<fontconfig><!-- cmd font monospace --></fontconfig>";
    assert!(edit(_mono(text)).is_err());
}
