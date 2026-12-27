use super::{Engine, Error, Inventory};
use bollard::{errors::Error as DockerError, models::EventMessage};
use futures_util::StreamExt;
use std::{sync::Arc, time::Duration};
use tokio::{
    sync::{Notify, watch},
    task::JoinHandle,
    time::{Instant, MissedTickBehavior, interval, sleep},
};

pub struct Watch {
    pub updates: watch::Receiver<Option<Update>>,
    _refresh: Arc<Notify>,
    _task: JoinHandle<()>,
}

#[derive(Clone)]
pub struct Update {
    pub inventory: Option<Arc<Inventory>>,
    pub health: Health,
}

#[derive(Clone, Default)]
pub enum Health {
    #[default]
    Fresh,
    Refresh(Arc<Error>),
    Events(Arc<DockerError>),
    Disconnected,
    Stopped,
}

struct Watcher {
    engine: Engine,
    sender: watch::Sender<Option<Update>>,
    refresh: Arc<Notify>,
}

enum Wake {
    Changed,
    Failed(DockerError),
    Closed,
    Refresh,
    Tick,
}

const TICK: Duration = Duration::from_millis(250);

const STALE: Duration = Duration::from_secs(10);

const RECONNECT: Duration = Duration::from_secs(1);

impl Watch {
    pub fn start(engine: Engine) -> Self {
        let (sender, updates) = watch::channel(None);
        let refresh = Arc::new(Notify::new());
        let watcher = Watcher {
            engine,
            sender,
            refresh: Arc::clone(&refresh),
        };
        Self {
            updates,
            _refresh: refresh,
            _task: tokio::spawn(watcher.run()),
        }
    }

    pub fn refresh(&self) {
        self._refresh.notify_one();
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self._task.abort();
    }
}

impl Watcher {
    async fn run(self) {
        let mut inventory = None;
        loop {
            let health = _follow(&self, &mut inventory).await;
            self.sender.send_replace(Some(Update {
                inventory: inventory.clone(),
                health,
            }));
            sleep(RECONNECT).await;
        }
    }

    async fn _fetch(&self, inventory: &mut Option<Arc<Inventory>>) {
        // a failed refresh keeps the last good listing on screen
        let health = match self.engine.inventory().await {
            Ok(snapshot) => {
                *inventory = Some(Arc::new(snapshot));
                Health::Fresh
            }
            Err(error) => Health::Refresh(Arc::new(error)),
        };
        self.sender.send_replace(Some(Update {
            inventory: inventory.clone(),
            health,
        }));
    }
}

async fn _follow(
    watcher: &Watcher,
    inventory: &mut Option<Arc<Inventory>>,
) -> Health {
    let mut events = watcher.engine._docker.events(None);
    let mut tick = interval(TICK);
    tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut dirty = true;
    let mut fetched = Instant::now();
    loop {
        let wake = tokio::select! {
            event = events.next() => _wake(event),
            () = watcher.refresh.notified() => Wake::Refresh,
            _ = tick.tick() => Wake::Tick,
        };
        match wake {
            Wake::Changed | Wake::Refresh => dirty = true,
            Wake::Failed(error) => {
                return Health::Events(Arc::new(error));
            }
            Wake::Closed => return Health::Disconnected,
            Wake::Tick if dirty || fetched.elapsed() >= STALE => {
                watcher._fetch(inventory).await;
                fetched = Instant::now();
                dirty = false;
            }
            Wake::Tick => (),
        }
    }
}

fn _wake(event: Option<Result<EventMessage, DockerError>>) -> Wake {
    match event {
        Some(Ok(_)) => Wake::Changed,
        Some(Err(error)) => Wake::Failed(error),
        None => Wake::Closed,
    }
}
