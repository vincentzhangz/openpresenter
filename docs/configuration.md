# OpenPresenter Configuration & Preferences

OpenPresenter provides a global Preferences window (`Cmd+,` on macOS, `Ctrl+,` on Windows/Linux, or by clicking the **Gear icon** in the top navbar or bottom bar).

---

## 1. Preferences Window Overview

The Preferences window is organized into 13 tabs:

### General
- **Startup Workspace**: Open **Show (Live Presentation)** or **Edit (Slide Editor)** at launch.
- **Database & Library Storage**: The current SQLite database location (`library.db`), a picker for a custom path, and a button to reveal the database in Finder / Explorer.

### Audio
- **Master Volume**: The level the room hears. A clip's own volume is applied first and the master volume sits on top of it, so the whole service can be turned down without touching every clip.

### Devices
- The audio output device the app plays through.
- All playback shares one bus: a clip's soundtrack, the audio dock and a media cue are mixed together, and the recorder and the NDI broadcast carry that same mix.

### Groups & Labels
- **Groups**: The group chips the show uses (Verse, Chorus, Bridge, …) and the operator's own custom groups.
- **Slide Labels**: The default label offered to a new slide, and the labels the slide editor shows.

### Import
- Import settings for packages and song libraries.

### Inputs
- The capture inputs available to the app.

### Network
- **NDI Stream Settings**:
  - Global NDI source name broadcast on the local network (e.g. `OpenPresenter`).
  - Frame rate: **60 FPS** for smooth motion or **30 FPS** for lower bandwidth.
  - Whether the broadcast is allowed to run at all.
  - A broadcast carries the show's sound as well as its picture: every source is mixed on one audio bus, and the sender sends the mix with the video.
- **Remote Triggers & Automation**:
  - **HTTP REST API Port**: Default `9090`.
  - **OSC UDP Port**: Default `9000`.
  - **Both listeners are off by default.** They accept unauthenticated control commands on every interface, so enable them only on a trusted network. A listener that fails to bind (a port already in use) is reported in the panel instead of being shown as running.
  - The panel lists the routes and OSC addresses the server actually serves. The same lists are in [`api_and_control.md`](api_and_control.md).

### Screens
- **Detected Monitors**: The physical displays, with the primary marked.
- **Window Outputs**: A window on a projector or a confidence monitor. Each output carries its own resolution, its own placement (the display it sits on and its offset), and its own content route — `Live Slide`, `Stage Monitor`, `Blank`, or a `Mirror` of another output.
- **NDI Outputs**: A broadcast sender with its own stream name and resolution.
- **Active**: Toggling an output on opens its window or starts its sender; toggling it off closes them. Active outputs are saved with the rest of the settings and opened again at launch.
- **Looks & Screens Matrix**: Opens the full matrix modal, where each screen's look (media, slide, props, messages, mask) and its own theme are chosen.

### Updates
- **Channel**: `stable` or `beta`.

### Media
- Media-related preferences, including the image and video fit modes and the media bin's behaviour.

### Slide Labels
- The label a new slide starts with, and the labels offered in the slide editor.

### Transitions
- **Global Slide Transition**: The default motion used when a slide does not name one of its own:
  - **Cut**: Instant cut.
  - **Fade**: Smooth crossfade.
  - **Push Left / Push Right**: Directional push.
  - **Wipe Left / Wipe Right**: Directional wipe.
  - **Zoom**: Scale zoom.
- **Transition Duration**: Slider with real-time feedback.
- A slide can override the default with **Cut, Fade, Dissolve, Slide, Push, Zoom, Flip, Clock or Wipe** from the inspector's Transition row or the show's slide context menu.

### Advanced
- **Reduce Motion**: Draws slide changes without transitions, for high-performance or low-latency rigs.
- **Default Slide Grid Zoom**: Thumbnail column density (2 to 6 columns).
- **Configuration File Management**:
  - Direct path to `config.toml`.
  - Reveal the configuration file in Finder / Explorer.
  - **Reset to Defaults**: Restore every configuration option.
  - System architecture and version diagnostics.

---

## 2. Storage Locations & Config File

OpenPresenter initializes configuration and database files on first run in platform-standard directories:

| OS | Configuration Directory | Database File | Config File |
| :--- | :--- | :--- | :--- |
| **macOS** | `~/Library/Application Support/openpresenter/` | `library.db` | `config.toml` |
| **Windows** | `%APPDATA%\openpresenter\` | `library.db` | `config.toml` |
| **Linux** | `~/.config/openpresenter/` | `library.db` | `config.toml` |

The settings file is written atomically: the content goes to a temporary file that is renamed over `config.toml`, so an interrupted write cannot leave a truncated file behind.

---

## 3. Configuration File Specification (`config.toml`)

Every section is optional. A file that only sets the remote control up is completed with the defaults rather than thrown away.

```toml
# Where the library lives. Omitted, the platform directory above is used.
# db_path = "/path/to/library.db"

[general]
startup_mode = "show" # "show" or "edit"

[output]
# The resolution the audience screen and the recording are composed at.
width = 1920
height = 1080
# The display the audience window sits on, and its offset within it.
# display_index = 1
screen_x = 0.0
screen_y = 0.0
auto_fullscreen = false

[ndi]
source_name = "OpenPresenter"
enabled = true
frame_rate = 60 # 60 or 30

[audio]
master_volume = 100 # 0-100

[triggers]
http_port = 9090
osc_port = 9000
http_enabled = false # the listeners are off until the operator turns them on
osc_enabled = false
# The operator's macros. A macro is saved with the rest of the settings, so
# it is there the next morning.
# [[triggers.macros]]
# id = "…"
# name = "Countdown"
# looping = false
# [[triggers.macros.steps]]
# delay_ms = 0
# action = "NextSlide"

[transitions]
default_type = "fade" # "cut", "fade", "push_1", "wipe_0", "zoom", …
default_duration_ms = 500

[ui]
reduce_motion = false
default_grid_cols = 4

[slide_labels]
default_label = ""

[groups]
# The operator's own groups, in the order they were added.
# [[groups.custom]]
# name = "Verse"
# color = 16757575 # 0xRRGGBB

# The capture presets the operator built, and the one recordings are made
# with. A take records the show's sound unless the preset turns it off; the
# soundtrack is the same mix the room hears.
# [capture]
# active = "sunday"
# [[capture.presets]]
# id = "sunday"
# name = "Sunday Service"
# destination = ""
# file_name = "{date} {name}"
# fps = 30
# record_audio = true
# confirm_before_stopping = false
# codec = "H264"

# The outputs the operator set up: their destinations, routes, resolutions
# and placements. An empty list means the built-in set.
# [[outputs]]
# id = "projector"
# label = "Projector"
# output_type = "Window"
# content = "LiveSlide"
# width = 1920
# height = 1080
# active = true
# [outputs.placement]
# display_index = 1
# screen_x = 0.0
# screen_y = 0.0
```

The `outputs` list, the `triggers.macros` list, the `groups.custom` list and the `capture` presets are the parts the operator builds inside the app; the rest are preferences.

---

## 4. Keyboard Shortcuts & Dismissal

- **Open Preferences**: `Cmd+,` (macOS) / `Ctrl+,` (Windows/Linux) or click the Gear icon.
- **Close Preferences**: Press `Escape`, click the `×` button, or click anywhere on the dark backdrop outside the preferences card.
- **Save Changes**: Changes are validated and written immediately to `config.toml`, with a status notification.
