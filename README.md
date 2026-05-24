<!-- LOGO -->
<p align="center">
<img width="350" alt="martian" src="https://github.com/user-attachments/assets/d80c7bde-ea0b-432b-8cc8-0643791dda34" />
</p>

<p align="center">
  <strong>Transform ordinary codebases into explainable execution artifacts.</strong>
</p>

# MartianBook for Rust

Experimental Rust adapter for **MartianBook**.

MartianBook transforms ordinary codebases into explainable execution artifacts. This crate is the first Rust adapter: it captures Rust execution metadata and emits a Martian-compatible `report.json`.

Write Rust.  
Martian observes.  
No notebooks required.

<p align="center">
<img width="980" alt="Screenshot from 2026-05-24 16-02-49" src="https://github.com/user-attachments/assets/aa5ed451-c7e9-48a4-a96b-40ba6ba4e381" />
</p>


## Status

Early `0.1.0` release.

Current capabilities:

- Generate Martian-compatible `report.json`
- Capture named Rust execution blocks
- Emit `ExecutionNode` records
- Render through the existing MartianBook viewer

Planned:

- `#[martian]` procedural macros
- Real source extraction
- stdout/stderr interception
- nested call trees
- artifact detection
- sections
- Cargo workflow integration

## Installation

```bash
cargo add martianbook
```

## Example

```rust
use martianbook::capture::capture;
use martianbook::write_report;

fn main() {
    capture("load_data", || {
        println!("loading data");
    });

    write_report();
}
```

This generates:

```text
.martian/report.json
```

The report can be rendered by MartianBook.

## Repository

<https://github.com/martianbook/martian-rust>

## License

MIT
