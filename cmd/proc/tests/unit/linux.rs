use super::{Monitor, parse::Clock};
use crate::Identity;
use std::{error::Error, fs, path::Path};
use tempfile::TempDir;

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

fn fixture() -> Outcome<TempDir> {
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("stat"),
        "cpu 100 0 0 100 0 0 0 0 4 0\n",
    )?;
    fs::write(
        dir.path().join("meminfo"),
        "MemTotal: 10000 kB\nMemAvailable: 6000 kB\n",
    )?;
    fs::write(dir.path().join("uptime"), "100.04 80.23\n")?;
    Ok(dir)
}

#[derive(Clone, Copy)]
struct Entry {
    pid: u32,
    start: u64,
    ticks: u64,
}

fn entry(root: &Path, entry: Entry) -> Outcome {
    let path = root.join(entry.pid.to_string());
    fs::create_dir_all(&path)?;
    let stat = format!(
        "{} (worker ) name) S 1 0 0 0 0 0 0 0 0 0 {} 0 0 0 20 0 3 0 {} 4096 2\n",
        entry.pid, entry.ticks, entry.start
    );
    fs::write(path.join("stat"), stat)?;
    fs::write(
        path.join("status"),
        "Uid: 1000 1000 1000 1000\nVmSwap: 12 kB\n",
    )?;
    fs::write(path.join("smaps_rollup"), "Pss: 24 kB\n")?;
    fs::write(
        path.join("io"),
        "read_bytes: 2000\nwrite_bytes: 4000\n",
    )?;
    Ok(())
}

#[test]
fn samples_capacity_instead_of_one_core_and_excludes_guest_time()
-> Outcome {
    let dir = fixture()?;
    entry(
        dir.path(),
        Entry {
            pid: 42,
            start: 50,
            ticks: 10,
        },
    )?;
    let mut monitor = Monitor::_at(dir.path().to_path_buf());
    let first = monitor.sample()?;
    assert_eq!(first.cpu, None);
    assert_eq!(
        first.processes.first().ok_or("missing worker")?.cpu,
        None
    );
    fs::write(
        dir.path().join("stat"),
        "cpu 140 0 0 155 5 0 0 0 44 0\n",
    )?;
    entry(
        dir.path(),
        Entry {
            pid: 42,
            start: 50,
            ticks: 30,
        },
    )?;
    let second = monitor.sample()?;
    assert_eq!(second.cpu, Some(4000));
    let worker = second.processes.first().ok_or("missing worker")?;
    assert_eq!(worker.cpu, Some(2000));
    assert_eq!(worker.name, "worker ) name");
    assert_eq!(worker.threads, 3);
    assert_eq!(worker.uid, Some(1000));
    assert_eq!(second.memory_total, 10_240_000);
    assert_eq!(second.memory_available, 6_144_000);
    assert_eq!(second.memory_used(), 4_096_000);
    Ok(())
}

#[test]
fn treats_reused_pids_as_new_processes() -> Outcome {
    let dir = fixture()?;
    entry(
        dir.path(),
        Entry {
            pid: 42,
            start: 50,
            ticks: 100,
        },
    )?;
    let mut monitor = Monitor::_at(dir.path().to_path_buf());
    let first = monitor.sample()?;
    let old = first.processes.first().ok_or("missing process")?.id;
    entry(
        dir.path(),
        Entry {
            pid: 42,
            start: 60,
            ticks: 200,
        },
    )?;
    fs::write(
        dir.path().join("stat"),
        "cpu 200 0 0 200 0 0 0 0 0 0\n",
    )?;
    let snapshot = monitor.sample()?;
    assert!(snapshot.find(old).is_none());
    assert_eq!(
        snapshot.processes.first().ok_or("missing new process")?.cpu,
        None
    );
    assert!(monitor.inspect(old).is_err());
    Ok(())
}

#[test]
fn does_not_invent_unavailable_counters_or_inspection_fields()
-> Outcome {
    let dir = fixture()?;
    entry(
        dir.path(),
        Entry {
            pid: 42,
            start: 50,
            ticks: 10,
        },
    )?;
    fs::remove_file(dir.path().join("42/io"))?;
    let mut monitor = Monitor::_at(dir.path().to_path_buf());
    let snapshot = monitor.sample()?;
    let id = snapshot.processes.first().ok_or("missing worker")?.id;
    let detail = monitor.inspect(id)?;
    assert_eq!(detail.read, None);
    assert_eq!(detail.read_rate, None);
    assert_eq!(detail.written, None);
    assert_eq!(detail.executable, None);
    assert_eq!(detail.pss, Some(24_576));
    assert_eq!(detail.swap, Some(12_288));
    assert_eq!(monitor.sample()?.cpu, None);
    Ok(())
}

#[test]
fn skips_disappearing_and_malformed_processes() -> Outcome {
    let dir = fixture()?;
    fs::create_dir(dir.path().join("43"))?;
    fs::create_dir(dir.path().join("44"))?;
    fs::write(dir.path().join("44/stat"), "invalid")?;
    entry(
        dir.path(),
        Entry {
            pid: 45,
            start: 50,
            ticks: 10,
        },
    )?;
    let snapshot = Monitor::_at(dir.path().to_path_buf()).sample()?;
    assert_eq!(snapshot.inaccessible, 2);
    assert_eq!(snapshot.processes.len(), 1);
    assert_eq!(
        snapshot.processes.first().ok_or("missing worker")?.id,
        Identity {
            pid: 45,
            start_ticks: 50
        }
    );
    Ok(())
}

#[test]
fn uses_kernel_page_size_and_ticks() -> Outcome {
    let dir = fixture()?;
    entry(
        dir.path(),
        Entry {
            pid: 42,
            start: 1234,
            ticks: 10,
        },
    )?;
    let stat = fs::read_to_string(dir.path().join("42/stat"))?;
    let process = super::parse::stat(
        &stat,
        &Clock {
            hz: 100,
            page_size: 8192,
            uptime: 100,
        },
    )?;
    assert_eq!(process.age, 88);
    assert_eq!(process.rss, Some(16384));
    Ok(())
}

#[test]
fn reports_global_sampling_failures_without_overwriting_previous_sample()
-> Outcome {
    let dir = fixture()?;
    let mut monitor = Monitor::_at(dir.path().to_path_buf());
    monitor.sample()?;
    fs::write(dir.path().join("meminfo"), "MemTotal: 10000 kB\n")?;
    assert!(monitor.sample().is_err());
    fs::write(
        dir.path().join("meminfo"),
        "MemTotal: 10000 kB\nMemAvailable: 6000 kB\n",
    )?;
    fs::write(
        dir.path().join("stat"),
        "cpu 130 0 0 170 0 0 0 0 0 0\n",
    )?;
    assert_eq!(monitor.sample()?.cpu, Some(3000));
    Ok(())
}

#[test]
fn distinguishes_idle_processes_from_small_and_full_core_usage()
-> Outcome {
    let dir = fixture()?;
    let mut worker = Entry {
        pid: 42,
        start: 50,
        ticks: 10,
    };
    entry(dir.path(), worker)?;
    let mut monitor = Monitor::_at(dir.path().to_path_buf());
    monitor.sample()?;

    // Over twelve logical CPUs, 1200 aggregate ticks represent one second.
    for (total_user, total_idle, ticks, expected) in [
        (109, 1291, 19, 75),
        (109, 2491, 19, 0),
        (209, 3591, 119, 833),
    ] {
        fs::write(
            dir.path().join("stat"),
            format!(
                "cpu {total_user} 0 0 {total_idle} 0 0 0 0 0 0\n"
            ),
        )?;
        worker.ticks = ticks;
        entry(dir.path(), worker)?;
        let sample = monitor.sample()?;
        assert_eq!(
            sample.processes.first().ok_or("missing worker")?.cpu,
            Some(expected)
        );
    }
    Ok(())
}
