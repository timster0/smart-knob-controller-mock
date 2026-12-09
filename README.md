# Smart Knob Controller (mock)

Desktop UI mock for the Smart Knob prototype: **Tauri 2 + Svelte 5** frontend, Rust backend
with a simulated knob, profiles persisted with **Diesel + SQLite**.

## Run

```sh
npm install
npm run tauri dev      # dev window with hot reload
npm run tauri build    # installer in src-tauri/target/release/bundle
```

Backend tests: `cd src-tauri && cargo test`. Frontend typecheck: `npm run check`.

## Using the mock

- **Profiles** (left): click one to activate it; click the active one again to release the knob.
  Hover a profile to rename or delete it; `+` adds one of the available kinds.
- **Knob** (right): scroll, drag the bezel or use the arrow keys to "turn" it. Ticks show the lock
  points the host sent; the motor snaps to the nearest one once you let go, and the outermost points act as end stops.
- **Simulator** bar (bottom): pull the USB cable (heartbeat stops → *Not Connected* overlay,
  no profile active), change the value from the PC side (motor follows), and read the raw protocol values.
  When the knob comes back, the last chosen profile is restored.

## Architecture

```
src-tauri/src
├── protocol.rs      DeviceMessage (position, target, heartbeat) / HostMessage (expected position, lock points, profile updated)
├── device/          DeviceLink trait + MockDevice (motor/detent physics, heartbeat, plug/unplug)
├── profiles/        Profile trait; RangeProfile (volume, brightness) and DiscreteProfile (switch, mode select)
├── controller.rs    connection watchdog, active profile, knob ↔ profile mapping, UI snapshot
├── db.rs, schema.rs Diesel/SQLite: profiles (+ last value), settings (last active profile)
├── commands.rs      Tauri commands (incl. mock_* simulator commands)
└── lib.rs           wiring + host loop that emits `knob://state` snapshots (~60 Hz max)
src/                 Svelte UI (ProfileList, KnobStage, KnobDisplay, Simulator)
```

Things this mock deliberately leaves open:

- **Transport:** a real UART/USB link just implements `DeviceLink` and feeds `DeviceMessage`s into the same channel.
- **Where the display is rendered:** profiles produce a `DisplayModel` (value, unit, caption, gauge style,
  accent). The UI renders it today. It could also be sent to the ESP so the knob renders it, or the PC could render it and stream the result.
- **New integrations:** implement `Profile` (or configure a `RangeProfile`/`DiscreteProfile`), add a
  `ProfileKind` variant. The actual OS calls (setting the system volume etc.) belong where the
  controller currently only persists the new value.

The database lives in the app data dir (`%APPDATA%\dev.smartknob.controller-mock\smart-knob.sqlite` on Windows).
