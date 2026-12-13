# Meeting snapshots

On macOS, turn on **Labs › Meetings › Meeting snapshots** before starting a
recording. The switch is off by default. The CLI equivalent is
`hex labs on meeting-snapshots` and the setting is `labs.meeting_snapshots`.

Hex needs Accessibility and Screen Recording permission and the native
Microsoft Teams app with its interface in English. During a Teams or manual
recording, Hex looks for a single remote share. It checks the Teams window
and the shared region before and after capture, then saves only the shared
region, including any black bars inside it. It skips your own shares,
minimized windows and ambiguous matches. There is no desktop fallback.

## During a recording

Open the recording in Meetings to check the status, grant Screen Recording
access, pause snapshots or resume them. Audio recording continues while
snapshots are paused. If the Teams window changes, the recording pill warns
you and snapshots stop for that recording. Start another recording to use
the new window.

Hex samples changes on a background thread. A large change must settle for
half a second and a small edit for a second and a half. If the view keeps
changing, Hex can save a representative frame after two seconds and then
at most once every 30 seconds. Dictation takes priority. A gap notice marks
interruptions, pauses, sparse sampling and storage limits.

## Saved images

Choose **Show images** to browse six timestamped previews at a time. Reveal
an image in Finder or choose **Delete…** and confirm to remove it. Returning
to an identical slide can create a second timestamp for the same file.
Deleting its last timestamp removes the image and thumbnail.

Each recording can keep up to 400 snapshots and 200 MiB of image data in
its private `snapshots` directory. Hex keeps images local and excludes them
from summaries, OpenCode requests and Markdown exports. Turning the lab off
stops capture immediately and leaves saved images available. Turning it
back on takes effect with the next recording. Meeting retention and deletion
move the folder, including its images, to the Trash.
