# Iridium Examples

Slint UI definitions for Iridium-powered Wayland shell surfaces.

## Prerequisites

- Rust with the `iridium` crate
- A Wayland compositor (Hyprland, Niri, Sway, etc.)

## Usage

Each `.slint` file defines a reusable component. Load them in your Rust
code via `Iridium::from_file`:

```rust
use iridium_wsl::{AnchorEdge, Iridium};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shell = Iridium::from_file("examples/minimal-bar.slint")
        .surface("main")
        .size(1920, 42)
        .anchor((AnchorEdge::Top, AnchorEdge::Left, AnchorEdge::Right))
        .exclusive()
        .build()?;

    shell.run()?;
    Ok(())
}
```

## Files

| File | Description |
|------|-------------|
| `minimal-bar.slint` | Simple centered text bar |
| `clock-bar.slint` | Right-aligned clock display (Space Mono) |
| `workspace-bar.slint` | Left-aligned workspace indicators |
| `full-bar.slint` | Combines workspace + label + clock sections |
