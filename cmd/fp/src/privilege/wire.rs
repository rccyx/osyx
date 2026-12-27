use crate::{
    finger::Finger,
    reader::{Activity, Outcome, Progress, Prompt, Scan},
};

pub(super) enum Line {
    Progress(Progress),
    Outcome(Outcome),
}

const NONE: &str = "-";

pub(super) fn progress(progress: &Progress) -> String {
    let finger = progress
        .finger
        .map_or_else(|| NONE.into(), Finger::bus_name);
    let stages = progress
        .stages
        .map_or_else(|| NONE.into(), |stages| stages.to_string());
    let activity = match progress.activity {
        Activity::Enrolling => "enrolling",
        Activity::Verifying => "verifying",
    };
    format!(
        "progress {activity} {finger} {} {stages} {}",
        progress.accepted,
        progress.prompt.token()
    )
}

pub(super) fn outcome(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Enrolled(count) => format!("enrolled {count}"),
        Outcome::Verified(true) => "verified match".into(),
        Outcome::Verified(false) => "verified no-match".into(),
        Outcome::Removed(finger) => {
            format!("removed {}", finger.bus_name())
        }
        Outcome::Cancelled => "cancelled".into(),
    }
}

pub(super) fn decode(line: &str) -> Option<Line> {
    let mut words = line.split_whitespace();
    let line = match words.next()? {
        "progress" => Line::Progress(_progress(&mut words)?),
        "enrolled" => Line::Outcome(Outcome::Enrolled(
            words.next()?.parse().ok()?,
        )),
        "verified" => {
            Line::Outcome(Outcome::Verified(match words.next()? {
                "match" => true,
                "no-match" => false,
                _ => return None,
            }))
        }
        "removed" => Line::Outcome(Outcome::Removed(
            Finger::from_bus(words.next()?)?,
        )),
        "cancelled" => Line::Outcome(Outcome::Cancelled),
        _ => return None,
    };
    words.next().is_none().then_some(line)
}

pub(super) const fn scan(scan: Scan) -> &'static str {
    match scan {
        Scan::Press => "press",
        Scan::Swipe => "swipe",
        Scan::Unknown => "unknown",
    }
}

pub(super) fn parse_scan(token: &str) -> Option<Scan> {
    match token {
        "press" => Some(Scan::Press),
        "swipe" => Some(Scan::Swipe),
        "unknown" => Some(Scan::Unknown),
        _ => None,
    }
}

fn _progress<'a>(
    words: &mut impl Iterator<Item = &'a str>,
) -> Option<Progress> {
    let activity = match words.next()? {
        "enrolling" => Activity::Enrolling,
        "verifying" => Activity::Verifying,
        _ => return None,
    };
    let finger = match words.next()? {
        NONE => None,
        name => Some(Finger::from_bus(name)?),
    };
    let accepted = words.next()?.parse().ok()?;
    let stages = match words.next()? {
        NONE => None,
        count => Some(count.parse().ok()?),
    };
    let prompt = Prompt::from_token(words.next()?)?;
    Some(Progress {
        activity,
        finger,
        accepted,
        stages,
        prompt,
    })
}
