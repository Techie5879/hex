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
    let mut call = Call::default();
    for view in main.into_iter().chain(compact) {
        call.uncertain |= view.loose_frame;
        for (node, marked) in view.tiles {
            let Some((person, muted)) = label(node).and_then(tile) else {
                call.uncertain |= marked;
                continue;
            };
            // Teams can leave a stale frame behind after mute.
            call.uncertain |= marked && muted;
            call.add(person, marked && !muted);
        }
        for label in view.groups {
            if label == "Nobody is speaking" {
                call.uncertain = true;
                continue;
            }
            let speaker = if label == "You are speaking" {
                person("", true)
            } else if let Some(name) = label.strip_suffix(" is speaking") {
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

    /// The microphone has its own track. Only a second remote speaker or
    /// an unexplained mark makes the remote track ambiguous.
    fn observation(self) -> Observation {
        let floor = if self.uncertain {
            None
        } else {
            match self.remote.as_slice() {
                [only] => Some(only.clone()),
                [] if self.local_speaking => AppParticipantId::parse(OWN_ID),
                _ => None,
            }
        };
        Observation::Active {
            roster: self.roster,
            floor,
            local_speaking: self.local_speaking,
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

/// Read English states from the end so "Richardson, Bob" keeps its comma.
/// Anything else that looks like a state or shared content names nobody.
fn tile(label: &str) -> Option<(ObservedParticipant, bool)> {
    let label = label.trim();
    let own = label.strip_prefix("Myself video, ");
    let label = own.unwrap_or(label);
    let mut name = label
        .strip_suffix(", Context menu is available")
        .or_else(|| label.strip_suffix(", Has context menu"))
        .or_else(|| label.strip_suffix(" More options"))?;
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
    let visible = shown.replace(super::is_invisible, "");
    let mut name = visible.trim();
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
