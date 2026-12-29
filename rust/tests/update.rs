//! `update_gossip_config_from_peers` — `CLIENT_SPEC.md` §7, offline.
#![cfg(feature = "client")]

use std::path::PathBuf;

use hl_peers::{
    update_gossip_config_from_peers, Envelope, Error, GossipConfig, MergeOpts, Peer, SaveOpts,
    UpdateOpts,
};

struct TempFile(PathBuf);

impl TempFile {
    fn new(tag: &str) -> TempFile {
        let dir =
            std::env::temp_dir().join(format!("hl-peers-update-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempFile(dir.join("override_gossip_config.json"))
    }
    fn holding(tag: &str, config: &GossipConfig) -> TempFile {
        let file = TempFile::new(tag);
        config.save(&file.0, &SaveOpts::default()).unwrap();
        file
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

/// Two peers and an envelope that states `chain`.
fn answer(chain: &str) -> (Vec<Peer>, Envelope) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures/http/peers_owner_q1_cc_de.json"
    );
    let fixture: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut body = fixture["response"]["body"].clone();
    body["chain"] = chain.into();
    (
        serde_json::from_value(body["peers"].clone()).unwrap(),
        serde_json::from_value(body).unwrap(),
    )
}

fn with_merge(merge: MergeOpts) -> UpdateOpts {
    UpdateOpts::default().with_merge(merge)
}

fn assert_chain_refused(result: hl_peers::Result<hl_peers::UpdateResult>) {
    match result {
        Err(Error::Invalid { parameter, .. }) => assert_eq!(parameter, "chain"),
        other => panic!("expected Invalid on chain, got {other:?}"),
    }
}

#[test]
fn try_new_peers_reaches_a_new_file() {
    let file = TempFile::new("tnp-new");
    let (peers, envelope) = answer("Mainnet");
    let opts = with_merge(MergeOpts::default().with_try_new_peers(false));
    update_gossip_config_from_peers(&peers, Some(envelope), Some(&file.0), &opts).unwrap();
    assert!(file.text().contains("\"try_new_peers\": false"));
}

#[test]
fn try_new_peers_changes_an_existing_file_only_when_given() {
    for (before, given, after) in [
        (true, Some(false), false),
        (false, Some(true), true),
        (false, None, false),
    ] {
        let mut config = GossipConfig::new("Mainnet", ["203.0.113.9"]);
        config.set_try_new_peers(before);
        let file = TempFile::holding("tnp-existing", &config);
        let (peers, envelope) = answer("Mainnet");
        let merge = match given {
            Some(value) => MergeOpts::default().with_try_new_peers(value),
            None => MergeOpts::default(),
        };
        update_gossip_config_from_peers(&peers, Some(envelope), Some(&file.0), &with_merge(merge))
            .unwrap();
        assert!(
            file.text().contains(&format!("\"try_new_peers\": {after}")),
            "before={before} given={given:?}: {}",
            file.text()
        );
    }
}

#[test]
fn mainnet_peers_are_refused_for_a_testnet_file() {
    let file = TempFile::holding("chain", &GossipConfig::new("Testnet", ["203.0.113.9"]));
    let before = file.text();
    for merge in [
        MergeOpts::default(),
        MergeOpts::default().with_chain("Testnet"),
    ] {
        let (peers, envelope) = answer("Mainnet");
        assert_chain_refused(update_gossip_config_from_peers(
            &peers,
            Some(envelope),
            Some(&file.0),
            &with_merge(merge),
        ));
        assert_eq!(file.text(), before);
    }
}

#[test]
fn mainnet_peers_are_refused_for_a_new_testnet_file() {
    let file = TempFile::new("chain-new");
    let (peers, envelope) = answer("Mainnet");
    assert_chain_refused(update_gossip_config_from_peers(
        &peers,
        Some(envelope),
        Some(&file.0),
        &with_merge(MergeOpts::default().with_chain("Testnet")),
    ));
    assert!(!file.0.exists());
}

#[test]
fn a_chain_option_that_disagrees_with_the_file_is_refused() {
    let file = TempFile::holding("chain-opt", &GossipConfig::new("Testnet", ["203.0.113.9"]));
    let before = file.text();
    let (peers, _) = answer("Mainnet");
    assert_chain_refused(update_gossip_config_from_peers(
        &peers,
        None,
        Some(&file.0),
        &with_merge(MergeOpts::default().with_chain("Mainnet")),
    ));
    assert_eq!(file.text(), before);
}

#[test]
fn a_matching_chain_and_a_file_without_one_still_update() {
    let file = TempFile::holding("chain-same", &GossipConfig::new("Testnet", ["203.0.113.9"]));
    let (peers, envelope) = answer("Testnet");
    let res = update_gossip_config_from_peers(
        &peers,
        Some(envelope),
        Some(&file.0),
        &UpdateOpts::default(),
    )
    .unwrap();
    assert_eq!(res.config.root_ips(), vec!["192.0.2.10", "192.0.2.11"]);

    std::fs::write(
        &file.0,
        "{\"root_node_ips\": [{\"Ip\": \"203.0.113.9\"}]}\n",
    )
    .unwrap();
    let (peers, envelope) = answer("Mainnet");
    let res = update_gossip_config_from_peers(
        &peers,
        Some(envelope),
        Some(&file.0),
        &UpdateOpts::default(),
    )
    .unwrap();
    assert_eq!(res.config.root_ips(), vec!["192.0.2.10", "192.0.2.11"]);
    assert!(!file.text().contains("chain"));
}
