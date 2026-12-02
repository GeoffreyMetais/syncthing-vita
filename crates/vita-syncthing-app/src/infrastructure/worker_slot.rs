use std::io;
use std::sync::Mutex;
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

const WAIT_POLL: Duration = Duration::from_millis(20);

static CURRENT_WORKER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

pub fn spawn_after_previous<W, F>(
    name: &str,
    stack_size: usize,
    on_wait: W,
    body: F,
) -> io::Result<()>
where
    W: FnOnce() + Send + 'static,
    F: FnOnce() + Send + 'static,
{
    let mut slot = CURRENT_WORKER.lock().unwrap_or_else(|p| p.into_inner());
    let previous = slot.take();
    let handle = Builder::new()
        .name(name.to_owned())
        .stack_size(stack_size)
        .spawn(move || {
            if let Some(previous) = previous {
                if !previous.is_finished() {
                    on_wait();
                }
                let _ = previous.join();
            }
            body();
        })?;
    *slot = Some(handle);
    Ok(())
}

pub fn wait_for_worker(max_wait: Duration) -> bool {
    let mut slot = CURRENT_WORKER.lock().unwrap_or_else(|p| p.into_inner());
    let Some(handle) = slot.take() else {
        return true;
    };
    let deadline = Instant::now() + max_wait;
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            *slot = Some(handle);
            return false;
        }
        std::thread::sleep(WAIT_POLL);
    }
    let _ = handle.join();
    true
}
