# mtl-rs

Rust bindings for Apple's Metal API, built on the modern `objc2` ecosystem.

## Features

- Covers the Metal API in the macOS 27.2 SDK, including Metal 4 (`MTL4*`)
- Idiomatic Rust API: `&str`, slices, `Path`, `Range<usize>`, closures and `Result<_, MetalError>`
  instead of Foundation types and `NSError` out-parameters
- Exported functions and constants newer than the oldest supported OS are resolved at run time and
  return `None` when the running OS lacks them
- Every item documents its OS availability and links to Apple's documentation
- Built on `objc2`; supports macOS and iOS

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
mtl-rs = "0.4.0"
```

## Usage

```rust
use metal::{MTLDevice, MTLDeviceExt};

fn main() {
    let device = <dyn MTLDevice>::system_default().expect("No Metal device found");

    println!("Device: {}", device.name());
    println!("Unified memory: {}", device.has_unified_memory());
    println!("Max threadgroup size: {:?}", device.max_threads_per_threadgroup());
}
```

Protocol methods that are plain Objective-C calls live on the protocol trait (`MTLDevice`), and
methods that convert Foundation types, return `Result<_, MetalError>`, or take closures live on its
`Ext` trait (`MTLDeviceExt`). `use metal::prelude::*` imports every `Ext` trait.

## Examples

Run with `cargo run --example <name>`:

- `drawing_a_triangle_with_metal_4` — Render a rotating triangle with Metal 4 in a window (macOS)
- `compute_matmul` — Animate matrix multiplication on the GPU and verify every result against a CPU reference

![GPU compute demo](assets/compute-matmul.gif)

![Metal rendering example](assets/triangle.png)

## Requirements

- macOS or iOS with a Metal-capable GPU; the Metal 4 APIs need macOS 26 or iOS 26 at run time
- A Rust toolchain that supports the 2024 edition
- Xcode or the Xcode command line tools

## License

MIT
