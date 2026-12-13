//! Replay Teams windows through the registered adapter, reader and transcript namer.

use super::*;
use crate::accessibility::tree::{Cut, Node, Snapshot};
use crate::meeting::speakers::adapter::Observation;
use crate::meeting::speakers::evidence::Untrusted;
use crate::meeting::speakers::reader::PollState;
use crate::meeting::speakers::registry::call_app_in;
use crate::meeting::speakers::watch::FloorTransitionTracker;

fn gallery(speaking: &[u32]) -> Node {
    let mut children = vec![Node {
        dom_id: Some("hangup-button".into()),
        ..Node::default()
    }];
    for (who, label) in [
        (CAROL, "Myself video, Carol, unmuted, Has context menu"),
        (
            ALICE,
            "Alice External Unfamiliar, pinned, Context menu is available",
        ),
        (BOB, "Bob (Guest), unmuted, Context menu is available"),
    ] {
        let mut tile = Node {
            role: Some("AXMenuItem".into()),
            description: Some(label.into()),
            ..Node::default()
        };
        if speaking.contains(&who) {
            tile.dom_classes.push("vdi-frame-occlusion".into());
        }
        children.push(tile);
    }
    Node {
        role: Some("AXWindow".into()),
        title: Some("Sync".into()),
        children,
        ..Node::default()
    }
}

fn compact(meeting: &str, speaker: &str) -> Node {
    Node {
        role: Some("AXWindow".into()),
        title: Some(format!("Meeting compact view | {meeting}")),
        children: vec![Node {
            role: Some("AXGroup".into()),
            description: Some(format!("{speaker} is speaking")),
            ..Node::default()
        }],
        ..Node::default()
    }
}

fn replay_with_people(
    end_ms: u64,
    expected_people: u32,
    snapshot: impl Fn(u64) -> Snapshot,
) -> Vec<Evidence> {
    let (_, adapter) = call_app_in("com.microsoft.teams2", false, true).unwrap();
    let mut state = PollState::continuing(&[]);
    let mut evidence = Vec::new();
    for at in (0..=end_ms).step_by(POLL as usize) {
        let observation = Observation::of(&snapshot(at), adapter);
        evidence.extend(state.observe(at, observation).evidence);
    }
    assert_eq!(state.tally().people, expected_people);
    assert_eq!(state.tally().unknown_holder, 0);
    evidence
}

fn replay(end_ms: u64, snapshot: impl Fn(u64) -> Snapshot) -> Vec<Evidence> {
    replay_with_people(end_ms, 3, snapshot)
}

#[test]
fn the_roster_survives_crosstalk_and_switches_between_gallery_and_compact() {
    let evidence = replay_with_people(11_000, 4, |at| Snapshot {
        windows: match at {
            1_500..=3_000 => vec![gallery(&[CAROL, ALICE])],
            3_001..=5_000 => vec![compact("Sync", "Alice"), gallery(&[ALICE])],
            7_500..=10_000 => vec![compact("Sync", "Bob")],
            _ => vec![gallery(&[])],
        },
        ..Snapshot::default()
    });
    assert_eq!(evidence[..3], huddle());
    assert!(!local_floor(&evidence).is_empty());
    let (named, summary) = derive(&two_turns_heard(), &evidence);
    assert_eq!(labels(&named), ["Alice", "You", "Bob"]);
    assert_eq!(summary.only_remote_participant, 0);
}

#[test]
fn ambiguous_marks_and_incomplete_windows_leave_their_turns_unnamed() {
    let evidence = replay(24_000, |at| {
        let mut snapshot = Snapshot {
            windows: vec![gallery(&[ALICE])],
            ..Snapshot::default()
        };
        match at / 4_000 {
            1 => snapshot.windows = vec![gallery(&[ALICE, BOB])],
            2 => snapshot.windows[0].children.push(Node {
                dom_classes: vec!["vdi-frame-occlusion".into()],
                ..Node::default()
            }),
            3 => snapshot.cut_short.push(Cut::Deadline),
            4 => snapshot.windows.push(compact("Other", "Alice")),
            5 => snapshot.windows = vec![gallery(&[BOB])],
            _ => {}
        }
        snapshot
    });
    for reason in [Untrusted::CutShort, Untrusted::TwoWindows] {
        assert!(
            evidence.iter().any(
                |line| matches!(line, Evidence::Untrusted { reason: why, .. } if *why == reason)
            )
        );
    }
    let turns: Vec<_> = (0..6)
        .map(|i| {
            let start = i * 4_000 + 1_000;
            them(start, start + 1_000, "An update.")
        })
        .collect();
    let (named, _) = derive(&turns, &evidence);
    assert_eq!(
        labels(&named),
        ["Alice", "Them", "Them", "Them", "Them", "Bob"]
    );
}

#[test]
fn a_brief_false_mark_does_not_switch_the_floor_or_override_the_voice() {
    // Four clean solo turns per person enroll both voices. Bob's tile
    // flashes once during Alice's next turn, then stays dark throughout
    // his own. Only the voiceprint can recover that last turn.
    let turns: Vec<_> = (0..10)
        .map(|i| {
            let start = i * 6_000 + 1_000;
            let who = if i % 2 == 0 { ALICE } else { BOB };
            (start, start + if i == 9 { 1_300 } else { 2_400 }, who)
        })
        .collect();
    let entries: Vec<_> = turns
        .iter()
        .map(|&(s, e, _)| them(s, e, "A short update."))
        .collect();
    let evidence = replay(60_000, |at| {
        let marked = if at == 51_000 {
            Some(BOB)
        } else {
            turns[..9]
                .iter()
                .find_map(|&(s, e, who)| (s + 500..=e + 1_000).contains(&at).then_some(who))
        };
        Snapshot {
            windows: vec![gallery(marked.as_slice())],
            ..Snapshot::default()
        }
    });
    let mut changes = Vec::new();
    FloorTransitionTracker::default().observe(&evidence, |at| changes.push(at));
    assert_eq!(
        changes,
        (1..9).map(|i| i * 6_000 + 1_500).collect::<Vec<_>>()
    );
    let (by_floor, _) = derive(&entries, &evidence);
    assert_eq!(labels(&by_floor)[8..], ["Alice", "Them"]);

    let directory = folder("teams-voiceprints");
    let model = directory.join("synthetic.onnx");
    write_synthetic_embedder_onnx(&model);
    write_synthetic_system_wav(&directory.join("system.wav"), 60_000, &turns);
    let (named, _) = derive_with_voice(
        Some((&directory, &model)),
        &entries,
        &[],
        &evidence,
        &mut SessionVoiceCache::default(),
        None,
    );
    fs::remove_dir_all(directory).unwrap();
    assert_eq!(
        labels(&named),
        [
            "Alice", "Bob", "Alice", "Bob", "Alice", "Bob", "Alice", "Bob", "Alice", "Bob"
        ]
    );
}

#[test]
fn compact_only_call_never_assigns_unshown_speakers_to_the_only_named_person() {
    let evidence = replay_with_people(11_000, 2, |at| Snapshot {
        windows: vec![if (1_500..=5_000).contains(&at) {
            compact("Sync", "Alice")
        } else {
            Node {
                role: Some("AXWindow".into()),
                title: Some("Meeting compact view | Sync".into()),
                children: vec![Node {
                    role: Some("AXGroup".into()),
                    description: Some("Nobody is speaking".into()),
                    ..Node::default()
                }],
                ..Node::default()
            }
        }],
        ..Snapshot::default()
    });
    let (named, summary) = derive(&two_turns_heard(), &evidence);
    assert_eq!(labels(&named), ["Alice", "You", "Them"]);
    assert_eq!(summary.only_remote_participant, 0);
}

#[test]
fn unparseable_second_gallery_tile_never_triggers_only_remote_shortcut() {
    let evidence = replay_with_people(11_000, 2, |at| {
        let mut alice = Node {
            role: Some("AXMenuItem".into()),
            description: Some("Alice, unmuted, Context menu is available".into()),
            ..Node::default()
        };
        if (1_500..=5_000).contains(&at) {
            alice.dom_classes.push("vdi-frame-occlusion".into());
        }
        let unparseable = Node {
            role: Some("AXMenuItem".into()),
            description: Some("de Silva, Ana, unmuted, Context menu is available".into()),
            ..Node::default()
        };
        Snapshot {
            windows: vec![Node {
                role: Some("AXWindow".into()),
                title: Some("Sync".into()),
                children: vec![
                    Node {
                        dom_id: Some("hangup-button".into()),
                        ..Node::default()
                    },
                    alice,
                    unparseable,
                ],
                ..Node::default()
            }],
            ..Snapshot::default()
        }
    });
    let (named, summary) = derive(&two_turns_heard(), &evidence);
    assert_eq!(labels(&named), ["Alice", "You", "Them"]);
    assert_eq!(summary.only_remote_participant, 0);
}

#[test]
fn marked_unlabeled_gallery_tile_never_triggers_only_remote_shortcut() {
    let evidence = replay_with_people(11_000, 2, |at| {
        let mut alice = Node {
            role: Some("AXMenuItem".into()),
            description: Some("Alice, unmuted, Context menu is available".into()),
            ..Node::default()
        };
        if (1_500..=5_000).contains(&at) {
            alice.dom_classes.push("vdi-frame-occlusion".into());
        }
        let mut unknown = Node {
            role: Some("AXMenuItem".into()),
            description: Some(String::new()),
            ..Node::default()
        };
        if (7_500..=10_000).contains(&at) {
            unknown.dom_classes.push("vdi-frame-occlusion".into());
        }
        Snapshot {
            windows: vec![Node {
                role: Some("AXWindow".into()),
                title: Some("Sync".into()),
                children: vec![
                    Node {
                        dom_id: Some("hangup-button".into()),
                        ..Node::default()
                    },
                    alice,
                    unknown,
                ],
                ..Node::default()
            }],
            ..Snapshot::default()
        }
    });
    let (named, summary) = derive(&two_turns_heard(), &evidence);
    assert_eq!(labels(&named), ["Alice", "You", "Them"]);
    assert_eq!(summary.only_remote_participant, 0);
}
