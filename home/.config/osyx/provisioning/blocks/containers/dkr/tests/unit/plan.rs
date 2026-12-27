use super::*;

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn inventory(rows: Vec<Resource>) -> Inventory {
    Inventory {
        resources: rows
            .into_iter()
            .map(|row| (row.key(), row))
            .collect(),
        ..Inventory::default()
    }
}

fn row(kind: Kind, id: &str) -> Resource {
    Resource {
        kind,
        id: id.into(),
        ..Resource::default()
    }
}

#[test]
fn clean_reviews_only_old_stopped_or_unused_resources() {
    let cutoff = cutoff();
    let old = Some(cutoff.saturating_sub(60));
    let inventory = inventory(vec![
        Resource {
            state: State::Stopped,
            created: old,
            ..row(Kind::Container, "stopped")
        },
        Resource {
            state: State::Running,
            created: old,
            ..row(Kind::Container, "running")
        },
        Resource {
            used_by: vec!["stopped".into()],
            created: old,
            ..row(Kind::Image, "referenced")
        },
        Resource {
            created: Some(cutoff.saturating_add(60)),
            ..row(Kind::Volume, "recent")
        },
        row(Kind::Volume, "unknown"),
        Resource {
            created: old,
            ..row(Kind::Volume, "unused")
        },
    ]);
    let plan = Plan::from_inventory(&inventory, Scope::Clean);
    let ids: Vec<_> =
        plan.targets.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["stopped", "unused"]);
    assert_eq!(plan.unknown_age, 1);
}

#[test]
fn selected_plan_rejects_running_container() {
    let running = Resource {
        state: State::Running,
        ..row(Kind::Container, "running")
    };
    assert!(Plan::selected(vec![running]).is_err());
    assert!(Plan::selected(Vec::new()).is_err());
}

#[test]
fn selected_plan_accepts_stopped_container() -> Outcome {
    let stopped = Resource {
        state: State::Stopped,
        ..row(Kind::Container, "stopped")
    };
    let plan = Plan::selected(vec![stopped])?;
    assert_eq!(plan.targets.len(), 1);
    Ok(())
}

#[test]
fn wipe_plan_never_includes_networks() {
    let inventory = inventory(vec![
        row(Kind::Container, "box"),
        row(Kind::Image, "base"),
        row(Kind::Volume, "data"),
        row(Kind::Network, "bridge"),
    ]);
    let plan = Plan::from_inventory(&inventory, Scope::Wipe(None));
    assert_eq!(plan.targets.len(), 3);
    assert!(plan.targets.iter().all(|row| row.kind != Kind::Network));
}
