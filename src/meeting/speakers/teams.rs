//! Microsoft Teams on macOS. A meeting window has a hang-up button, and
//! its gallery is a set of menu items. Teams puts a frame on or inside
//! each speaking tile. The compact view names its speaker in a group.
//!
//! Neither view gives us account ids. As in Meet, remote people with the
//! same cleaned name are indistinguishable, but the user's id is separate.

use super::SpeakerName;
use super::adapter::{AppParticipantId, Observation, ObservedParticipant};
use super::evidence::Untrusted;
use crate::accessibility::tree::{Node, Snapshot};

pub const BUNDLE_ID: &str = "com.microsoft.teams2";
pub const ADAPTER: fn(&Snapshot) -> Observation = observe;

const COMPACT: &str = "Meeting compact view | ";
const FRAME: &str = "vdi-frame-occlusion";
const OWN_ID: &str = "\0self";
const OTHERS_ID: &str = "\0others";

/// A gallery and a compact view can show the same call. Match their titles
/// before combining any marks, and always take the full gallery roster first.
fn observe(snapshot: &Snapshot) -> Observation {
    let mut main = None;
    let mut compact = None;
    for view in snapshot.windows.iter().filter_map(view) {
        let slot = if view.compact {
            &mut compact
        } else {
            &mut main
        };
        if slot.replace(view).is_some() {
            return Observation::Untrusted(Untrusted::TwoWindows);
        }
    }
    match (&main, &compact) {
        (None, None) => return Observation::NoCallWindow,
        (Some(a), Some(b)) if a.title != b.title => {
            return Observation::Untrusted(Untrusted::TwoWindows);
        }
        _ => {}
    }
    let compact_only = main.is_none() && compact.is_some();
    let mut call = Call::default();
    if compact_only {
        call.add_unknown_remote();
    }
    for view in main.into_iter().chain(compact) {
        call.uncertain |= view.loose_frame;
        for (node, marked) in view.tiles {
            let Some(raw) = label(node) else {
                call.uncertain |= marked;
                if marked {
                    call.add_unknown_remote();
                }
                continue;
            };
            let text = normalize(raw);
            let Some((person, muted)) = tile(&text) else {
                call.uncertain |= marked;
                if is_unparsed_remote_tile(&text, marked) {
                    call.add_unknown_remote();
                }
                continue;
            };
            if muted {
                call.mark_muted(&person.id);
            }
            // Teams can leave a stale frame behind after mute.
            call.uncertain |= marked && muted;
            call.add(person, marked && !muted);
        }
        for raw in view.groups {
            let text = normalize(raw);
            if text == "Nobody is speaking" {
                call.uncertain = true;
                continue;
            }
            let speaker = if text == "You are speaking" {
                person("", true)
            } else if text == "is speaking" {
                None
            } else if let Some(name) = text.strip_suffix(" is speaking") {
                person(name, false)
            } else {
                continue;
            };
            match speaker {
                Some(person) => call.add(person, true),
                None => call.uncertain = true,
            }
        }
    }
    call.observation()
}

#[derive(Default)]
struct Call {
    roster: Vec<ObservedParticipant>,
    remote: Vec<AppParticipantId>,
    muted: Vec<AppParticipantId>,
    local_speaking: bool,
    uncertain: bool,
}

impl Call {
    fn add(&mut self, person: ObservedParticipant, marked: bool) {
        if marked {
            if person.is_local {
                self.local_speaking = true;
            } else if !self.remote.contains(&person.id) {
                self.remote.push(person.id.clone());
            }
        }
        if !self.roster.iter().any(|seen| seen.id == person.id) {
            self.roster.push(person);
        }
    }

    fn mark_muted(&mut self, id: &AppParticipantId) {
        if !self.muted.contains(id) {
            self.muted.push(id.clone());
        }
    }

    /// Prevents `Roster::only_remote()` from assigning every remote utterance
    /// to one person when the compact view or an unparseable gallery tile hides
    /// other remote participants.
    fn add_unknown_remote(&mut self) {
        let Some(id) = AppParticipantId::parse(OTHERS_ID) else {
            return;
        };
        if !self.roster.iter().any(|seen| seen.id == id) {
            self.roster.push(ObservedParticipant {
                id,
                name: None,
                is_local: false,
            });
        }
    }

    /// The microphone has its own track. Only a second remote speaker, a stale
    /// mark on a muted tile, or an unexplained mark makes the floor ambiguous.
    fn observation(self) -> Observation {
        let own_id = AppParticipantId::parse(OWN_ID);
        let own_muted = own_id.as_ref().is_some_and(|id| self.muted.contains(id));
        let local_speaking = self.local_speaking && !own_muted;
        let muted_speaker = self.remote.iter().any(|id| self.muted.contains(id))
            || (self.local_speaking && own_muted);
        let floor = if self.uncertain || muted_speaker {
            None
        } else {
            match self.remote.as_slice() {
                [only] => Some(only.clone()),
                [] if local_speaking => own_id,
                _ => None,
            }
        };
        Observation::Active {
            roster: self.roster,
            floor,
            local_speaking,
        }
    }
}

#[derive(Default)]
struct View<'a> {
    title: &'a str,
    compact: bool,
    tiles: Vec<(&'a Node, bool)>,
    groups: Vec<&'a str>,
    loose_frame: bool,
}

/// Keep the nearest tile's index while walking so a frame outside any
/// tile cannot be mistaken for silence alongside a known speaker.
fn view(window: &Node) -> Option<View<'_>> {
    let title = window.title.as_deref().unwrap_or_default();
    let compact = title.strip_prefix(COMPACT).filter(|name| !name.is_empty());
    let mut view = View {
        title: compact.unwrap_or(title),
        compact: compact.is_some(),
        ..Default::default()
    };
    let mut hangup = false;
    let mut stack = vec![(window, None)];
    while let Some((node, mut tile)) = stack.pop() {
        match node.role.as_deref() {
            Some("AXMenu" | "AXMenuBar" | "AXTextArea" | "AXTextField") => continue,
            Some("AXMenuItem") => {
                tile = Some(view.tiles.len());
                view.tiles.push((node, false));
            }
            Some("AXGroup") if view.compact => view.groups.extend(label(node)),
            _ => {}
        }
        hangup |= node.dom_id.as_deref() == Some("hangup-button");
        if node.dom_classes.iter().any(|class| class == FRAME) {
            match tile {
                Some(index) => view.tiles[index].1 = true,
                None => view.loose_frame = true,
            }
        }
        stack.extend(node.children.iter().rev().map(|child| (child, tile)));
    }
    (hangup || view.compact).then_some(view)
}

fn label(node: &Node) -> Option<&str> {
    node.title
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(node.description.as_deref())
}

fn normalize(raw: &str) -> String {
    raw.replace(super::is_invisible, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_tile_suffix(label: &str) -> Option<&str> {
    label
        .strip_suffix(", Context menu is available")
        .or_else(|| label.strip_suffix(", Has context menu"))
        .or_else(|| label.strip_suffix(" More options"))
}

fn is_unparsed_remote_tile(label: &str, marked: bool) -> bool {
    if label.starts_with("Myself video, ")
        || label.to_ascii_lowercase().starts_with("content shared by")
    {
        return false;
    }
    marked || strip_tile_suffix(label).is_some()
}

/// Read English states from the end so "Richardson, Bob" keeps its comma.
/// Anything else that looks like a state or shared content names nobody.
fn tile(label: &str) -> Option<(ObservedParticipant, bool)> {
    let own = label.strip_prefix("Myself video, ");
    let label = own.unwrap_or(label);
    let mut name = strip_tile_suffix(label)?;
    let mut muted = false;
    while let Some((rest, state)) = name.rsplit_once(',') {
        let state = state.trim().to_ascii_lowercase();
        match state.as_str() {
            "muted" => muted = true,
            "unmuted" | "pinned" | "organizer" | "organiser" | "co-organizer" | "presenter"
            | "attendee" | "guest" | "meeting guest" => {}
            _ if ["video is ", "fit to ", "has control of"]
                .iter()
                .any(|prefix| state.starts_with(prefix)) => {}
            _ => break,
        }
        name = rest.trim_end();
    }
    let parts: Vec<_> = name.split(',').map(str::trim).collect();
    if parts.len() > 2
        || (parts.len() == 2
            && parts
                .iter()
                .any(|part| part.is_empty() || part.starts_with(char::is_lowercase)))
    {
        return None;
    }
    Some((person(&parts.join(", "), own.is_some())?, muted))
}

/// Strip stacked badges before SpeakerName applies its length limit.
fn person(shown: &str, mut is_local: bool) -> Option<ObservedParticipant> {
    let mut name = shown.trim();
    while let Some((rest, tag)) = name.rsplit_once(char::is_whitespace) {
        match tag.to_ascii_lowercase().as_str() {
            "(you)" | "(me)" => is_local = true,
            "(guest)" | "(external)" | "external" | "(unfamiliar)" | "unfamiliar"
            | "(unverified)" | "unverified" | "(organizer)" => {}
            _ => break,
        }
        name = rest.trim_end();
    }
    if name.to_ascii_lowercase().starts_with("content shared by")
        || name.split(',').any(|part| {
            matches!(
                part.trim().to_ascii_lowercase().as_str(),
                "spotlighted"
                    | "spotlight"
                    | "hand raised"
                    | "raised hand"
                    | "presenting"
                    | "speaking"
                    | "you"
                    | "nobody"
                    | "unknown"
                    | "someone"
            )
        })
    {
        return None;
    }
    let name = SpeakerName::parse(name);
    let id = AppParticipantId::parse(if is_local {
        OWN_ID
    } else {
        name.as_ref()?.as_str()
    })?;
    Some(ObservedParticipant { id, name, is_local })
}

#[cfg(test)]
mod tests;
