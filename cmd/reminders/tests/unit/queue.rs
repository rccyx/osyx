use super::{
    Change, Delivery, Draft, Mutation, Queue, Receipt, Reminder,
};
use std::error::Error;

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn saves_recovers_retries_and_completes_across_reopens() -> Outcome {
    let dir = tempfile::tempdir()?;
    let id = Queue::_open(dir.path())?.add(&Draft {
        message: "check oven".to_owned(),
        due: 100,
    })?;

    let mut queue = Queue::_open(dir.path())?;
    assert!(queue.due(99)?.is_empty());
    let due = queue.due(150)?;
    assert_eq!(first(&due)?.id, id);
    queue.record_delivery(Receipt {
        batch: &due,
        outcome: Delivery::Retry(180),
    })?;
    drop(queue);

    let mut queue = Queue::_open(dir.path())?;
    assert!(queue.due(179)?.is_empty());
    let due = queue.due(180)?;
    queue.record_delivery(Receipt {
        batch: &due,
        outcome: Delivery::Sent(180),
    })?;
    drop(queue);

    let queue = Queue::_open(dir.path())?;
    assert!(queue.due(500)?.is_empty());
    let active = queue.list(false)?;
    assert_eq!(first(&active)?.sent, Some(180));
    queue.change(Mutation {
        reminder: first(&active)?,
        change: Change::Done(500),
    })?;
    assert!(queue.list(false)?.is_empty());
    assert_eq!(first(&queue.list(true)?)?.done, Some(500));
    Ok(())
}

#[test]
fn stale_delivery_cannot_consume_a_snoozed_reminder() -> Outcome {
    let dir = tempfile::tempdir()?;
    let mut service = Queue::_open(dir.path())?;
    let cli = Queue::_open(dir.path())?;
    cli.add(&Draft {
        message: "call the garage".to_owned(),
        due: 10,
    })?;
    let due = service.due(10)?;
    cli.change(Mutation {
        reminder: first(&due)?,
        change: Change::Snooze(50),
    })?;
    service.record_delivery(Receipt {
        batch: &due,
        outcome: Delivery::Sent(11),
    })?;
    assert!(service.due(49)?.is_empty());
    assert_eq!(first(&service.due(50)?)?.sent, None);
    assert!(
        cli.change(Mutation {
            reminder: first(&due)?,
            change: Change::Done(50)
        })
        .is_err()
    );
    Ok(())
}

fn first(reminders: &[Reminder]) -> Outcome<&Reminder> {
    Ok(reminders.first().ok_or("expected a reminder")?)
}

#[test]
fn editing_text_preserves_delivery_and_rescheduling_reopens_it()
-> Outcome {
    let dir = tempfile::tempdir()?;
    let mut queue = Queue::_open(dir.path())?;
    queue.add(&Draft {
        message: "original".to_owned(),
        due: 10,
    })?;
    let due = queue.due(10)?;
    queue.record_delivery(Receipt {
        batch: &due,
        outcome: Delivery::Sent(10),
    })?;

    for (message, due, sent) in
        [("edited", 10, Some(10)), ("rescheduled", 20, None)]
    {
        let active = queue.list(false)?;
        queue.change(Mutation {
            reminder: first(&active)?,
            change: Change::Edit(Draft {
                message: message.to_owned(),
                due,
            }),
        })?;
        let updated = queue.list(false)?;
        assert_eq!(first(&updated)?.message, message);
        assert_eq!(first(&updated)?.sent, sent);
    }
    assert!(queue.due(19)?.is_empty());
    assert_eq!(first(&queue.due(20)?)?.message, "rescheduled");
    Ok(())
}
