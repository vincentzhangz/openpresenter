# OpenPresenter User Guide

This guide covers the core features, workflow, and operations for OpenPresenter — a live presentation application built in Rust for houses of worship, live production, and broadcast.

---

## 1. Interface Overview

OpenPresenter uses a dark, three-pane layout designed for live operation and distraction-free editing.

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ Top Bar: Search · Text · Theme · Show/Edit · Bible · Media · Looks ·        │
│          Capture · NDI · Audience · Fullscreen · Stage · ? · Settings      │
├───────────────┬─────────────────────────────────────────────┬───────────────┤
│ Left Rail     │ Center Workspace                            │ Right Dock    │
│               │                                             │               │
│ • Presentations│ • Edit: canvas, object toolbar, slide list │ • Edit tabs:  │
│ • Playlists   │ • Show: slide view, transition bar          │   Shape/Text/ │
│ • Library     │ • Timeline (transport + cue marks)          │   Build/Theme │
│ • Songs       │                                             │ • Show tabs:  │
│ • Bible       │                                             │   Show/Props/ │
│               │                                             │   Messages/   │
│               │                                             │   Timers/Audio│
│               │                                             │   /Triggers   │
└───────────────┴─────────────────────────────────────────────┴───────────────┘
```

- **Top bar** — search, the editor tabs (Text/Theme), the Show/Edit mode switch, the Bible shortcut, the media bin, the Looks matrix, capture, NDI, and the live-status cluster (Audience, Fullscreen, Stage, help, Settings). A status button is tinted while its screen is live.
- **Left rail** — tabs for **Presentations**, **Playlists**, **Library**, **Songs**, and **Bible**. The rail has its own search field.
- **Center** — in Edit mode: the canvas, the object toolbar under it, the slide list and the timeline. In Show mode: the slide view (Easy, Grid or Table), the transition bar and the timeline.
- **Right dock** — in Edit mode the inspector tabs (**Shape**, **Text**, **Build**, **Theme**); in Show mode the show panels (**Show**, **Props**, **Messages**, **Timers**, **Audio**, **Triggers**).
- **Preferences** opens in its own window from the top bar or <kbd>Cmd</kbd>+<kbd>,</kbd>.

---

## 2. Modes: Show vs. Edit

Switch modes with **Show** and **Edit** in the top bar.

### Show mode

- The slide view has three layouts: **Easy** (one wide row per slide), **Grid** (thumbnails, 2/3/4/6 columns) and **Table** (one line per slide).
- Click a slide to make it live. Right-click a slide for its context menu (duplicate, delete, group, colour, transition).
- The bottom bar sets the **global transition** (Cut, Fade 0.3/0.5/1.0 s) and the slide view.
- The timeline under the view runs the service clock and shows the slide cues as marks.

Keyboard navigation (the full table is in the [README](../README.md#operator-keyboard-shortcuts)):

| Key | Action |
| --- | --- |
| <kbd>Space</kbd> / <kbd>→</kbd> / <kbd>↓</kbd> / <kbd>PgDn</kbd> | Next slide |
| <kbd>←</kbd> / <kbd>↑</kbd> / <kbd>PgUp</kbd> | Previous slide |
| <kbd>Home</kbd> / <kbd>End</kbd> | First / last slide |
| <kbd>1</kbd> – <kbd>9</kbd> | Jump to a slide |
| <kbd>V</kbd> / <kbd>C</kbd> | Jump to the next Verse / Chorus group |
| <kbd>F1</kbd> – <kbd>F6</kbd> or <kbd>Cmd/Ctrl</kbd>+<kbd>1</kbd> – <kbd>6</kbd> | Clear All / Slide / Media / Props / Audio / Messages |
| <kbd>B</kbd> | Toggle blackout |
| <kbd>?</kbd> | Shortcuts overlay |

### Edit mode

- The canvas shows the selected slide. Click an object to select it, drag to move it, and drag the corner handles to resize it.
- The **object toolbar** under the canvas inserts text, media, shapes, a web object, a stage message, a timecode, a timer, a playback marker, a screen preview or a chord chart. The live kinds (web page, timecode, timer, stage message, marker, preview, chord chart) are still text stand-ins in the current build — see [Known limitations](#10-known-limitations).
- The **slide list** under the toolbar reorders and duplicates slides; the timeline sits below it.
- The inspector works on the selected object (or the first text object when nothing is selected).

---

## 3. Slide & Object Editing

### Shape tab (object geometry and layers)

- **+ Text**, **+ Rect**, **+ Ellipse**, **+ Line** add objects to the slide.
- The layer list shows every object on the slide:
  - **Eye** shows or hides the object on the output.
  - **Lock** protects it from canvas moves.
  - **Up/Down** change the draw order; **Delete** removes it.
- The selected object's position, size, opacity and shape styling (fill, stroke, corner radius) are edited here.
- Alignment and reordering are also in the **Arrange** menu.

### Text tab

- Type the slide's text, set the font family, weight, size, colour and alignment.
- Toggle bold, italic, underline and strikethrough, upper/lower/title case, small caps, and the four text effects (shadow, outline, glow, stroke).
- **Copy Style** / **Paste Style** move a complete look between objects and slides.
- The text is drawn where the object sits; the object box is the frame the handles resize.

### Build tab

- **Content type** — Text, Image or Video. Changing it converts the slide's objects to match; an image or video slide's file picker is on the Text tab.
- **Background** — the six solid background swatches.
- **Transition** — per-slide transition and duration.
- **Group label** — the jump group used by <kbd>V</kbd>/<kbd>C</kbd>, with a picker for the saved groups.
- **Notes** — speaker notes for the stage monitor.

The slide's own **label** is set from the Groups panel, and a slide's **cues** are edited in the Cue Inspector (Slide menu).

### Theme tab

- Save the current slide's style as a theme, apply a saved theme to the slide, rename or delete themes, and export/import them.

---

## 4. Presentations, Playlists & Library

### Presentations

- **New Presentation** creates a document in the Presentations rail.
- **Import .opp** opens an OpenPresenter Package with its bundled media; **Export .opp** packages the open presentation and reports any media it could not include.
- The rail's context menu renames, duplicates and deletes presentations.

### Playlists

- The **Playlists** tab holds service rundowns. Add presentations, songs and media items in order and reorder them.
- An item plays what it says: a media item plays its file, a copy keeps its own name.

### Library

- The **Library** tab holds standalone assets (images, videos) that can be sent to a slide or a playlist.

---

## 5. Songs & Lyrics

- Search the song library in the **Songs** tab; the search covers the whole library.
- Each song is made of verses with a kind (Verse, Chorus, Bridge, …).
- **Send to Presentation** compiles the song into an editable presentation.
- **Import OpenLyrics** / **Export OpenLyrics** read and write the standard church lyric XML format.
- Saving a song writes its metadata and its verses together.

---

## 6. Scripture & Bible

- The **Bible** tab searches installed translations by book, chapter and verse.
- Select verses and send them to the live output or add them to the current presentation as slides.
- A verse sent to a presentation is written as one document, so a failed slide write cannot leave an empty entry behind.

---

## 7. Screens, Looks & Stage

### Audience and stage

- **Audience** opens the projector window; **Fullscreen** puts it on the selected display.
- **Stage** opens the stage monitor — its own window on the speaker's screen when one is assigned, or the in-app stage view. It carries the live slide, the next slide, the notes, the clock, the countdown and the elapsed timer, plus prev/next/black controls.

### Looks matrix

**Looks** opens the Looks & Screens matrix:

- Create and save named looks (for example *Worship*, *Sermon*, *Livestream*).
- Choose which layers each screen shows — slide, media, props, messages and mask can be suppressed per screen.
- Give a screen its own theme. The theme is applied when the screen is composed; the slide itself is not changed.
- A mirror output reads its source's frame, so a confidence monitor shows exactly what the projector shows.

### Screen configuration

**Preferences → Screens** manages the outputs (up to eight):

- Add **Window** outputs for projectors and monitors, or **NDI** outputs for the network.
- Choose each output's resolution (720p/1080p or the global setting), content route (Live Slide, Stage, Blank or Mirror) and placement (display and offset).
- Toggle an output active. Active window outputs get their own OS window; an output that is off has no window.
- The audience and stage screens are built in and cannot be removed.

---

## 8. Capture & NDI

- **Capture** starts and stops an H.264 recording of the audience screen. The button reads **Stop** while recording and **Finishing…** while the file is finalised.
- A take carries **the sound of the show**. Every source the app plays — a clip's soundtrack, the audio dock, a media cue — is mixed on one audio bus, and the take's AAC track is that mix. **Capture Settings…** turns it off per preset with **Record Sound**, for a picture-only take.
- **NDI** starts and stops the broadcast. The button turns green (**NDI LIVE**) while a sender is running. The broadcast carries the same sound as the take, so a receiver hears the room.
- **Preferences → Network** sets the NDI source name and frame rate (30 or 60 fps, 60 by default).

---

## 9. Remote Control, Triggers & Macros

- **Preferences → Network** enables the HTTP and OSC listeners and sets their ports. Both are **off by default**; enable them only on a trusted network.
- The **Triggers** panel in the Show dock lists the served HTTP routes and OSC addresses, so a controller can be configured from the app's own list.
- Listeners report a port that is already taken instead of claiming to run.
- Macros are built in the Triggers panel (steps, delays, optional loop) and are saved with the settings.
- The complete route and address reference is in [API & Remote Control](api_and_control.md).

---

## 10. Preferences

Preferences is a window of its own with these pages:

| Page | What it holds |
| --- | --- |
| General | Startup workspace, default presentation settings |
| Audio | Master volume |
| Devices | Audio devices |
| Groups & Labels | Saved jump groups and slide labels |
| Import | Import defaults |
| Inputs | MIDI input mapping |
| Network | NDI frame rate and source name, HTTP/OSC listeners |
| Screens | Outputs, resolutions, routes and placement |
| Updates | Update checks |
| Media | Media handling defaults |
| Slide Labels | The label vocabulary |
| Transitions | Global transition and duration |
| Advanced | Reduce motion, slide grid columns, reset settings |

---

## 11. Known Limitations

- The web object, timecode, countdown timer, stage message, playback marker, screen preview and chord chart insert **text stand-ins**: the object is real and editable, but it does not run live yet.
- One presentation is open in the editor at a time.

---

## 12. Keyboard Shortcuts

The complete operator table is in the [README](../README.md#operator-keyboard-shortcuts). Press <kbd>?</kbd> in the app for the same list.
