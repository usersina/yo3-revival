//! The launcher's database on a thread of its own: the window never waits for a disk write, and writes happen in the
//! order they were asked for (two quick banlist changes can't land the wrong way round).
use std::path::Path;
use std::sync::mpsc;
use crate::{LauncherDb, Settings};

type Job = Box<dyn FnOnce(&mut LauncherDb) + Send>;

/// A handle to the database thread. Cloning it is cheap; the thread ends when the last handle is dropped.
#[derive(Clone)]
pub struct Store { jobs: mpsc::Sender<Job> }

impl Store {
    /// Opens `launcher.db` under `root` and returns its settings as they are now.
    pub fn open(root: &Path) -> anyhow::Result<(Self, Settings)> {
        let mut db = LauncherDb::open(root)?;
        let settings = db.settings()?;
        let (jobs, queue) = mpsc::channel::<Job>();
        std::thread::Builder::new().name("launcher-db".into()).spawn(move || { for job in queue { job(&mut db) } })?;
        Ok((Self { jobs }, settings))
    }

    /// Runs `work` on the database thread, after every job asked for before it, without waiting for it (a write the
    /// window needn't hear back from: a notification kept or cleared).
    pub fn spawn(&self, work: impl FnOnce(&mut LauncherDb) -> anyhow::Result<()> + Send + 'static) {
        let _ = self.jobs.send(Box::new(move |db| { let _ = work(db); }));
    }

    /// Runs `work` on the database thread, after every job asked for before it.
    pub fn run<T: Send + 'static>(&self, work: impl FnOnce(&mut LauncherDb) -> anyhow::Result<T> + Send + 'static)
        -> impl Future<Output = anyhow::Result<T>> + Send + 'static {
        let (reply, answer) = tokio::sync::oneshot::channel();
        let sent = self.jobs.send(Box::new(move |db| { let _ = reply.send(work(db)); }));
        async move {
            sent.map_err(|_| anyhow::anyhow!("The launcher's database closed"))?;
            answer.await.map_err(|_| anyhow::anyhow!("The launcher's database stopped"))?
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scratch() -> std::path::PathBuf {
        let at = std::env::temp_dir().join(format!("yo3-store-{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&at).unwrap();
        at
    }

    #[tokio::test]
    async fn writes_run_off_the_caller_thread_in_order() {
        let root = scratch();
        let (store, settings) = Store::open(root.as_path()).unwrap();
        assert_eq!(settings.banlist, "");
        let caller = std::thread::current().id();
        let first = store.run(move |db| { assert_ne!(std::thread::current().id(), caller); db.save_banlist("4") });
        let second = store.run(|db| db.save_banlist("7"));
        assert_eq!(first.await.unwrap(), "4");
        assert_eq!(second.await.unwrap(), "7");
        assert_eq!(store.run(|db| db.settings()).await.unwrap().banlist, "7", "the later write wins");
    }

    #[tokio::test]
    async fn notifications_are_kept_newest_first_up_to_a_hundred_and_outlast_a_restart() {
        use crate::notifications::{Entry, KEEP};
        let root = scratch();
        let (store, _) = Store::open(root.as_path()).unwrap();
        let entry = |id: i64| Entry { id, summary: format!("Notice {id}"), details: (id % 2 == 0).then(|| "why".into()), good: id % 3 == 0, plain: false };
        for id in 1..=(KEEP as i64 + 5) { let e = entry(id); store.spawn(move |db| db.add_notification(&e)) }
        let kept = store.run(|db| db.notifications()).await.unwrap();
        assert_eq!((kept.len(), kept[0].id, kept[KEEP - 1].id), (KEEP, KEEP as i64 + 5, 6), "the newest hundred, newest first");
        assert_eq!(kept[1], entry(KEEP as i64 + 4), "as it was saved");
        store.spawn(|db| db.remove_notifications(&[105, 104]));
        store.run(|_| Ok(())).await.unwrap(); // a job asked for later runs after it
        drop(store);
        let (store, _) = Store::open(root.as_path()).unwrap();
        let kept = store.run(|db| db.notifications()).await.unwrap();
        assert_eq!((kept.len(), kept[0].id), (KEEP - 2, 103), "a restart keeps them, the removed ones gone");
        store.spawn(|db| db.clear_notifications());
        assert!(store.run(|db| db.notifications()).await.unwrap().is_empty(), "Clear all");
    }
}
