# waveform-prototype

Throwaway code that answers [issue 08](../../.scratch/transcribe-app-v1/issues/08-prototype-multi-line-waveform.md)
— what the multi-line waveform looks like, and how it behaves on a piece of music — and, since
[issue 09](../../.scratch/transcribe-app-v1/issues/09-prototype-workspace-layout.md), how the
workspace is arranged around it. It is not the player, and nothing here is meant to survive into
`crates/app`.

## Run

```sh
cargo run --release -p waveform-prototype                    # Erroll Garner – Like It Is (2:48)
cargo run --release -p waveform-prototype -- song.mp3        # mp3, ogg/vorbis, flac, m4a/aac, wav, aiff
cargo run --release -p waveform-prototype -- --synthetic     # six minutes of fake signal
cargo run --release -p waveform-prototype -- --info song.ogg # duration and rate, no window
```

Inside the window, **Open audio…** loads a file through a dialog. Opus files are the one thing
symphonia 0.6 cannot decode: an `.opus` file fails with "unsupported audio codec". That is a gap
for the spec, not a prototype bug.

There is no audio output: the playhead runs on a fake clock (`space`), and the help says so on
first run. The question is where lines break and how the display reads, not what slowdown sounds
like. Annotations (parts, marks) are generated, not read from a project file.

Target material is one piece, up to about ten minutes. Peaks are decoded in a stream at 120
buckets per second, so even a long file never sits decoded in memory.

## The line breaks

Selectable in the top bar (or `1` `2`):

| Line break | What it does |
|---|---|
| Continuous | a fixed span per line, anchored at the region start, whatever the music does (the Audipo model) |
| Break at part changes | a new line at each part change; a part longer than the zoom allows wraps; a sliver opens the next line |

The "fixed bars per line" break was in an earlier build and is gone: it needs a tempo v1 does
not have, and guessing 132 bpm drifts against the music the moment the tempo moves.

The zoom is **one scale for every line**: `pixels per second`. A line spans at most
`canvas width / zoom`, and a short part leaves the rest of its row empty instead of stretching.
That is why part-aligned lines are ragged, and why nothing has "its own zoom".

Zoom runs from the whole region in one line (the coarse end) to 0.1 s per line, roughly a frame
(the fine end). There are two factors, `px per second` and `px per line`; the interface calls the
first zoom and the second line height, but both change how much you see.

`Fit piece` puts the whole piece in the window and moves both factors: the time zoom so the
widest line fills the canvas, the line height so the stack fills the window. `z` is the other
intent, detail: it zooms the selection onto one line and leaves the line height alone. A DAW
keeps those on separate commands; the prototype keeps two buttons.

## The visual matrix

`Look` and `line numbers` cross in the top bar, which gives six paint treatments of the same
data. **Blocks is the default**; the other two stay selectable as settings. No treatment draws a
rule at a line start or at a part change: the colour change is the boundary.

| Look | What it paints |
|---|---|
| Wash | a tint of the part colour behind the waveform, with a small colour chip and the part name at the top of each band |
| Blocks | pure black, saturated blocks inset a few pixels from each other with a relief edge: the parts read as beads strung on a rail |
| Ribbon | a saturated ribbon along the top of each part with its name, the waveform below it on black |

`line numbers` adds a narrow left gutter holding only the line index. It is **off by default**;
with it off, the waveform starts at the window edge. There are no per-line timecodes anywhere:
the top bar carries the playhead time.

`Theme` selects **System** (the default, follows the OS), **Light** or **Dark**, with a palette
built per theme so the waveform, the marks and the bands keep their contrast. Blocks paints on
the theme's surface: black in dark mode, white in light. egui only ships two stock styles
(`Visuals::dark` and `Visuals::light`), and its light slider is faint on a custom panel, so the
zoom and line-height sliders are restyled with the palette's colours.

`Part colours` is independent of the theme and of `Look`. Four sets to compare, on a demo form
that now runs `Intro · A · A · B · A · C · A' · D · A · Outro` plus an `Ignored` zone:

| Set | Idea |
|---|---|
| Sorbet | pastels with more hue: mint, rose, lemon (the default) |
| Muted | pastels that stay distinguishable at small sizes |
| Mineral | pastels turned to stone: sage, khaki, slate, mauve |
| Signal | saturated, for small screens and colour-blind readers |

The orange of the first build is gone from every set: on a waveform it reads as a warning, not as
a musical part. In every set, `Intro` and `Outro` are neutral greys a step behind the musical
hues, and `Ignored` is further back still: its block is drawn dimmer and its waveform sits under
a veil of the surface colour, because a part that does not count should not compete for the eye.

## The workspace arrangements

Issue 09 asks what wins the height, and where the commands live. The `WORKSPACE` row of the top
bar switches between three arrangements, each with the same canvas, the same session and the same
file. `tab` cycles them.

| Arrangement | What it does |
|---|---|
| One canvas | The waveform stack keeps the window. The other tracks become rows **inside each line**: a chord row above the waveform, a marks lane and a spectrum strip below it. The structure stays where ticket 08 put it, inside the block. |
| Track strips | The video-editor shape: Structure, Chords, Waveform, Marks and Spectrum as strips stacked **above one line**, each named in a header column on the left. The wheel pans the window horizontally, `ctrl+wheel` zooms it. |
| Ateliers | Marking and transcription are **modes**. Balisage is the canvas; Transcription shrinks the canvas to a resizable strip at the top, gives the height to a notes document, and puts a minibuffer at the bottom for commands. |

The switches behind it: `chords`, `marks lane`, `spectrum`, `headers` (all off by default except
in `Track strips`, which turns chords and the marks lane on). `spectrum` is out of v1 and is only
there to measure what it would cost in height. The generated chord grid and notes document are
demo content, like the parts and the marks.

`window` resizes the real window to the sizes the ticket judges: **1440×900**, **13" 1280×800**
and **13" dense 1024×640**. The multi-line waveform wants height, so the small preset is the
actual test.

The command surface is a palette (`:`, `ctrl+cmd+k`, or the button in the `WORKSPACE` row) filtered by typing,
with `↑↓` and `enter`. In the transcription atelier the same filter runs in the minibuffer at the
bottom of the window, and the field keeps the keyboard, so the single-letter shortcuts are dead
there until it is dismissed. That is a finding, not a bug: a command surface that is always a
text field and a canvas driven by single keys do not coexist.

Screenshots 24 to 30 cover the three arrangements, the tracks inside a line, and the two ateliers.

## Prototype variables

The bottom row of the top bar is the switchboard. Each line is a question with several answers,
so they can be compared without recompiling.

| Variable | Values | Default |
|---|---|---|
| Theme | System, GitHub dark, GitHub light, Catppuccin Mocha, Catppuccin Latte | System |
| Scroll | Instant, Smooth, Inertia | Inertia |
| Zoom link | Time only, Both, Both gentle | Time only |
| Playhead | Line, Triangle, Caret | Triangle |
| Marks | Halo, Notch, Dot | Dot |
| Selection/loop | Separate, Unified | Unified |
| Range look | Fill, Brackets, Rounded, Top bar | Brackets |

- **System** follows the desktop. The windowing backend does not always report the preference, so
  the prototype reads `gsettings` (`color-scheme`, then `gtk-theme`) as a fallback; on this
  machine it now resolves light, where it used to fall back to dark.
- **Scroll**: `Instant` moves by the wheel delta, `Smooth` eases toward a target, `Inertia` moves
  on the notch then glides on a velocity with friction, so a notch the other way reverses at
  once. The prototype reads the raw `MouseWheel` events rather than egui's smoothed delta, so
  `Instant` is instant and each model owns its own smoothing. When the piece already fits the
  window there is nothing to scroll; the top bar's third row carries a live readout
  (`scroll 120/480`, or `scroll · fits`), so it cannot go stale the way a one-off status message
  did. The three models are covered by headless tests that drive the real UI with synthetic wheel
  events.
- **Zoom link**: `Time only` leaves the line height alone, `Both` scales it with the time zoom,
  `Both gentle` scales it by the square root of the ratio (an invention of this prototype; no DAW
  does that). Ctrl+wheel keeps the row under the pointer where it is; the horizontal anchor is not
  possible without a horizontal pan, which the stacked-lines model does not have.
- **Playhead**: a line, a line with a downward triangle, or a chevron. The triangle and the line
  protrude half the gap between two blocks, so the marker reads as belonging to the canvas and
  not to the block; the line starts at the triangle's apex, never above it.
- **Marks**: a halo cut in the surface colour, a notch bitten out of the top edge, or a disc with
  a beveled hairline that starts under the disc (a bead on the line, not a line with a bead on
  top).
- **Selection/loop**: `Separate` keeps a blue selection and an amber loop range; `Unified` keeps
  one amber range, and `l` arms playback looping over it. Playing starts at the selection when
  the playhead is outside it.
- **Range look**: `Fill` and `Rounded` tint the range, `Brackets` draws only the two ends plus
  short caps, `Top bar` draws a thick band along the top of the rows. A selection can be as short
  as a pixel allows at the current zoom; the release threshold is 5 ms, so a frame is reachable
  once zoomed in.

The app now opens fitted (`Fit to screen`) on the first laid-out frame, so the opening view and
the button agree.

## The session across lines

- The playhead line is white and the whole row is highlighted; no triangle flag.
- Marks are drawn per line, clipped to it; a casing under the layer colour gives them relief so
  they read on a saturated block; a span crossing a line continues on the next.
- The selection and the loop are one shape across lines: an outline built from segments (top,
  bottom, ends, and at each line boundary only where one row covers and the other does not), so
  no diagonal appears when the band jumps from the right of one block to the left of the next.
  Handles appear only at the real boundaries. Dragging a boundary moves it. Bands and playhead stop at the block's vertical
  extent, and the waveform is clipped to the coloured blocks.
- The minimap on the right is a fixed 52 px (a setting later, not a drag handle): whole
  part-colour bands, a muted waveform silhouette, the loop, the selection and the playhead. The
  white thumb is the window on screen, full width, no margin. It behaves like a scrollbar: a
  click beside the thumb pages, dragging the thumb scrolls. It no longer seeks.
- **Isolate** (`i`) narrows the view to the selection or loop: the rest of the piece is treated
  as if it did not exist, marks included. `i` again brings it back.

## Editing marks

The active layer is the one whose name is highlighted in the top bar; click another name to
switch. New marks land there.

- `m` places a mark at the playhead, `alt`+click places one under the pointer, `[` and `]` step
  to the previous or next mark of the active layer.
- A press is tested at the press origin, not where the pointer ended up once the drag threshold
  is crossed, so grabbing a mark or an edge does not turn into a new selection.
- Clicking the empty part of a row goes to the start of that line, as in a text editor.
- Clicking a mark selects it (a ring around its triangle, its time and layer in the top bar);
  dragging it moves it; `delete` removes it.
- A mark wins over the waveform under the pointer: pressing it never starts a selection. The
  loop and selection edges keep priority over the plain waveform.
- `ctrl+z` undoes, `ctrl+shift+z` or `ctrl+y` redoes. Only the marks can be undone in this
  prototype; the undo step of a drag opens on the first real move, not on the press.

## Keys

`tab` next workspace arrangement, `alt`+`tab` ateliers, `:` or `ctrl+cmd+k` the command palette,
`space` play/pause (fake clock), `s` stop, `←/→` seek 1 s (shift: 5 s), `↑/↓` same column on the
previous/next line, `home/end` start/end of the line (ctrl: of the piece), `n/p` next/previous
part change, `drag` select (left button only), `double click` select the part under the pointer,
`l` loop the selection (with none, arm the loop), `[`/`]` set the loop start/end, `c` clear the
loop, `z` zoom the selection or loop to one line, `i` isolate, `f` fit to screen, `m` add a mark,
`1 2` line break, `h` help. `ctrl+wheel` or pinch zooms, `wheel` scrolls, `alt+wheel` changes
the line height.

## Findings

The verdict belongs to the author and lives in the issue. What the prototype makes visible:

- Part-aligned lines are the only ones where the colour bands read as *form* at low zoom; the
  continuous grid puts the same boundaries at a different x on every line.
- The ragged widths that come with one global zoom are worth it: a 5 s intro occupying 5 s of
  screen is honest, while stretching it to the full width would silently change the zoom per
  line and make the x axis unreadable from one row to the next.
- A saturated block reads the structure at a glance, but the waveform on top of it has to go
  dark; the wash keeps the waveform legible but the parts are weaker. That is the trade the
  matrix is there to judge, and Blocks wins it for the author.
- The wheel did not scroll the stack because the scroll offset was snapped to whole lines: a
  mouse notch is smaller than a line, so every notch floored back to the same position. The
  offset is continuous now.
- The waveform is a filled silhouette, two columns per pixel, one colour; drawing it as a
  two-tone set of vertical lines made the crests read as stripes. The rail uses the same idea,
  one row per pixel.
- A loop or a selection crossing a line is legible as one band only because the edges are drawn
  where they really are; a closed rectangle per line invents boundaries.
- Isolating a passage is cheap and behaves like narrowing in Emacs: marks stay, the scroll and
  the whole-piece rail shrink to the passage, and coming back restores the whole piece.
- Fit to screen with part-aligned lines needs the line height to adapt, otherwise the whole piece
  lands in a fifth of the window.

## What the arrangements show

- **Tracks and the multi-line canvas disagree about what a row is.** A strip above the canvas is
  one row for the whole window; a stacked line is one row per line. The strips arrangement has to
  give up the multi-line fit to stay aligned, and then it needs a horizontal offset the stacked
  model does not have. This is the cost the author's video-editor picture hides.
- **Inside a line, a track costs height on every line at once.** Four rows of tracks at 16–22 px
  each turn a 12-line fit into an 8-line fit: the piece no longer fits the window at the same
  line height. Switching `spectrum` on makes the point brutally, even capped at 40% of a line.
- **What a track needs in v1 is visibility and height, not mute and solo.** There is one audio
  stream; the waveform, the chords and the structure are views of it, not signals that can be
  silenced. Mute/solo would mean stems, which v1 does not have.
- **A command palette and a minibuffer are not the same surface.** The palette is an interruption
  over the canvas (good for a rare command); the minibuffer is a permanent line at the bottom
  (good for typing a chord or a note). Neither gives back the single-letter keys the canvas
  navigation wants while it holds the keyboard.
- **The chords want to be read where the music is.** In the one-canvas arrangement the chord row
  sits above each line and moves with the music; as a strip it is a second, independent axis to
  keep in sight. For repeated fine listening the row inside the line keeps the eye in one place.

## Layout

```
src/layout.rs   line breaking, time↔x mapping, timecode; pure functions with unit tests
src/model.rs    Part, Occurrence, Structure, Layer, Session (playhead, selection, loop, isolate)
src/peaks.rs    streaming peak pyramid (symphonia) or a synthetic signal
src/app.rs      egui window, interaction, painting, looks, scripted screenshots
src/app/workspace.rs  the three arrangements, track rows and strips, the command palette, the
                notes document, and the generated chords and notes
shots/          twenty-three screenshots on a real piece, produced by `--shots`
```

`--shots DIR` writes PPM files of thirty scripted states and exits. It is how the images in
`shots/` were made, not a feature:

```sh
cargo run --release -p waveform-prototype -- --shots /tmp/shots
```

Tests: `cargo test -p waveform-prototype` covers the line breakers (tiling, region anchors,
sliver handling, ragged widths), the mapping, the timecode, the three scroll models, the palette
filter, the chord grid's coverage and the order of the notes document. The
scroll tests run the real `frame` through `egui::Context::run_ui` with synthetic `MouseWheel`
events, which is the no-dependency way to drive an egui app headlessly; `egui_kittest` is the
heavier option when snapshots are wanted.
