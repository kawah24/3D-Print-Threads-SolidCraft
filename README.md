# 3D Print Threads (XML)

<p align="center">
  <a href="https://github.com/kawah24/3D-Print-Threads-SolidCraft/releases/latest">
    <img src="https://img.shields.io/badge/Download-plugin%20ZIP-2ea44f?style=for-the-badge&logo=github&logoColor=white" alt="Download plugin ZIP">
  </a>
</p>

<p align="center">
  <a href="https://github.com/kawah24/3D-Print-Threads-SolidCraft/releases/latest">
    <img src="https://img.shields.io/github/v/release/kawah24/3D-Print-Threads-SolidCraft?style=flat-square&label=Latest%20release" alt="Latest release">
  </a>
  <a href="https://github.com/kawah24/3D-Print-Threads-SolidCraft/releases">
    <img src="https://img.shields.io/github/downloads/kawah24/3D-Print-Threads-SolidCraft/total?style=flat-square" alt="Downloads">
  </a>
</p>

<p align="center">
  <a href="https://ko-fi.com/rockhouse">
    <img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Buy me a coffee on Ko-fi">
  </a>
</p>

**3D Print Threads (XML)** is a SolidCraft plugin by [kawah24](https://github.com/kawah24) that makes **printable threads** from two custom thread tables in XML:

- `Custom Threads 3D 6-40mm.xml` (thread family **3D printing 6-40mm**)
- `Custom Threads 3D 40-100mm.xml` (thread family **3D printing 40-100mm**)

It can create new parts (**Threaded Rod**, **Hex or Round Nut**) and it can cut the same threads into **existing shafts and holes** you already modelled or imported (**Thread Existing Shaft**, **Thread Existing Hole**).

Every size from **M6 to M100** is available with the five pitches the XML files list (**1.0, 1.5, 2.0, 2.5, 3.0 mm**) and both clearance classes (**Clearance:0,2** = 0.2 mm, **Clearance:0,4** = 0.4 mm). The diameters used to build the geometry are read straight from the XML tables: 475 designations, 1,900 profiles.

![M10x1.5 hex nut made by the plugin](docs/nut-hex-m10x1_5.png)

| M10x1.5 threaded rod | M20x2.5 round nut |
|---|---|
| ![M10x1.5 threaded rod](docs/rod-m10x1_5.png) | ![M20x2.5 round nut](docs/nut-round-m20x2_5.png) |

| M10x1.5 on an existing Ø10 shaft | M10x1.5 in an existing ring's Ø9 hole | Partial thread (Start 5, Length 10) |
|---|---|---|
| ![M10x1.5 on an existing shaft](docs/shaft-m10x1_5.png) | ![M10x1.5 in an existing hole](docs/hole-m10x1_5.png) | ![Partial thread on a shaft](docs/shaft-partial.png) |
| ![M10x2.5 cut into a Ø10.0 hole, filled down to the minor diameter](docs/hole-fill-m10x2_5.png) | ![M10x2.5 threaded through a 5 mm 45° countersink to Ø20](docs/hole-chamfer-big.png) | ![M10x1.5 on a shaft standing on a hex base — the base top stays intact](docs/shaft-on-base.png) |
| ![M10x2.0 on a shaft standing on a hex base with the 45° chamfer at the thread ends — lead-in cone at the free top end, square foot on the base](docs/shaft-chamfer-on-base.png) | | |

## The thread family

- **Included angle:** 90° (45° flanks), as the XML `Angle` says.
- **Depth:** 0.375 × pitch (the flank meets the pitch line at 0.1875 × pitch on each side, so crest and root flats are equal).
- **Large end (external major / internal major):** `d ± clearance/2 − pitch/16` (external shrinks, internal grows).
- **Pitch diameter:** major − 0.1875 × pitch.
- **Minor diameter:** pitch diameter − 0.1875 × pitch.
- **Clearance:** applied diametrically, half on each flank side. A rod and nut made with the same designation, pitch and clearance class mate: the internal profile is the external profile shifted outward by the full clearance.
- **Tap drill:** the XML value (diameter − pitch), reported by the nut entry.

| Example | Class | Major | Pitch Ø | Minor |
|---|---|---:|---:|---:|
| M10x1.5 external | Clearance:0,2 | 9.80625 | 9.525 | 9.24375 |
| M10x1.5 internal | Clearance:0,2 | 10.00625 | 9.725 | 9.44375 |
| M10x1.5 external | Clearance:0,4 | 9.70625 | 9.425 | 9.14375 |
| M10x1.5 internal | Clearance:0,4 | 10.10625 | 9.825 | 9.54375 |

## Install

1. In SolidCraft open **Preferences › Plugins › Install plugin…**.
2. Pick `solidcraft-3d-print-threads.zip` and confirm.
3. The plugin adds a **3D Print Threads** button (dropdown: **Threaded Rod**, **Hex or Round Nut**, **Thread Existing Shaft**, **Thread Existing Hole**) to the Model tab's Plugins group and the Plugins menu.

![The 3D Print Threads dropdown menu in the Model tab](docs/ui-menu.png)

Requires SolidCraft 0.51.2 or newer. The plugin uses only `commands@0.1`, asks for no file, folder or network access, and has no permissions to approve.

## Use

### Threaded Rod

Creates a new body at the origin with the exact external-thread diameters.

| Setting | What it does |
|---|---|
| **Diameter** | Nominal size from M6 to M100 (whole millimetres). |
| **Pitch** | 1.0, 1.5, 2.0, 2.5 or 3.0 mm. |
| **Clearance class** | 0.2 mm (`Clearance:0,2`) or 0.4 mm (`Clearance:0,4`). |
| **Length** | Overall length along the axis (at least one pitch). |
| **45° chamfer at both ends** | Lead-in chamfer of half a pitch at each end (45°, deep enough to clear the first thread crests); turn off for square ends. |
| **Hand** | Right-hand (standard) or left-hand. |
| **Axis** | Z (upright, ready to print), X or Y, growing from the origin. |

### Hex or Round Nut

Creates a new nut body at the origin with the exact internal-thread diameters.

| Setting | What it does |
|---|---|
| **Diameter**, **Pitch**, **Clearance class** | As for the rod. Use the same clearance class on both parts. |
| **Shape** | Hex nut or round nut. |
| **Height** | Thickness along the axis (at least one pitch). |
| **Width across flats** | Hex only. Empty = automatic ISO 4032-style size for the diameter (16 mm for M10, 10 mm for M6, …); non-standard sizes interpolate and round. |
| **Outside diameter** | Round only. Empty = nominal diameter + 6 mm. |
| **45° chamfer at the thread mouth** | Countersink lead-in at both hole mouths, half a pitch (45°); turn off for square mouths. |
| **Hand**, **Axis** | As for the rod. |

### Thread Existing Shaft

Cuts an external thread into a round shaft you already have — any body in the design, at any position or orientation.

![The Thread Existing Shaft dialog](docs/ui-dialog-thread-existing-shaft.png)

| Setting | What it does |
|---|---|
| **Shaft face** | Click the shaft's round outer (cylindrical) face in the viewport. The thread axis, centre and the shaft's actual diameter are read from that face. |
| **Diameter**, **Pitch**, **Clearance class** | The thread to cut, as for the rod. The crest is the table's external major diameter: a Ø10 shaft with M10x1.5 is turned down to Ø9.80625 over the threaded span, then threaded, so it mates with a Clearance:0,2 hole with 0.1 mm on every flank and at the crest. |
| **Start** | Distance from the near end of the picked face to where the thread starts (default 0, the face's own end). |
| **Length** | Length of the threaded band; leave empty to thread the whole face. |
| **45° chamfer at the thread ends** | Chamfers the existing round edge where the threaded band reaches the end of the face — half a pitch, 45°. Off by default. An end that already has a chamfer cone is not chamfered again: the thread runs through that cone. Only a free (convex) end is chamfered — a shaft tip or an open hole mouth; where the material widens past the end (a shaft standing on a base, a blind hole's floor) the corner is concave and stays square, so nothing is cut into the base. The result reports `chamfered_ends: {low, high}`. |
| **Hand** | Right- or left-hand, about the face's own axis. |

The shaft must be a full cylindrical face between the thread's minor diameter and Ø (pitch diameter + 0.45 × pitch) — for M10x1.5 that is Ø 9.24 to Ø 10.20. A thicker shaft would leave no crest and is refused with the largest diameter it could take. Between the major diameter and that upper limit (Ø 9.81 to Ø 10.20 for M10x1.5) the blank is turned down to the table's major diameter over the threaded span first (`turn to major`), exactly like a real thread cut on a bar slightly oversize; a thinner shaft than the major diameter just gets a wider crest flat. The result reports `turned_to_diameter` (the diameter turned to, or null when the shaft was already at or below the major diameter).
The turn-down only touches the shaft's own surface: a base, plate or collar the shaft stands on keeps its face intact, and the thread starts right at the shaft foot — the groove is trimmed exactly to the threaded span, so nothing is cut past its ends either.

If the shaft was **chamfered before threading** (a chamfer cone joins the face at either end), the thread runs **through the chamfer** automatically: the threaded band is stretched over the cone, so the groove is cut into the chamfer the way a real thread ends. The cone's axial length is added at the end(s) the thread reaches; a `Start` or `Length` that stops inside the face is left as set. The result reports `chamfer_extension: {low, high}` and `thread_start` (negative when the low end was extended).

### Thread Existing Hole

Cuts an internal thread into a round hole of an existing body.

| Setting | What it does |
|---|---|
| **Hole face** | Click the round wall of the hole in the viewport. The axis, centre and the hole's actual diameter come from that face. |
| **Diameter**, **Pitch**, **Clearance class** | The thread to cut, as for the nut. |
| **Start**, **Length** | The threaded band along the face; empty Length threads the whole face. |
| **45° chamfer at the hole mouth** | Countersinks the existing round edge where the threaded band reaches the end of the face — half a pitch, 45°. Off by default. A mouth that already has a chamfer cone is not chamfered again: the cone is filled back to a blank and the thread runs straight through it to the mouth face. Only an open mouth is countersunk — a counterbore floor or a blind hole's floor stays square. The result reports `chamfered_ends: {low, high}`. |
| **Hand** | Right- or left-hand, about the hole's own axis. |

The hole is brought to the thread's minor diameter automatically — the nut crest always lands on the table's minor diameter (Ø 9.44375 for M10x1.5). A hole **smaller** than the minor diameter is reamed up to it (a `bore` feature over the threaded band) — exactly what a tap does. A hole **larger** than the minor diameter, up to the thread's nominal diameter, is filled down to it: a cylinder reaching 0.2 mm into the hole's wall is joined over the threaded band (`fill to minor`), then the bore is re-cut to the minor diameter. A hole **larger than the nominal diameter** cannot be threaded with that size (the thread would be smaller than the hole) and is refused with a message to pick a larger thread size at least as big as the hole.

If the hole was **chamfered (countersunk) before threading**, the thread runs **through the chamfer cone to the mouth face** automatically: the threaded band is stretched over the cone at the end(s) the thread reaches, the widening cone (a countersunk mouth opening wider than the thread root) is filled back to a cylindrical blank — a joined `chamfer fill high/low` cylinder of the cone's mouth radius, reaching 0.2 mm into the surrounding material over the cone's axial band — and the ordinary coil thread is then cut straight through it. The hole ends up as a continuous, constant-diameter thread from end to end right up to the mouth face, exactly like a threaded hole that never had a countersink; the cone disappears into the thread. This also covers the case where the coil groove alone could not reach the cone (a hole at or near its nominal diameter, or a wide countersink): a Ø10 hole with a 45° countersink to Ø20 comes out threaded over the full 10 mm. The result reports `chamfer_thread: {low, high}`, the length of chamfer cone filled and threaded at each end (0 where there was no widening cone).

### What gets built

- One new body per run for the rod and nut entries. The timeline features of a run are placed in one collapsible folder named after the part (for example `M10x1.5 rod 0.2`, `M10x1.5 shaft 0.2`, `M10x1.5 hole 0.2`).
- The thread is real geometry: a helical coil sweeps a 6-point groove outline, is trimmed to the part's length, and cuts the body. The outline caps at 49 % of a pitch per side, so neighbouring turns never touch, and it runs one pitch past each end so the thread breaks out cleanly.
- The blank is sized to the XML external major diameter (rod) or the XML internal minor diameter (nut) before the groove is cut, so the finished major, pitch and minor diameters match the table.
- The existing-body entries add only the thread features to the picked body (plus, for a shaft, `turn to major` when the blank is thicker than the table's external major diameter; for a hole, the `bore` and `fill to minor` when the hole's diameter is not the thread's minor diameter, and `chamfer fill high/low` for a countersunk mouth the thread reaches). The groove's root and flanks come from the table; the crest is the table's external major diameter because a thicker blank is turned down to it, so the finished thread is identical to a rod thread of the same designation and clearance class; the body keeps all its earlier features and its name.
- If the design already holds features from an earlier thread of the same size (for example a rod M10x1.5 made before the hole), the new run uses a numbered stem: `M10x1.5 #2 thread profile`, `M10x1.5 #2 coil`, folder `M10x1.5 #2 hole 0.2`, then `#3` and so on. SolidCraft refuses two features with the same name, so this keeps every run working in a design that already has threads. The `feature_prefix` field in the result names the stem that was used.
- One run is a single Undo step. The features are ordinary SolidCraft features you can open, suppress or delete.
- The groove profile sketch stays in the timeline folder but is hidden after the coil is built, so the finished part shows only its body.

## Notes and limits

- The existing-body entries work on **full round faces**: the outer side of a round shaft, or the wall of a round hole. A flat, conical, helical or partial face is refused with a message saying to pick a round face. The thread follows the picked face's own axis and centre, at any position or angle in the design.
- **Shaft limits:** a shaft must be at least the thread's minor diameter. On a shaft thicker than Ø (pitch diameter + 0.45 × pitch) the thread would have no crest left, so it is refused; a shaft thicker than the thread's major diameter (up to that limit) is turned down to the major diameter over the threaded span; on a shaft below the thread's major diameter the crest is simply wider.
- **Hole limits:** a hole smaller than the thread's minor diameter is reamed up to it; a hole larger than the minor diameter (up to the nominal diameter) is filled down to it; a hole larger than the thread's nominal diameter is refused — pick a thread at least as large as the hole.
- It is a single-start thread, right- or left-hand.
- The plugin does not use SolidCraft's native Thread feature; the thread is real cut geometry built from the XML profile.
- Walls: the nut needs at least 1 mm of wall at the flats (hex) or outside diameter (round); a smaller value is refused with a message naming the minimum.
- There is no separate tolerance adjustment beyond the two XML clearance classes. The diameters are exactly the XML values.
- The XML files themselves are not read at run time; the table was generated into the plugin from them (`tools/gen_table.py`).

## Build from source

Requirements: Rust (stable) with the `wasm32-unknown-unknown` target, `wasm-tools` 1.264 (or similar), Python 3 for packaging and for regenerating the table.

```sh
cargo test
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/solidcraft_3d_print_threads.wasm -o plugin.wasm
wasm-tools validate plugin.wasm
wasm-tools component targets wit --world command-plugin plugin.wasm
python scripts/package.py
```

On this machine the host build uses the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu`) and `.cargo/config.toml` selects `rust-lld` as the host linker; see `docs/BUILDING.md`.

Run the plugin's tests on the real host:

```sh
solidcraft-cli plugin check solidcraft-3d-print-threads
solidcraft-cli plugin test solidcraft-3d-print-threads
```

## Layout

- `plugin.json` – manifest, dialogs, permissions, commands
- `plugin.wasm` – compiled component
- `src/thread_table.rs` – generated 475-designation table with unit tests
- `src/plugin.rs` – dialog data → SolidCraft command sequence
- `tools/gen_table.py` – XML → Rust table generator
- `tests/` – real-host test cases (rod, hex nut, round nut, left-hand/X-axis, name clash, shaft and hole on existing bodies incl. partial range, chamfers, refusals)
- `tests/fixtures/` – small designs the cases run on (existing shaft, ring with hole, thick shaft, X-axis shaft)
- `icons/`, `docs/` – icons and snapshots

## Support

If this plugin saves you design time, you can buy me a coffee on [Ko-fi](https://ko-fi.com/rockhouse) - always appreciated. ☕

## License

MIT.
