# mtl-rs

Rust bindings for Apple's Metal API, built on the modern `objc2` ecosystem.

## Features

- Covers the Metal API in the macOS 27.2 SDK, including Metal 4 (`MTL4*`)
- Idiomatic Rust API: `&str`, slices, `Path`, `Range<usize>`, closures and `Result<_, MetalError>`
  instead of Foundation types and `NSError` out-parameters
- Every item documents its OS availability and links to Apple's documentation
- Metal handles that Apple allows to cross threads are `Send + Sync`
- Supports every Apple platform with Metal (see [Platforms](#platforms))

## Platforms

| Platform | Rust targets | Toolchain |
| --- | --- | --- |
| macOS | `aarch64-apple-darwin`, `x86_64-apple-darwin` | stable |
| iOS and iPadOS | `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios` | stable |
| Mac Catalyst | `aarch64-apple-ios-macabi`, `x86_64-apple-ios-macabi` | stable |
| tvOS | `aarch64-apple-tvos`, `aarch64-apple-tvos-sim` | nightly, `-Zbuild-std` |
| visionOS | `aarch64-apple-visionos`, `aarch64-apple-visionos-sim` | nightly, `-Zbuild-std` |

tvOS and visionOS are tier 3 Rust targets without prebuilt standard libraries:

```sh
rustup component add rust-src --toolchain nightly
cargo +nightly build -Zbuild-std --target aarch64-apple-visionos
```

Items that exist only on some platforms are compiled only for those targets. watchOS has no Metal.

## Installation

```toml
[dependencies]
mtl-rs = "0.4.1"
```

The library is named `metal`, so import it as `use metal::...`.

## Usage

```rust
use metal::{MTLDevice, MTLDeviceExt};

fn main() {
    let device = <dyn MTLDevice>::system_default().expect("No Metal device found");

    println!("Device: {}", device.name());
    println!("Unified memory: {}", device.has_unified_memory());
    println!("Max threadgroup size: {:?}", device.max_threads_per_threadgroup());

    // Metal 4 needs OS version 26; guard newer methods at run time.
    if objc2::available!(macos = 26.0, ios = 26.0, tvos = 26.0, visionos = 26.0) {
        let queue = device.new_mtl4_command_queue();
        println!("Metal 4 command queue: {}", queue.is_some());
    }
}
```

Protocol methods that are plain Objective-C calls live on the protocol trait (`MTLDevice`), and
methods that convert Foundation types, return `Result<_, MetalError>`, or take closures live on its
`Ext` trait (`MTLDeviceExt`). `use metal::prelude::*` imports every `Ext` trait.

## Availability

The crate links Metal normally and checks nothing at compile time:

- Exported C functions and constants newer than the oldest supported OS are resolved at run time
  and return `None` when the running OS lacks them.
- Calling an Objective-C method the running OS lacks fails with "unrecognized selector". Guard
  newer methods with [`objc2::available!`](https://docs.rs/objc2/latest/objc2/macro.available.html)
  and name every OS you target, since it returns `false` for any OS it is not given. Mac Catalyst
  uses the `ios` version.

## Thread safety

Types Apple declares `Sendable` are `Send + Sync`: devices, compilers, reflection objects and
rasterization rate maps. Resources, heaps and pipeline states (through `MTLAllocation`), command
buffers, residency sets, counter sample buffers, and the Metal 4 command allocators, argument tables
and counter heaps are `Send + Sync` too, so their handles can move between threads. `Sync` does not
make concurrent mutation safe: Apple's rules still apply, for example only one thread encodes into a
command buffer at a time. Read-only reflection and result objects (`MTLType`, `MTLStructMember`,
function logs, commit feedback) are `Send + Sync`, and custom IO scratch buffer allocators must be.
Callback wrappers are `Send + Sync` because their closures must be `Send + Sync + 'static`.

## Examples

- `compute_matmul` animates matrix multiplication on the GPU and checks every result against a CPU
  reference. Its code builds for every platform; run it on macOS with
  `cargo run --release --example compute_matmul`.
- `drawing_a_triangle_with_metal_4` renders a rotating triangle with Metal 4 in a window. It uses
  AppKit and runs only on macOS: `cargo run --example drawing_a_triangle_with_metal_4`.

![GPU compute demo](assets/compute-matmul.gif)

![Metal rendering example](assets/triangle.png)

## Requirements

- A Metal-capable Apple device; the Metal 4 APIs need OS version 26 at run time
- Rust 1.85 or later (2024 edition); nightly with `rust-src` for tvOS and visionOS
- Xcode, which provides the platform SDKs

## License

MIT
