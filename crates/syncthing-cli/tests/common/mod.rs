#![allow(dead_code)]

pub mod servers;

use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use syncthing_core::DeviceIdentity;

const POLL: Duration = Duration::from_millis(100);

pub fn temp_home(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before 1970")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "syncthing-cli-test-{name}-{}-{nanos}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp home");
    dir
}

pub fn valid_device_id(seed: u8) -> String {
    DeviceIdentity::from_seed(&[seed; 32])
        .expect("valid seed")
        .device_id
        .to_syncthing_string()
}

pub fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("bind a free port")
        .port()
}

#[derive(Debug, Clone)]
pub struct Cli {
    pub home: PathBuf,
}

impl Cli {
    pub fn new(home: &Path) -> Self {
        Self {
            home: home.to_path_buf(),
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_syncthing-cli"));
        command.arg("--home").arg(&self.home);
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command()
            .args(args)
            .output()
            .expect("run syncthing-cli")
    }

    pub fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "`syncthing-cli {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    pub fn id(&self) -> String {
        self.ok(&["id"]).trim().to_owned()
    }

    pub fn spawn_daemon(&self, args: &[&str]) -> Daemon {
        let mut command = self.command();
        command
            .arg("run")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("spawn syncthing-cli run");
        let stdout = Arc::new(Mutex::new(Vec::new()));
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let readers = vec![
            collect_lines(
                child.stdout.take().expect("piped stdout"),
                Arc::clone(&stdout),
            ),
            collect_lines(
                child.stderr.take().expect("piped stderr"),
                Arc::clone(&stderr),
            ),
        ];
        Daemon {
            child,
            stdout,
            stderr,
            readers,
            exit: None,
        }
    }
}

fn collect_lines<R: Read + Send + 'static>(
    reader: R,
    sink: Arc<Mutex<Vec<String>>>,
) -> JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(reader).lines().map_while(Result::ok) {
            sink.lock().unwrap_or_else(|p| p.into_inner()).push(line);
        }
    })
}

pub struct Daemon {
    child: Child,
    stdout: Arc<Mutex<Vec<String>>>,
    stderr: Arc<Mutex<Vec<String>>>,
    readers: Vec<JoinHandle<()>>,
    exit: Option<ExitStatus>,
}

impl Daemon {
    pub fn stdout_lines(&self) -> Vec<String> {
        self.stdout
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    pub fn stdout(&self) -> String {
        self.stdout_lines().join("\n")
    }

    pub fn stderr(&self) -> String {
        self.stderr
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .join("\n")
    }

    pub fn wait_for_log_line(&self, needle: &str, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        loop {
            if self.stdout_lines().iter().any(|l| l.contains(needle)) {
                return;
            }
            if Instant::now() >= deadline {
                panic!(
                    "no log line containing {needle:?} within {timeout:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
                    self.stdout(),
                    self.stderr()
                );
            }
            thread::sleep(POLL);
        }
    }

    pub fn wait_for_exit(&mut self, timeout: Duration) -> ExitStatus {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.exit {
                return status;
            }
            match self.child.try_wait().expect("poll daemon") {
                Some(status) => {
                    self.exit = Some(status);
                    for reader in self.readers.drain(..) {
                        let _ = reader.join();
                    }
                    return status;
                }
                None if Instant::now() >= deadline => {
                    let _ = self.child.kill();
                    panic!(
                        "daemon still running after {timeout:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
                        self.stdout(),
                        self.stderr()
                    );
                }
                None => thread::sleep(POLL),
            }
        }
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        if self.exit.is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

pub struct Node {
    pub root: PathBuf,
    pub cli: Cli,
    pub id: String,
    pub port: u16,
}

impl Node {
    pub fn new(name: &str) -> Self {
        let root = temp_home(name);
        let cli = Cli::new(&root.join("home"));
        std::fs::create_dir_all(&cli.home).expect("create home");
        let id = cli.id();
        Self {
            root,
            cli,
            id,
            port: free_port(),
        }
    }

    pub fn dir(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub fn listen_addr(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    pub fn set_rescan_interval(&self, secs: u64) {
        self.cli
            .ok(&["config", "set", "rescan-interval", &secs.to_string()]);
    }
}

pub const LOCAL_ONLY: &[&str] = &[
    "--no-local-discovery",
    "--no-global-discovery",
    "--no-relays",
];

pub fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create parent directories");
    }
    std::fs::write(path, content).expect("write file");
}

pub fn wait_for_file(path: &Path, content: &str, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        let current = std::fs::read_to_string(path).ok();
        if current.as_deref() == Some(content) {
            return;
        }
        if Instant::now() >= deadline {
            panic!(
                "{} did not reach the expected content within {timeout:?} (last: {current:?}, expected {content:?})",
                path.display()
            );
        }
        thread::sleep(POLL);
    }
}

pub fn wait_for_absent(path: &Path, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while path.exists() {
        if Instant::now() >= deadline {
            panic!("{} still exists after {timeout:?}", path.display());
        }
        thread::sleep(POLL);
    }
}

pub fn settle(duration: Duration) {
    thread::sleep(duration);
}

pub fn files_named(root: &Path, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.file_name().is_some_and(|n| n == name) {
                found.push(path);
            }
        }
    }
    found
}
