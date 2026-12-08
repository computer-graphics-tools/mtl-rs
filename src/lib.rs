//! Rust bindings for Apple's Metal API.
//!
//! Metal protocols such as [`MTLDevice`] and [`MTLBuffer`] are Rust traits implemented by
//! [`ProtocolObject`](objc2::runtime::ProtocolObject), and Metal classes such as [`MTLTextureDescriptor`] are Rust structs. Objects
//! are held as reference-counted [`Retained`] handles. Names follow Metal, with methods in
//! `snake_case` and Swift's refined names where they are cleaner.
//!
//! Foundation types stay out of the public API: strings are `&str`/[`String`], arrays are slices in
//! and `Box<[T]>` out, file URLs are [`Path`](std::path::Path)/[`PathBuf`](std::path::PathBuf), data
//! is `&[u8]`/`Box<[u8]>`, ranges are [`Range<usize>`](core::ops::Range), `NSError` out-parameters
//! become `Result<T, MetalError>`, and blocks become closures.
//!
//! # Extension traits
//!
//! Methods that are direct Objective-C calls live on the protocol trait itself, for example
//! [`MTLBuffer::length`]. Methods that convert Foundation types, report errors, or take closures
//! live on a companion `Ext` trait with a blanket implementation, for example
//! [`MTLDeviceExt::new_library_with_source`]. Import both, or use [`prelude`], which re-exports
//! every `Ext` trait.
//!
//! # Example
//!
//! ```
//! use metal::{MTLBuffer, MTLDevice, MTLDeviceExt, MTLResourceOptions};
//!
//! let Some(device) = <dyn MTLDevice>::system_default() else {
//!     return; // No Metal device, for example in a virtual machine.
//! };
//! let input = [1.0f32, 2.0, 3.0, 4.0];
//! let bytes: Vec<u8> = input.iter().flat_map(|value| value.to_ne_bytes()).collect();
//! let buffer = device
//!     .new_buffer_with_data(&bytes, MTLResourceOptions::STORAGE_MODE_SHARED)
//!     .expect("buffer allocation");
//! assert_eq!(buffer.length(), size_of_val(&input));
//! println!("{} has unified memory: {}", device.name(), device.has_unified_memory());
//! ```
//!
//! # Availability
//!
//! Each item documents the OS versions that introduced it as `Availability: macOS X+, iOS Y+`.
//! The crate links Metal normally, so calling a method the running OS lacks is an Objective-C
//! "unrecognized selector" error; check the OS version first with [`objc2::available!`].
//! Exported C functions and constants that are newer than the oldest supported OS are resolved
//! at run time and return `None` when the running OS does not provide them.
//!
//! # Thread safety
//!
//! These bindings use Apple's documented thread-safety guarantees and Swift
//! `Sendable` conformances when declaring Rust `Send` and `Sync`.
//! [Apple defines `Sendable`](https://developer.apple.com/documentation/swift/sendable) as:
//!
//! > A thread-safe type whose values can be shared across arbitrary concurrent
//! > contexts without introducing a risk of data races.
//!
//! A retained Objective-C handle can be cloned without copying its underlying
//! object. Moving one handle does not establish exclusive access, so the absence
//! of a sharing guarantee is not worked around with a `Send`-only declaration.
//! Resource allocation and GPU synchronization alone do not establish CPU thread
//! safety. In particular, `MTLAllocation` and `MTLResource` do not confer `Send`
//! or `Sync` on their subprotocols.
//!
//! Asynchronous callbacks have a separate contract: their captured state must be
//! `Send + Sync` even when a callback argument is not a thread-safe object.

// `extern_protocol!` recurses once per method attribute; fully documented large protocols exceed the default 128.
#![recursion_limit = "256"]

use block2::Block;
use objc2::rc::Retained;
use objc2_foundation::NSError;

trait CallbackBlock {
    type Signature: ?Sized;

    fn as_block(&self) -> &Block<Self::Signature>;
}

/// Crate-internal `NSError` bridging; a trait so Foundation types stay out of
/// [`MetalError`]'s public API.
trait MetalErrorBridge: Sized {
    fn invalid_input(
        operation: &str,
        description: &str,
    ) -> Self;

    fn from_nserror(error: Retained<NSError>) -> Self;

    unsafe fn from_unretained(error: *mut NSError) -> Option<Self>;

    unsafe fn result_from_nullable<T: ?Sized>(
        value: Option<Retained<T>>,
        error: *mut NSError,
        operation: &str,
    ) -> Result<Retained<T>, Self>;
}

mod acceleration_structure;
mod acceleration_structure_command_encoder;
mod acceleration_structure_types;
mod allocation;
mod argument;
mod argument_encoder;
mod binary_archive;
mod blit_command_encoder;
mod blit_pass;
mod buffer;
mod capture_manager;
mod capture_scope;
mod command_buffer;
mod command_encoder;
mod command_queue;
mod compute_command_encoder;
mod compute_pass;
mod compute_pipeline;
mod counters;
mod data_type;
mod depth_stencil;
mod device;
mod drawable;
mod dynamic_library;
mod error;
mod event;
mod fence;
mod function_constant_values;
mod function_descriptor;
mod function_handle;
mod function_log;
mod function_stitching;
mod gpu_address;
mod heap;
mod indirect_command_buffer;
mod indirect_command_encoder;
mod intersection_function_table;
mod io_command_buffer;
mod io_compressor;
mod library;
mod linked_functions;
mod log_state;
mod mtl4;
mod new_object_completion_handler;
mod parallel_render_command_encoder;
mod pipeline;
mod pixel_format;
mod rasterization_rate;
mod render_command_encoder;
mod render_pass;
mod render_pipeline;
mod residency_set;
mod resource;
mod resource_state_command_encoder;
mod resource_state_pass;
mod resource_view_pool;
mod sampler;
mod stage_input_output_descriptor;
mod tensor;
mod texture;
mod types;
mod util;
mod vertex_descriptor;
mod visible_function_table;

pub mod prelude;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
pub use acceleration_structure::*;
pub use acceleration_structure_command_encoder::*;
pub use acceleration_structure_types::*;
pub use allocation::*;
pub use argument::*;
pub use argument_encoder::*;
pub use binary_archive::*;
pub use blit_command_encoder::*;
pub use blit_pass::*;
pub use buffer::*;
pub use capture_manager::*;
pub use capture_scope::*;
pub use command_buffer::*;
pub use command_encoder::*;
pub use command_queue::*;
pub use compute_command_encoder::*;
pub use compute_pass::*;
pub use compute_pipeline::*;
pub use counters::*;
pub use data_type::*;
pub use depth_stencil::*;
pub use device::*;
pub use drawable::*;
pub use dynamic_library::*;
pub use error::*;
pub use event::*;
pub use fence::*;
pub use function_constant_values::*;
pub use function_descriptor::*;
pub use function_handle::*;
pub use function_log::*;
pub use function_stitching::*;
pub use gpu_address::*;
pub use heap::*;
pub use indirect_command_buffer::*;
pub use indirect_command_encoder::*;
pub use intersection_function_table::*;
pub use io_command_buffer::*;
pub use io_compressor::*;
pub use library::*;
pub use linked_functions::*;
pub use log_state::*;
pub use mtl4::*;
pub use new_object_completion_handler::*;
pub use parallel_render_command_encoder::*;
pub use pipeline::*;
pub use pixel_format::*;
pub use rasterization_rate::*;
pub use render_command_encoder::*;
pub use render_pass::*;
pub use render_pipeline::*;
pub use residency_set::*;
pub use resource::*;
pub use resource_state_command_encoder::*;
pub use resource_state_pass::*;
pub use resource_view_pool::*;
pub use sampler::*;
pub use stage_input_output_descriptor::*;
pub use tensor::*;
pub use texture::*;
pub use types::*;
pub use vertex_descriptor::*;
pub use visible_function_table::*;
