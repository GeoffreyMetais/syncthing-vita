mod common;

use std::path::Path;
use std::time::Duration;

use common::{
    files_named, settle, wait_for_absent, wait_for_file, write_file, Daemon, Node, LOCAL_ONLY,
};

const WAIT: Duration = Duration::from_secs(30);
const NEGATIVE_SETTLE: Duration = Duration::from_secs(3);

fn start_listening(node: &Node, extra: &[&str]) -> Daemon {
    let listen = node.listen_addr();
    let mut args = vec!["--listen", listen.as_str()];
    args.extend_from_slice(LOCAL_ONLY);
    args.extend_from_slice(extra);
    let daemon = node.cli.spawn_daemon(&args);
    daemon.wait_for_log_line("Listening on", WAIT);
    daemon
}

fn spawn_dialer(node: &Node, extra: &[&str]) -> Daemon {
    let mut args: Vec<&str> = LOCAL_ONLY.to_vec();
    args.extend_from_slice(extra);
    node.cli.spawn_daemon(&args)
}

fn path_str(path: &Path) -> &str {
    path.to_str().expect("UTF-8 test path")
}

fn pair(a: &Node, b: &Node, b_receive_only: bool) {
    a.cli.ok(&["device", "add", &b.id, "--name", "bob"]);
    b.cli.ok(&[
        "device",
        "add",
        &a.id,
        "--name",
        "alice",
        "--address",
        &a.listen_addr(),
    ]);
    a.cli.ok(&[
        "folder",
        "add",
        "docs",
        path_str(&a.dir("a-docs")),
        "--device",
        &b.id,
    ]);
    let b_dir = b.dir("b-docs");
    let a_id = a.id.as_str();
    let mut args = vec!["folder", "add", "docs", path_str(&b_dir), "--device", a_id];
    if b_receive_only {
        args.push("--receive-only");
    }
    b.cli.ok(&args);
    a.set_rescan_interval(1);
    b.set_rescan_interval(1);
}

#[test]
fn two_devices_sync_a_folder_both_ways_and_the_receiver_exits_when_synced() {
    let a = Node::new("sync-both-a");
    let b = Node::new("sync-both-b");
    write_file(&a.dir("a-docs/a-root.txt"), "from alice");
    write_file(&a.dir("a-docs/sub/a-nested.txt"), "nested from alice");
    write_file(&b.dir("b-docs/b-root.txt"), "from bob");
    write_file(&b.dir("b-docs/sub/b-nested.txt"), "nested from bob");
    pair(&a, &b, false);

    let _alice = start_listening(&a, &["--exit-after", "90"]);
    let mut bob_daemon = spawn_dialer(&b, &["--exit-when-synced", "--exit-after", "90"]);

    let status = bob_daemon.wait_for_exit(WAIT);
    assert!(
        status.success(),
        "bob exited with {status}\n{}",
        bob_daemon.stdout()
    );
    assert!(
        bob_daemon.stdout().contains("Every device is in sync"),
        "bob's log:\n{}",
        bob_daemon.stdout()
    );

    wait_for_file(&b.dir("b-docs/a-root.txt"), "from alice", WAIT);
    wait_for_file(&b.dir("b-docs/sub/a-nested.txt"), "nested from alice", WAIT);
    wait_for_file(&a.dir("a-docs/b-root.txt"), "from bob", WAIT);
    wait_for_file(&a.dir("a-docs/sub/b-nested.txt"), "nested from bob", WAIT);
}

#[test]
fn modified_and_deleted_files_on_one_side_reach_the_other() {
    let a = Node::new("sync-change-a");
    let b = Node::new("sync-change-b");
    write_file(&a.dir("a-docs/a-root.txt"), "alice v1");
    write_file(&a.dir("a-docs/sub/a-nested.txt"), "nested v1");
    pair(&a, &b, false);

    let _alice = start_listening(&a, &["--exit-after", "120"]);
    let _bob = spawn_dialer(&b, &["--exit-after", "120"]);

    wait_for_file(&b.dir("b-docs/a-root.txt"), "alice v1", WAIT);
    wait_for_file(&b.dir("b-docs/sub/a-nested.txt"), "nested v1", WAIT);

    write_file(
        &a.dir("a-docs/a-root.txt"),
        "alice v2, with a longer content",
    );
    wait_for_file(
        &b.dir("b-docs/a-root.txt"),
        "alice v2, with a longer content",
        WAIT,
    );

    std::fs::remove_file(a.dir("a-docs/sub/a-nested.txt")).expect("delete on alice");
    wait_for_absent(&b.dir("b-docs/sub/a-nested.txt"), WAIT);
}

#[test]
fn connection_from_an_unknown_device_is_refused_and_nothing_is_transferred() {
    let a = Node::new("sync-unknown-a");
    let b = Node::new("sync-unknown-b");
    a.cli
        .ok(&["folder", "add", "docs", path_str(&a.dir("a-docs"))]);
    write_file(&a.dir("a-docs/from-alice.txt"), "alice's file");
    b.cli.ok(&[
        "device",
        "add",
        &a.id,
        "--name",
        "alice",
        "--address",
        &a.listen_addr(),
    ]);
    b.cli.ok(&[
        "folder",
        "add",
        "docs",
        path_str(&b.dir("b-docs")),
        "--device",
        &a.id,
    ]);
    write_file(&b.dir("b-docs/from-bob.txt"), "bob's file");
    a.set_rescan_interval(1);
    b.set_rescan_interval(1);

    let alice_daemon = start_listening(&a, &["--exit-after", "60"]);
    let _bob = spawn_dialer(&b, &["--exit-after", "60"]);

    alice_daemon.wait_for_log_line(&format!("unknown device {}", b.id), WAIT);
    assert!(
        alice_daemon
            .stdout()
            .contains("Connection from unknown device"),
        "alice's log:\n{}",
        alice_daemon.stdout()
    );
    assert!(
        files_named(&b.root, "from-alice.txt").is_empty(),
        "alice's file reached bob"
    );
    assert!(
        files_named(&a.root, "from-bob.txt").is_empty(),
        "bob's file reached alice"
    );
}

#[test]
fn folder_shared_by_a_known_device_is_offered_and_never_synchronized() {
    let a = Node::new("sync-offer-a");
    let b = Node::new("sync-offer-b");
    a.cli.ok(&["device", "add", &b.id, "--name", "bob"]);
    b.cli.ok(&[
        "device",
        "add",
        &a.id,
        "--name",
        "alice",
        "--address",
        &a.listen_addr(),
    ]);
    b.cli.ok(&[
        "folder",
        "add",
        "docs",
        path_str(&b.dir("b-docs")),
        "--device",
        &a.id,
    ]);
    write_file(&b.dir("b-docs/offered-only.txt"), "not for alice yet");
    b.set_rescan_interval(1);

    let alice_daemon = start_listening(&a, &["--exit-after", "60"]);
    let _bob = spawn_dialer(&b, &["--exit-after", "60"]);

    alice_daemon.wait_for_log_line("bob offers folder \"docs\" (docs)", WAIT);
    settle(NEGATIVE_SETTLE);
    assert!(
        files_named(&a.root, "offered-only.txt").is_empty(),
        "a folder that was never accepted was synchronized on alice's side"
    );
}

#[test]
fn receive_only_folder_receives_but_never_sends_local_files() {
    let a = Node::new("sync-recv-a");
    let b = Node::new("sync-recv-b");
    write_file(&a.dir("a-docs/a-only.txt"), "from alice");
    write_file(&b.dir("b-docs/b-only.txt"), "bob's local file");
    pair(&a, &b, true);

    let alice_daemon = start_listening(&a, &["--exit-after", "90"]);
    let mut bob_daemon = spawn_dialer(&b, &["--exit-when-synced", "--exit-after", "90"]);

    let status = bob_daemon.wait_for_exit(WAIT);
    assert!(
        status.success(),
        "bob exited with {status}\n{}",
        bob_daemon.stdout()
    );
    assert!(
        bob_daemon.stdout().contains("In sync with alice"),
        "bob's log:\n{}",
        bob_daemon.stdout()
    );

    wait_for_file(&b.dir("b-docs/a-only.txt"), "from alice", WAIT);
    settle(NEGATIVE_SETTLE);
    assert!(
        files_named(&a.root, "b-only.txt").is_empty(),
        "a file created only on the receive-only device reached the other device\n{}",
        alice_daemon.stdout()
    );
    wait_for_file(&b.dir("b-docs/b-only.txt"), "bob's local file", WAIT);
}

#[test]
fn peer_appears_connected_during_first_sync_on_cli_side() {
    let a = Node::new("sync-conn-first-a");
    let b = Node::new("sync-conn-first-b");
    let server_payload = vec![0x5Au8; 4 * 1024 * 1024];
    let peer_payload = vec![0xA5u8; 1024 * 1024];
    std::fs::create_dir_all(a.dir("a-docs")).expect("create a-docs");
    std::fs::create_dir_all(b.dir("b-docs")).expect("create b-docs");
    std::fs::write(a.dir("a-docs/server_blob.bin"), &server_payload).expect("write server blob");
    std::fs::write(b.dir("b-docs/peer_blob.bin"), &peer_payload).expect("write peer blob");
    pair(&a, &b, false);

    let alice_daemon = start_listening(&a, &["--exit-after", "90"]);
    let mut bob_daemon = spawn_dialer(&b, &["--exit-when-synced", "--exit-after", "90"]);

    alice_daemon.wait_for_log_line("Connected to bob", WAIT);
    alice_daemon.wait_for_log_line("In sync with bob", WAIT);

    let during_sync_log = alice_daemon.stdout();
    let conn_pos = during_sync_log
        .find("Connected to bob")
        .expect("CLI log must contain Connected to bob");
    let recv_pos = during_sync_log
        .find("docs: received peer_blob.bin")
        .expect("CLI log must record receiving peer_blob.bin");
    let insync_pos = during_sync_log
        .find("In sync with bob")
        .expect("CLI log must contain In sync with bob");
    assert!(
        conn_pos < recv_pos && conn_pos < insync_pos,
        "peer must appear connected before file transfers and sync completion:\n{during_sync_log}"
    );
    assert!(
        !during_sync_log[..insync_pos].contains("Disconnected from bob"),
        "peer must not appear disconnected during the first sync:\n{during_sync_log}"
    );

    let status = bob_daemon.wait_for_exit(WAIT);
    assert!(
        status.success(),
        "bob exited with {status}\n{}",
        bob_daemon.stdout()
    );
    assert_eq!(
        std::fs::read(b.dir("b-docs/server_blob.bin")).expect("read downloaded server blob"),
        server_payload
    );
    assert_eq!(
        std::fs::read(a.dir("a-docs/peer_blob.bin")).expect("read uploaded peer blob"),
        peer_payload
    );

    alice_daemon.wait_for_log_line("Disconnected from bob: closed by peer: closing", WAIT);
}
