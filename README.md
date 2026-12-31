# Chaikin | Interactive Curve Smoothing

A Rust and Macroquad desktop visualizer for Chaikin's corner-cutting algorithm. Draw an open control polygon and watch successive subdivision steps transform it into a smoother curve.

## Run locally

Requires Rust and Cargo (edition 2021) and a graphical desktop.

```bash
git clone https://github.com/oldvibe/chaikin.git
cd chaikin
cargo run
```

| Control | Action |
| --- | --- |
| Left mouse click | Add a control point |
| Enter | Display the line or start the subdivision animation |
| Delete | Clear points and restart |
| Escape | Quit |

Use at least three control points for meaningful smoothing. Two points show a line. The visualizer cycles through seven stored states, starting with the original polygon, at roughly half-second intervals.

## Algorithm

For adjacent points \(P_i\) and \(P_{i+1}\), generate two points at 25% and 75% of the segment:

```text
Q = 0.75 P[i] + 0.25 P[i+1]
R = 0.25 P[i] + 0.75 P[i+1]
```

The first and last points are kept. Each pass replaces the interior with newly generated points; repeating the operation rounds corners while preserving the endpoints.

| File | Role |
| --- | --- |
| [src/lib.rs](src/lib.rs) | Chaikin subdivision over floating-point coordinates |
| [src/main.rs](src/main.rs) | Mouse and keyboard input, animation state, rendering |
| [Cargo.toml](Cargo.toml) | Rust package and Macroquad dependency |

## Verification

Run `cargo test` for a compilation check (no automated tests are committed), then manually check point placement, animation and reset. This is an educational team project; contributor history is retained in Git.
