# v1 scope and screen inventory

Type: grilling
Status: open
Blocked by: 03, 07, 19, 20

## Question

What exactly is in v1, and what does each screen do?

v1 is the *work player*: open audio, slow down, transpose, multi-line waveform, markers and
structures with dynamic repeats, keyboard navigation, tight looping, project save. This
ticket turns that sentence into a screen inventory and a list of behaviours, and settles the
cut lines:

- Transposition: independent of stretch, in semitones plus an absolute key when known.
- The fine loop: how short a cell can be, pre-roll, crossfade, whether it can be an
  arbitrary selection or snaps to structures and bars.
- Audio sources: local files only, or a URL through yt-dlp when it is installed?
- Tempo: whether the analysis pass — beats, downbeats, key, loudness, peaks — is part of v1, and
  what the user may do with the result. Decided in [ticket 19](19-grilling-tempo-model.md).
- The playback rate's control and its unit (BPM, percent, ratio, tap). Decided in
  [ticket 20](20-grilling-rate-entry-and-units.md); this ticket only records the answer.
- What the app does with a file whose sample rate is not the device's.
- What is explicitly *not* in v1, so the spec can say so.
