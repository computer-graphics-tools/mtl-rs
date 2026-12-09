# mtl-rs

Rust bindings for Apple's Metal API, built on the modern `objc2` ecosystem.

## Features

- Covers the Metal API in the macOS 27.2 SDK, including Metal 4 (`MTL4*`)
- Idiomatic Rust API: `&str`, slices, `Path`, `Range<usize>`, closures and `Result<_, MetalError>`
  instead of Foundation types and `NSError` out-parameters
- No `unsafe` functions in the public API: arguments that would make Metal access CPU memory out of
  bounds are checked and fail with a panic or an error
- Every item documents its OS availability and links to Apple's documentation
- Metal handles that are safe to share between threads are `Send + Sync`
- Supports every Apple platform with Metal (see [Platforms](#platforms))
- Optional `bon` feature adds `builder()` constructors to descriptor classes, e.g.
  `MTLTextureDescriptor::builder().width(64).height(64).build()`

## Examples

- `compute_matmul` animates matrix multiplication on the GPU and checks every result against a CPU
  reference. Its code builds for every platform; run it on macOS with
  `cargo run --release --example compute_matmul`.
- `drawing_a_triangle_with_metal_4` renders a rotating triangle with Metal 4 in a window. It uses
  AppKit and the `bon` builders and runs only on macOS:
  `cargo run --example drawing_a_triangle_with_metal_4 --features bon`.

![GPU compute demo](assets/compute-matmul.gif)

![Metal rendering example](assets/triangle.png)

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
mtl-rs = "0.5.2"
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

Types Apple declares `Sendable` are `Send + Sync`: devices, queues, compilers, libraries, pipeline
states, events and reflection objects. Other handles that are safe to share in practice are
`Send + Sync` too: resources, heaps and function tables (through `MTLAllocation`), command buffers,
IO command buffers, residency sets, binary archives, capture managers and scopes, drawables, view
pools, and the Metal 4 command allocators, argument tables, counter heaps, compiler tasks and
pipeline data set serializers. Descriptors, options and command encoders are neither.

Two gaps remain that the type system does not prevent. Metal lets only one thread at a time use a
command buffer (`MTLCommandBuffer`, `MTL4CommandBuffer`, `MTLIOCommandBuffer`) or an
`MTL4CommandAllocator`; they can be moved and shared between threads, but must not be used from two
threads concurrently. Encoders read a bound `MTL4ArgumentTable` on the CPU at every draw and
dispatch, so do not rebind a table while another thread encodes with it.

Methods that change unsynchronized CPU-side state take a lock on the object, so concurrent calls on
the same object run one at a time: residency set methods, buffer debug markers, argument table
binders, and the command allocator and indirect command buffer resets. Argument table binders also
panic on a slot index outside the table's descriptor.

GPU-side rules stay with the caller, because breaking them corrupts only what the GPU reads: reset an
allocator only after its command buffers complete, and reset indirect commands no in-flight GPU work
executes. Indirect command buffers, function tables and view pools can be filled from several threads
at distinct indices; writing an index while another thread writes it (or copies it between view
pools), or resets it, leaves that entry undefined for the GPU. Callback wrappers are `Send + Sync`
because their closures must be `Send + Sync + 'static`. A panic in a callback aborts the process.

## Requirements

- A Metal-capable Apple device; the Metal 4 APIs need OS version 26 at run time
- Rust 1.85 or later (2024 edition); nightly with `rust-src` for tvOS and visionOS
- Xcode, which provides the platform SDKs

## License

MIT
