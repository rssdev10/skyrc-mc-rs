# MC5000 Charger Controller

A desktop app (GUI), a command-line tool and a Rust library for controlling the SkyRC MC5000
4-slot battery charger over Bluetooth Low Energy, on **Windows, macOS and Linux**.

This project results from reverse‑engineering the SkyRC Android application's BLE protocol, with assistance from AI.

## At a glance

- **Ready-to-run downloads, no Rust needed.** Every [release](https://github.com/rssdev10/skyrc-mc-rs/releases/latest)
  has prebuilt GUI and CLI binaries for Windows (x86-64), macOS (Apple Silicon and Intel, also as
  a `.dmg`) and Linux (x86-64). Unzip and run. Building from source is optional.
- **Full charger control, not only monitoring.** Start and stop any slot in every mode
  (Charge, Storage, Discharge, Cycle, Refresh, Break-in) for all ten chemistries the charger
  supports: Li-Ion, Li-Ion HV, LiFePO4, LTO, Na-Ion, NiMH, NiCd, eneloop, NiZn and RAM. The
  charger confirms every start and stop, and the app shows only what the charger reports.
- **Safety checks.** The Configure dialog refuses a chemistry that the cell's resting voltage
  rules out, and refuses modes the chemistry does not support. Auto and Smart charging never pick
  a profile that could overcharge a cell.
- **Auto and Smart charging.** Detect each cell's chemistry; Smart also measures internal
  resistance and picks the current from it, flagging worn cells.
- **Live readings and data.** Per slot: voltage, current, capacity, internal resistance, elapsed
  time, phase and the charger's error messages; a live voltage/current graph that fills gaps
  from the charger's own history; recorded data exported to CSV (per-second or every sample).
  The status frame's temperature field is decoded and shown when the charger reports one (the
  units tested so far report 0).
- **Stock firmware.** Works with the charger's unmodified firmware; tested on firmware 1.82 and
  1.83. No firmware update or change is needed or made.
- **Scriptable.** The `charger-cli` tool and the GUI's headless mode run from scripts; the
  [`skyrc-mc5000`](https://crates.io/crates/skyrc-mc5000) library on crates.io lets you build
  your own tools.

Names: the repository is `skyrc-mc-rs`; the GUI is `charger-controller` (`MC5000 Charger
Controller.app` on macOS); the CLI is `charger-cli`; the library is `skyrc-mc5000`.

## Download

Get the latest release from the
[Releases page](https://github.com/rssdev10/skyrc-mc-rs/releases/latest):

| System | GUI | CLI |
|--------|-----|-----|
| Windows 10/11, x86-64 | `skyrc-mc5000-charger-controller-windows-x86_64.zip` | `skyrc-mc5000-charger-cli-windows-x86_64.zip` |
| macOS, Apple Silicon | `skyrc-mc5000-charger-controller-macos-arm64.dmg` (or `.zip`) | `skyrc-mc5000-charger-cli-macos-arm64.zip` |
| macOS, Intel | `skyrc-mc5000-charger-controller-macos-x86_64.dmg` (or `.zip`) | `skyrc-mc5000-charger-cli-macos-x86_64.zip` |
| Linux, x86-64 | `skyrc-mc5000-charger-controller-linux-x86_64.zip` | `skyrc-mc5000-charger-cli-linux-x86_64.zip` |

Open the `.dmg` and drag the app onto the Applications folder next to it; the macOS zips hold
the same `MC5000 Charger Controller.app`. Releases up to v0.3.1 named it `MC5000Charger.app`
(delete that copy after upgrading; settings are kept) and have a single `MC5000Charger.dmg`, an
Intel build: on Apple Silicon use the `-arm64.zip` from those releases.

Each file has a `.sha256` checksum next to it. The computer needs Bluetooth LE. The macOS builds
are not signed; see `README-unsigned.txt` in the release. Close the official SkyRC app on your
phone first: the charger accepts one connection at a time.

## Known issues

See [GitHub issues](https://github.com/rssdev10/skyrc-mc-rs/issues).


## Project Structure

This workspace consists of three crates:

### 1. `skyrc-mc5000` - Protocol Library
Core library implementing the MC5000 Bluetooth communication protocol, published on crates.io
on its own version line (see [skyrc-mc5000/README.md](skyrc-mc5000/README.md) and its
[CHANGELOG](skyrc-mc5000/CHANGELOG.md)).

```toml
# Use as a dependency
[dependencies]
skyrc-mc5000 = "0.1"
```

Its `ble` feature (default) brings Bluetooth LE; `default-features = false` builds the frames,
`Session` and charging rules without a Bluetooth stack.

The apps in this workspace depend on it by path (`{ path = "../skyrc-mc5000", version = "0.1" }`),
so they always build against the library in the same commit.

**Features:**
- Bluetooth device scanning and connection
- Command encoding/decoding
- Status monitoring
- Charge configuration

### 2. `charger-controller` - GUI Application
Full-featured graphical interface for controlling the charger.

```bash
# Run the GUI
cargo run -p charger-controller
# or
./target/debug/charger-controller
```

**Features:**
- Real-time slot monitoring with a time-axis voltage/current graph (Roll/Infinite views). When
  the app connects to a program already running, or the link drops, it fills the gap from the
  charger's own voltage history (see [GUI_DESIGN.md](docs/GUI_DESIGN.md), "Graph")
- Visual configuration dialog
- Auto-charge mode with battery detection
- Data export to CSV

### 3. `charger-controller-cli` - Command Line Interface
Console application for scripting and headless operation.

```bash
# Run the CLI
cargo run -p charger-controller-cli -- --help
# or
./target/debug/charger-cli --help
```

**Commands:**
- `scan` - Scan for available devices
- `status [slot]` - Get status of slots
- `charge <slot> [options]` - Start charging
- `discharge <slot> [options]` - Start discharging
- `stop [slot]` - Stop charging/discharging (all slots if no slot given)
- `cycle <slot> [options]` - Charge/discharge cycles for capacity testing
- `refresh <slot> [options]` - Deep cycle restoration (NiMH/NiCd)
- `break-in <slot> [options]` - Conditioning cycles for new batteries
- `auto [slot]` - Detect chemistry and charge at a fixed 500 mA
- `smart [slot]` - Detect chemistry, measure internal resistance, charge at a current chosen from it
- `info` - Charger model, firmware/hardware versions, settings and slots (read only)
- `monitor` - Continuous slot monitoring
- `debug` - Debug BLE communication and view raw notifications

## Battery Support

| Chemistry | Target Voltage | Cutoff Voltage |
|-----------|----------------|----------------|
| Li-Ion    | 4.20V          | 3.20V          |
| Li-Ion HV | 4.35V          | 3.40V          |
| LiFePO4   | 3.65V          | 2.90V          |
| NiMH      | 1.65V          | 0.90V          |
| NiCd      | 1.65V          | 0.90V          |
| eneloop   | 1.65V          | 0.90V          |
| NiZn      | 1.90V          | 1.10V          |
| RAM       | 1.65V          | 0.90V          |
| LTO       | 2.85V          | 1.80V          |
| Na-Ion    | 4.00V          | 2.00V          |

## Operation Modes

- **Charge** (0x00) - Standard charging
- **Storage** (0x01) - Charge/discharge to storage voltage
- **Discharge** (0x02) - Discharge battery
- **Cycle** (0x03) - Charge-discharge cycle for capacity testing
- **Refresh** (0x04) - Deep cycle for NiMH/NiCd
- **BreakIn** (0x05) - New battery conditioning

## Quick Start

### Building

```bash
# Build all crates
cargo build

# Build specific crate
cargo build -p skyrc-mc5000
cargo build -p charger-controller
cargo build -p charger-controller-cli
```

### Running the GUI

```bash
cargo run -p charger-controller
```

### CLI Examples

```bash
# Scan for devices
charger-cli scan

# Charger model, firmware/hardware versions, settings and slots (read only)
charger-cli info

# Get all slot status
charger-cli status

# Get status of slot 2
charger-cli status 2

# Charge slot 3 with Li-Ion at 2000mA
charger-cli charge 3 --chemistry liion --current 2000

# Charge slot 1 with NiMH at 1000mA
charger-cli charge 1 --chemistry nimh --current 1000

# Discharge slot 2 with Li-Ion at 500mA
charger-cli discharge 2 --chemistry liion --current 500

# Run cycle mode on slot 4 (Li-Ion)
charger-cli cycle 4 --chemistry liion --current 2000

# Run refresh mode on slot 3 (NiMH)
charger-cli refresh 3 --chemistry nimh --current 400 --discharge-current 250

# Break-in new NiMH batteries in slot 1
charger-cli break-in 1 --chemistry nimh --current 300

# Detect each cell's chemistry and charge all idle slots at a fixed 500 mA
charger-cli auto

# The same for slot 2 only
charger-cli auto 2

# Measure each cell's internal resistance first, then charge at a current chosen from it
charger-cli smart

# Stop slot 2
charger-cli stop 2

# Stop all slots
charger-cli stop

# Continuous monitoring
charger-cli monitor
```

## Auto-Charge Feature

Unattended charging comes in two flavours, the same in the CLI and the GUI (rules in
`skyrc-mc5000/src/charging.rs`). Both detect the chemistry from the resting voltage:
Li-Ion at 2.7 V or more, NiMH below 1.5 V. Other voltages fit several chemistries and are
skipped (configure those slots manually); Li-Ion HV is never chosen.

- **Auto** charges every detected cell at a fixed **500 mA**.
- **Smart** first charges briefly at a low probe current (NiMH 200 mA, Li-Ion 300 mA) until
  the charger reports the internal resistance, then charges at a current chosen from it:
  about 100 mV across the cell's resistance, at most 400 mA for NiMH, 1000 mA for Li-Ion
  (2000 mA for large cells below 25 mΩ). NiMH cells above 500 mΩ are charged gently at
  200 mA and flagged as worn; cells above 1000 mΩ (NiMH) or 300 mΩ (Li-Ion) are stopped.

```bash
charger-cli auto      # or the GUI's Auto (500mA) button
charger-cli smart     # or the GUI's SmartCharge button
```

## Documentation

- **[docs/PROTOCOL.md](docs/PROTOCOL.md)** - BLE protocol specification

## Development

### Dependencies

- Rust stable, edition 2021 (CI uses the latest stable toolchain)
- btleplug 0.13 (Bluetooth LE)
- iced 0.14 (GUI, function-based application API, `tokio` feature)
- clap 4 (CLI)
- tokio (async runtime)
- Linux builds need the system packages listed in `.github/workflows/tests.yml`
  (`libdbus-1-dev`, `libudev-dev`, X11/Wayland and font headers)

### Architecture

| Crate | Path | Responsibility |
|-------|------|----------------|
| `skyrc-mc5000` | `skyrc-mc5000/src/` | `session.rs`: `Session`, the one connection every front end uses (connect with retry, paced polling, frame reassembly, start/stop sequences). `transport.rs`: the `Transport` trait a session runs on, with the Bluetooth LE implementation and a placeholder for a future wired (serial) link that fails until that protocol is known; a new link implements `Transport` and calls `Session::open`. `bluetooth.rs`: BLE transport (scan, connect, write, notifications), packet builders, checksum, response parsers, `BatteryChemistry`, `OperationMode`, `ChargeConfig`. The only crate that knows the wire format. |
| `charger-controller` | `charger-controller/src/` | iced GUI. `app.rs` is the state machine (`ChargerApp`, `AppMessage`, `update`, `subscription`); `ui/` holds views; `slot.rs`, `data.rs`, `export.rs` hold slot state, sample logging and CSV export; `settings.rs`, `profiles.rs`, `slot_persist.rs` persist user data via `confy`; `i18n.rs` plus `locales/*.json` provide translations. `control.rs` is the text control channel used by headless mode (see below). |
| `charger-controller-cli` | `charger-controller-cli/src/main.rs` | `charger-cli` binary (clap). One async function per subcommand, all through `Session`. |

Rules that follow from this split:

- Wire-format knowledge (command bytes, offsets, scaling, checksums, chemistry and mode bytes) lives
  only in `skyrc-mc5000`. The GUI and CLI use its builders and parsers and never hand-assemble
  packets.
- All charger I/O goes through `skyrc_mc5000::Session`: status (`read_status`,
  `start_polling`, `subscribe`), starting slots (`start_slots`) and stopping them (`stop_slots`).
  Do not open a second connection path or write to the peripheral directly.
- Reuse the existing enums and helpers (`BatteryChemistry`, `OperationMode`, `ChargeConfig`
  builders) instead of duplicating logic.
- Keep the public API of `skyrc-mc5000` stable unless a breaking change is intended.

### Concurrency model

- **`Session`** (protocol crate, tokio) owns the BLE link and two background tasks: a reader that
  reassembles notifications into checksum-validated frames and broadcasts them, and an optional
  poller. Every write passes one async lock that keeps writes at least 120 ms apart (the charger
  drops requests sent closer together and never pushes status on its own); multi-step command
  sequences hold the lock throughout, so polling never interleaves with a start/stop sequence.
  `Session` is `Clone`; clones share the connection. Every write times out after 1 s; two
  timeouts in a row, or 10 s without a reply while polling, mark the link lost (reported once
  as `SessionEvent::Disconnected`), after which writes fail at once. Front ends then connect a
  new session: the GUI reconnects automatically, as does `charger-cli monitor`.
- **GUI**: iced runs `update()` and `view()` on the UI thread and never waits for the charger.
  Connect and every command run as `Task::perform` futures and report back as
  `AppMessage::Connected` / `AppMessage::CommandFinished`. Decoded statuses arrive through
  `ChargerApp::subscription()` as `AppMessage::StatusReceived`. The 1 s `Tick` only refreshes
  time-based UI; it sends nothing to the charger.
- **CLI**: one tokio runtime; each command connects a `Session`, uses it and disconnects. `monitor`
  runs the session's poller; Ctrl-C is signalled through an `AtomicBool`.

### Documentation map

- `docs/PROTOCOL.md` – authoritative BLE protocol reference. Update it together with any change to
  packet encoding or decoding.
- `docs/MODES.md` – default settings per chemistry and mode, recorded from the charger's own menu.
- `docs/GUI_DESIGN.md` – GUI architecture, messages and layout. Update it whenever the GUI changes.
- `packaging/README.md` – release packaging layout.
- When README or docs show CLI usage, the argument names must match `charger-controller-cli`
  exactly.

### Testing and linting

```bash
cargo build --workspace
cargo test --workspace                                        # unit tests
cargo clippy --workspace --all-targets -- -D warnings         # lint (must be warning-free)
```

- Unit tests live next to the code in each crate (`#[cfg(test)] mod tests`). GUI state-machine
  tests are in `charger-controller/src/app.rs`.
- Tests must not need a Bluetooth adapter or a charger: CI runs on a headless Linux runner. Build
  packets and feed recorded or synthetic byte arrays to the parsers instead.
- Hardware checks run against a real MC5000: the CLI (`charger-cli status`, `charger-cli monitor`,
  `charger-cli debug`) or the GUI in headless mode (below).

### Headless mode: driving the GUI from scripts and agents

`charger-controller -H` runs the real GUI app with an invisible window and reads commands from
stdin; `--control` does the same with the window visible. Each command produces the same
`AppMessage`s a user's clicks do (for example `start` opens the Configure dialog, fills it in and
presses Confirm), so the GUI's own state machine, tasks and BLE session are what get tested.
Feedback is one JSON object per line on stdout: `state` snapshots, `event`s (`connected`,
`connect_failed`, `connection_lost`, `command_finished`, `scanned`, `history`, `quit_waiting`,
`stop_not_delivered`), `ack`s and `error`s. A failed `wait-until` makes the process exit with
status 1. Slot states follow the charger's own status, so waits confirm what the charger did:
`wait-until slot <n> running` after a start, `wait-until slot <n> idle` (or `all idle`) after a
stop, and `wait-until settled` once every start and stop has been confirmed. `quit` waits for
commands still on their way to the charger. The `start`, `stop` and `auto` subcommands use these
waits instead of fixed delays.

```bash
charger-controller -H status          # connect, print one state snapshot, quit
charger-controller -H monitor -i 2    # state snapshot every 2 s
printf 'wait-until scanned 20\nconnect\nwait-until connected 70\nwait-until readings\nstate\nquit\n' \
  | charger-controller -H
```

The subcommands (`scan`, `status`, `monitor`, `start`, `stop`, `auto`) are ready-made scripts in
the same command language. Type `help` in a session for the full list
(`charger-controller/src/control.rs`).

### Diagnostics

```bash
MC5000_VERBOSE=1 cargo run -p charger-controller   # verbose logging
MC5000_DEBUG=1   cargo run -p charger-controller   # raw packet dumps (implies verbose)
```

The library itself never prints; it logs through the `log` crate. The apps map
`MC5000_VERBOSE` to the library's debug level and `MC5000_DEBUG` to its trace level (every
frame sent and received, as `TX frame` / `RX frame`). `RUST_LOG` works as usual, e.g.
`RUST_LOG=skyrc_mc5000=trace`.

The GUI keeps `settings.toml`, `profiles.toml` and `slot_configs.toml` in:

- macOS: `~/Library/Application Support/com.mc5000.charger/` (the app's bundle identifier)
- Linux: `~/.config/mc5000/`
- Windows: `%APPDATA%\mc5000\config\`

`charger-controller/src/config_store.rs` owns these paths. Older macOS builds used
`~/Library/Application Support/rs.mc5000/`; files there are moved on first launch.

### Continuous integration

- `.github/workflows/tests.yml` – build, test and clippy on every pull request and on pushes to `main`.
- `.github/workflows/release.yml` – release packaging (see below).

### Release Automation

- GitHub Actions workflow: `.github/workflows/release.yml`
- Manual pre-release build: run the `build and release` workflow with `workflow_dispatch`
- Release build: publishing a GitHub release triggers the same workflow and uploads assets to the release

Versions and tags:

- The apps share the workspace version and are released with `v*` tags (GitHub release,
  binaries). They are marked `publish = false`.
- The `skyrc-mc5000` library has its own version in `skyrc-mc5000/Cargo.toml` and is
  published to crates.io separately (`cargo publish -p skyrc-mc5000`), tagged
  `skyrc-mc5000-v<version>`. An app release does not require a library release, nor the
  reverse. CI checks the library's docs and package on every pull request.

Generated assets are separated into:

- `skyrc-mc5000` crate package
- `charger-cli` portable archives for Linux, Windows, and macOS
  (`skyrc-mc5000-charger-cli-<os>-<arch>.zip`)
- `charger-controller` portable archives for Linux and Windows
  (`skyrc-mc5000-charger-controller-<os>-<arch>.zip`)
- `MC5000 Charger Controller.app` zipped bundle (`skyrc-mc5000-charger-controller-macos-<arch>.zip`)
  and `skyrc-mc5000-charger-controller-macos-<arch>.dmg` for macOS

Each archive unpacks into a folder of its own name. Releases up to v0.3.1 used shorter names
(`charger-controller-ui-*`, `charger-cli-*`, `MC5000Charger*.dmg`).

Packaging metadata and auxiliary files live in `packaging/`, including the macOS bundling script at `packaging/macos/create_app_bundle.sh`.

## License

MIT
