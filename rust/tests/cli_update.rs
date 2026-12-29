//! `hl-peers gossip update` as a process, against a loopback server.
#![cfg(feature = "cli")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const START: &str =
    "{\"chain\": \"Mainnet\", \"root_node_ips\": [{\"Ip\": \"203.0.113.9\"}], \"try_new_peers\": true}\n";

struct TempFile(PathBuf);

impl TempFile {
    fn new(tag: &str) -> TempFile {
        let dir = std::env::temp_dir().join(format!("hl-peers-cli-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("override_gossip_config.json");
        std::fs::write(&path, START).unwrap();
        TempFile(path)
    }
    fn text(&self) -> String {
        std::fs::read_to_string(&self.0).unwrap()
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

/// A server that answers every request with the same two Mainnet peers.
fn serve_two_peers() -> String {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures/http/peers_owner_q1_cc_de.json"
    );
    let fixture: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let body = fixture["response"]["body"].to_string();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") && matches!(stream.read(&mut byte), Ok(1)) {
                head.push(byte[0]);
            }
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    url
}

fn update(path: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hl-peers"))
        .args(["--base-url", &serve_two_peers(), "gossip", "update"])
        .args(["--cc", "DE", "--path"])
        .arg(path)
        .args(extra)
        .env_remove("HL_PEER_API_KEY")
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn n_gossip_peers_reaches_the_file() {
    let file = TempFile::new("written");
    let output = update(&file.0, &["--n-gossip-peers", "20"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(file.text().contains("192.0.2.10"), "{}", file.text());
    assert!(
        file.text().contains("\"n_gossip_peers\": 20"),
        "{}",
        file.text()
    );
}

#[test]
fn n_gossip_peers_shows_in_the_dry_run_diff() {
    let file = TempFile::new("dry-run");
    let output = update(&file.0, &["--n-gossip-peers", "20", "--dry-run"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let diff = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(diff.contains("\"n_gossip_peers\": 20"), "{diff}");
    assert_eq!(file.text(), START);
}

#[test]
fn an_out_of_range_n_gossip_peers_writes_nothing() {
    let file = TempFile::new("refused");
    let output = update(&file.0, &["--n-gossip-peers", "7"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("n_gossip_peers"),
        "{}",
        stderr(&output)
    );
    assert_eq!(file.text(), START);
}

#[test]
fn without_the_option_the_key_stays_absent() {
    let file = TempFile::new("absent");
    let output = update(&file.0, &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(file.text().contains("192.0.2.10"), "{}", file.text());
    assert!(!file.text().contains("n_gossip_peers"), "{}", file.text());
}

#[test]
fn stdout_starts_from_the_file_at_path() {
    let file = TempFile::new("stdout");
    let output = update(&file.0, &["--mode", "append", "--stdout"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let roots = printed["root_node_ips"].as_array().unwrap();
    assert_eq!(roots[0]["Ip"], "203.0.113.9", "{printed}");
    assert!(roots.len() > 1, "{printed}");
    assert_eq!(file.text(), START);
}

#[test]
fn neither_path_nor_stdout_is_a_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_hl-peers"))
        .args(["--base-url", &serve_two_peers(), "gossip", "update"])
        .args(["--cc", "DE"])
        .env_remove("HL_PEER_API_KEY")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("--path"), "{}", stderr(&output));
}
