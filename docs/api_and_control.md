# OpenPresenter API & Remote Control Reference

OpenPresenter features built-in HTTP and OSC (Open Sound Control) trigger listeners, allowing integration with Stream Deck, Companion, QLab, broadcast automation systems, and hardware switchers.

Both listeners are **off by default**. They accept unauthenticated control commands on every interface, so enable them only on a trusted network — from **Settings → Network**, or with `http_enabled` / `osc_enabled` under `[triggers]` in `config.toml`. A listener that cannot bind its port is reported in the panel instead of being shown as running.

---

## 1. HTTP REST API

The HTTP listener runs on port `9090` by default (configurable under `[triggers] http_port`).

### Endpoints

Every route is served under its long `/api/…` name and under the short names a hand-written controller usually uses. The triggers panel lists the same routes.

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/api/status` | Health & status check |
| `POST` | `/api/slides/next` | Advance to the next slide |
| `POST` | `/api/slides/prev` | Step back to the previous slide |
| `POST` | `/api/slides/goto/{index}` | Jump to a slide by 0-indexed number |
| `POST` | `/api/black/{on}` | Black screen on/off (`true`/`1`/`on` to enable) |
| `POST` | `/api/clear` | Clear the output |
| `POST` | `/api/timer/start` | Start the stage / countdown timer |
| `POST` | `/api/timer/stop` | Stop the stage / countdown timer |
| `POST` | `/api/timer/reset` | Reset the timer |

Aliases:

| Method | Endpoint | Same as |
| :--- | :--- | :--- |
| `POST` | `/action/next` | `/api/slides/next` |
| `POST` | `/action/prev` | `/api/slides/prev` |
| `POST` | `/action/slide/{index}` | `/api/slides/goto/{index}` |
| `POST` | `/action/black/{on}` | `/api/black/{on}` |
| `POST` | `/action/clear` | `/api/clear` |
| `POST` | `/next` | `/api/slides/next` |
| `POST` | `/prev` | `/api/slides/prev` |
| `POST` | `/slide/{index}` | `/api/slides/goto/{index}` |

Example:

```bash
curl -X POST http://localhost:9090/action/next
curl -X POST http://localhost:9090/slide/3
curl -X POST http://localhost:9090/action/black/true
```

A test drives every route in `src/triggers/http.rs::ROUTES`, so a route that is listed is a route that works.

---

## 2. OSC (Open Sound Control) Protocol

The OSC listener binds UDP port `9000` by default (configurable under `[triggers] osc_port`).

### Address Map

| OSC Address | Arguments | Behavior |
| :--- | :--- | :--- |
| `/slide/next` | None | Advance to the next slide |
| `/slide/prev` | None | Return to the previous slide |
| `/slide/goto` | `int32` index | Jump to a slide |
| `/black` | `bool` or `int32` | Enable (`true` / `1`) or disable (`false` / `0`) black screen |
| `/clear` | None | Clear the output |
| `/timer/start` | None | Start the stage timer |
| `/timer/stop` | None | Stop the stage timer |
| `/timer/reset` | None | Reset the stage timer |

Bundles are accepted, and every message in them is dispatched in order. A test drives every address in `src/triggers/osc.rs::ADDRESSES`.

---

## 3. Slide Cues & Automation Macros

### Slide Cues

Each slide can carry one or more cues, built in the inspector's cue panel:

- **Triggered automatically** when that slide goes live.
- **Delay** in milliseconds before the action fires.
- A cue belongs to the slide it was queued from: a delayed cue is dropped when the operator moves on, so a "Clear All" cannot blank the output in the middle of another slide.
- **Actions**: `NextSlide`, `PrevSlide`, `GotoSlide`, `BlackScreen`, `ClearOutput`, `ClearSlide`, `ClearMedia`, `ClearProps`, `ClearMessages`, `ClearAudio`, `TriggerProp`, `ApplyLook`, `ShowMessage`, `HideMessage`, `StartTimer`, `StopTimer`, `ResetTimer`.
- `TriggerProp`, `ApplyLook` and `ShowMessage` take an argument — the prop, look or message name — edited in the cue panel's argument field.

### Macros

- A named sequence of **steps**, each carrying a delay in milliseconds and an action.
- Optional **looping**, for automated pre-service countdowns or announcements.
- The running macro belongs to the `MacroManager`, so the panel and the buttons agree about which macro is running.
- Macros are saved with the rest of the settings under `[triggers] macros`, so they survive a restart.
