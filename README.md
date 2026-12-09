# mtl-rs

Safe, idiomatic Rust bindings for Apple's Metal API, including Metal 4.

![GPU compute demo](assets/compute-matmul.gif)

![Metal rendering example](assets/triangle.png)

```sh
cargo run --release --example compute_matmul
cargo run --example drawing_a_triangle_with_metal_4
```

## Installation

```toml
[dependencies]
mtl-rs = "0.5.4"
```

The library is named `metal`:

```rust
use metal::{MTLDevice, MTLDeviceExt};

fn main() {
    let device = <dyn MTLDevice>::system_default().expect("No Metal device found");
    println!("Device: {}", device.name());

    // Guard APIs newer than your deployment target at run time.
    if objc2::available!(macos = 26.0, ios = 26.0, tvos = 26.0, visionos = 26.0) {
        let queue = device.new_mtl4_command_queue();
        println!("Metal 4 command queue: {}", queue.is_some());
    }
}
```

<details>
<summary><b>Platforms</b></summary>
<blockquote>

macOS, iOS, iPadOS and Mac Catalyst build on stable Rust. tvOS and visionOS are tier 3 targets and need nightly:

```sh
cargo +nightly build -Zbuild-std --target aarch64-apple-visionos
```

</blockquote>
</details>

<details>
<summary><b>Thread safety</b></summary>
<blockquote>

Handles that are safe to share are `Send + Sync`; descriptors and encoders are not. Use a command buffer or `MTL4CommandAllocator` from one thread at a time, and do not rebind an `MTL4ArgumentTable` while another thread encodes with it.

</blockquote>
</details>

## License

MIT
