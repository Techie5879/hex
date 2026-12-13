//! Synthetic Teams windows in the shape macOS Accessibility reports.

use super::*;
use crate::accessibility::tree::Cut;

fn node(role: &str, children: Vec<Node>) -> Node {
    Node {
        role: Some(role.into()),
        children,
        ..Default::default()
    }
}

fn frame() -> Node {
    Node {
        dom_classes: vec![FRAME.into()],
        ..node("AXGroup", vec![])
    }
}

fn item(label: &str, marked: bool) -> Node {
    let mut inner = frame();
    if !marked {
        inner.dom_classes = vec!["vdi-occlusion".into()];
    }
    Node {
        description: Some(label.into()),
        ..node("AXMenuItem", vec![node("AXGroup", vec![inner])])
    }
}

fn tile(name: &str, marked: bool) -> Node {
    item(&format!("{name}, Context menu is available"), marked)
}

fn gallery(tiles: Vec<Node>) -> Node {
    let hangup = Node {
        dom_id: Some("hangup-button".into()),
        ..node("AXButton", vec![])
    };
    Node {
        title: Some("Sync".into()),
        ..node(
            "AXWindow",
            vec![node("AXWebArea", vec![hangup, node("AXGroup", tiles)])],
        )
    }
}

fn compact(meeting: &str, label: &str) -> Node {
    let group = Node {
        title: Some(label.into()),
        ..node("AXGroup", vec![])
    };
    Node {
        title: Some(format!("Meeting compact view | {meeting}")),
        ..node("AXWindow", vec![group])
    }
}

fn read(windows: Vec<Node>) -> Observation {
    Observation::of(
        &Snapshot {
            windows,
            ..Default::default()
        },
        &ADAPTER,
    )
}

fn id(name: &str) -> AppParticipantId {
    AppParticipantId::parse(name).unwrap()
}

fn participant(name: &str, is_local: bool) -> ObservedParticipant {
    ObservedParticipant {
        id: id(if is_local { OWN_ID } else { name }),
        name: SpeakerName::parse(name),
        is_local,
    }
}

fn floor(windows: Vec<Node>) -> Option<AppParticipantId> {
    match read(windows) {
        Observation::Active { floor, .. } => floor,
        other => panic!("expected a call, got {other:?}"),
    }
}

#[test]
fn the_gallery_includes_quiet_muted_and_pinned_people() {
    let call = gallery(vec![
        tile("Ana Ruiz (Guest), Pinned, video is off", false),
        item(
            "Richardson, Bob, Organizer, unmuted, Has context menu",
            true,
        ),
        item("Lee Chen (External), muted More options", false),
        tile("Myself video, Carol, unmuted", true),
    ]);
    assert_eq!(
        read(vec![call]),
        Observation::Active {
            roster: vec![
                participant("Ana Ruiz", false),
                participant("Richardson, Bob", false),
                participant("Lee Chen", false),
                participant("Carol", true),
            ],
            floor: Some(id("Richardson, Bob")),
            local_speaking: true,
        }
    );
}

#[test]
fn badges_and_pinning_do_not_change_the_identity_or_mark_a_tile() {
    for label in [
        "Ana Ruiz Unverified, video is on, pinned",
        "Ana Ruiz (EXTERNAL) (Unfamiliar), co-organizer",
        "Ana Ruiz (Guest), Presenter",
        "Ana Ruiz (Organizer), Fit to frame",
        "Ana Ruiz\u{a0}External  unfamiliar\u{200e}",
        "Ana Ruiz\nExternal\tUnfamiliar, meeting guest",
    ] {
        assert_eq!(
            floor(vec![gallery(vec![tile(label, false)])]),
            None,
            "{label}"
        );
        let call = gallery(vec![tile(label, true), tile("Ana Ruiz", true)]);
        assert_eq!(
            read(vec![call]),
            Observation::Active {
                roster: vec![participant("Ana Ruiz", false)],
                floor: Some(id("Ana Ruiz")),
                local_speaking: false,
            },
            "{label}"
        );
    }
}

#[test]
fn the_user_and_a_remote_namesake_have_separate_ids() {
    for own in ["Myself video, Ana", "Ana (You)", "Ana (ME) External"] {
        for marked in [false, true] {
            let call = gallery(vec![tile(own, true), tile("Ana", marked)]);
            assert_eq!(
                read(vec![call]),
                Observation::Active {
                    roster: vec![participant("Ana", true), participant("Ana", false)],
                    floor: Some(id(if marked { "Ana" } else { OWN_ID })),
                    local_speaking: true,
                },
                "{own}"
            );
        }
    }
}

#[test]
fn two_remote_marks_leave_the_floor_open_even_with_a_compact_speaker() {
    let call = gallery(vec![
        tile("Ana", true),
        tile("Ben", true),
        tile("Carol (Me)", true),
    ]);
    let seen = Observation::Active {
        roster: vec![
            participant("Ana", false),
            participant("Ben", false),
            participant("Carol", true),
        ],
        floor: None,
        local_speaking: true,
    };
    assert_eq!(read(vec![call.clone()]), seen);
    assert_eq!(read(vec![compact("Sync", "Ana is speaking"), call]), seen);
}

#[test]
fn an_unexplained_or_muted_frame_blocks_a_guess() {
    for unknown in [
        frame(),
        tile("Ben, muted", true),
        tile("Content shared by Ben", true),
        tile("Ben, unknown-state", true),
        tile("Ben, Hand raised", true),
        tile("Ben, Speaking", true),
        tile("Ben, Carol, Dana", true),
        item("Ben, stummgeschaltet, Kontextmenü ist verfügbar", true),
        item("", true),
    ] {
        assert_eq!(floor(vec![gallery(vec![tile("Ana", true), unknown])]), None);
    }
}

#[test]
fn the_frame_can_be_the_last_of_164_classes_on_the_tile_itself() {
    let mut styled = tile("Ana", false);
    styled.title = styled.description.take();
    styled.dom_classes = (0..163)
        .map(|index| format!("fixture-class-{index}"))
        .collect();
    styled.dom_classes.push(FRAME.into());
    assert_eq!(floor(vec![gallery(vec![styled])]), Some(id("Ana")));
}

#[test]
fn only_meeting_windows_and_visible_tiles_count() {
    let chat = node("AXWindow", vec![tile("Dana", true)]);
    assert_eq!(read(vec![chat.clone()]), Observation::NoCallWindow);
    let mut tiles = vec![tile("Ana", true)];
    for role in ["AXMenu", "AXMenuBar", "AXTextArea", "AXTextField"] {
        tiles.push(node(role, vec![tile("Dana", true), frame()]));
    }
    assert_eq!(
        read(vec![chat, gallery(tiles)]),
        Observation::Active {
            roster: vec![participant("Ana", false)],
            floor: Some(id("Ana")),
            local_speaking: false,
        }
    );
}

#[test]
fn compact_view_uses_the_same_remote_and_local_ids_as_the_gallery() {
    let remote = compact("Sync", "Ana (Guest) is speaking");
    let local = compact("Sync", "You are speaking");
    let others = ObservedParticipant {
        id: id(OTHERS_ID),
        name: None,
        is_local: false,
    };
    assert_eq!(
        read(vec![remote.clone()]),
        Observation::Active {
            roster: vec![others.clone(), participant("Ana", false)],
            floor: Some(id("Ana")),
            local_speaking: false,
        }
    );
    assert_eq!(
        read(vec![local.clone()]),
        Observation::Active {
            roster: vec![others, participant("", true)],
            floor: Some(id(OWN_ID)),
            local_speaking: true,
        }
    );
    for (small, own, other) in [
        (remote.clone(), true, false),
        (remote, true, true),
        (local, false, true),
    ] {
        let full = gallery(vec![
            tile("Carol (Me)", own),
            tile("Ana", other),
            tile("Ben", false),
        ]);
        assert_eq!(
            read(vec![small, full]),
            Observation::Active {
                roster: vec![
                    participant("Carol", true),
                    participant("Ana", false),
                    participant("Ben", false)
                ],
                floor: Some(id("Ana")),
                local_speaking: true,
            }
        );
    }
}

#[test]
fn compact_silence_and_conflicting_or_missing_names_leave_the_floor_open() {
    assert_eq!(
        read(vec![compact("Sync", "Nobody is speaking")]),
        Observation::Active {
            roster: vec![ObservedParticipant {
                id: id(OTHERS_ID),
                name: None,
                is_local: false,
            }],
            floor: None,
            local_speaking: false,
        }
    );
    for label in ["Nobody is speaking", "Ben is speaking", " is speaking"] {
        assert_eq!(
            floor(vec![
                gallery(vec![tile("Ana", true)]),
                compact("Sync", label)
            ]),
            None
        );
    }
}

#[test]
fn a_muted_gallery_tile_blocks_a_stale_compact_speaking_label() {
    let call = gallery(vec![tile("Ana", false), tile("Ben, muted", false)]);
    assert_eq!(floor(vec![call, compact("Sync", "Ben is speaking")]), None);
    let own_muted = gallery(vec![
        tile("Myself video, Carol, muted", false),
        tile("Ana", false),
    ]);
    assert_eq!(
        read(vec![own_muted, compact("Sync", "You are speaking")]),
        Observation::Active {
            roster: vec![participant("Carol", true), participant("Ana", false)],
            floor: None,
            local_speaking: false,
        }
    );
}

#[test]
fn non_ascii_spaces_and_invisible_marks_keep_self_tiles_local() {
    for raw in [
        "Myself video,\u{a0}Carol, unmuted, Has context menu",
        "\u{200e}Myself video, Carol, unmuted, Has context menu",
    ] {
        assert_eq!(
            read(vec![gallery(vec![item(raw, true)])]),
            Observation::Active {
                roster: vec![participant("Carol", true)],
                floor: Some(id(OWN_ID)),
                local_speaking: true,
            }
        );
    }
}

#[test]
fn unparseable_gallery_tile_adds_nameless_placeholder_but_shared_or_self_does_not() {
    let others = ObservedParticipant {
        id: id(OTHERS_ID),
        name: None,
        is_local: false,
    };
    assert_eq!(
        read(vec![gallery(vec![
            tile("Ana", true),
            tile("de Silva, Ana", false),
        ])]),
        Observation::Active {
            roster: vec![participant("Ana", false), others.clone()],
            floor: Some(id("Ana")),
            local_speaking: false,
        }
    );
    // A marked tile with an empty/unrecognized label also blocks only_remote.
    assert_eq!(
        read(vec![gallery(vec![tile("Ana", true), item("", true)])]),
        Observation::Active {
            roster: vec![participant("Ana", false), others],
            floor: None,
            local_speaking: false,
        }
    );
    // Shared-content tiles and unparseable own tiles do not add a phantom remote.
    assert_eq!(
        read(vec![gallery(vec![
            tile("Ana", true),
            tile("Content shared by Ana", false),
            item(
                "Myself video, de Silva, Ana, unmuted, Has context menu",
                false
            ),
        ])]),
        Observation::Active {
            roster: vec![participant("Ana", false)],
            floor: Some(id("Ana")),
            local_speaking: false,
        }
    );
}

#[test]
fn two_meetings_cannot_be_reconciled() {
    let main = gallery(vec![tile("Ana", true)]);
    let small = compact("Sync", "Ana is speaking");
    let other = compact("Standup", "Ben is speaking");
    for windows in [
        vec![main.clone(), main.clone()],
        vec![main, other.clone()],
        vec![small, other],
    ] {
        assert_eq!(read(windows), Observation::Untrusted(Untrusted::TwoWindows));
    }
}

#[test]
fn a_cut_short_gallery_never_names_its_only_visible_speaker() {
    let snapshot = Snapshot {
        windows: vec![gallery(vec![tile("Ana", true)])],
        cut_short: vec![Cut::Nodes],
        ..Default::default()
    };
    assert_eq!(
        Observation::of(&snapshot, &ADAPTER),
        Observation::Untrusted(Untrusted::CutShort)
    );
}
