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
//! The public API has no `unsafe` functions. Arguments that would make Metal read or write CPU
//! memory out of bounds are checked and fail with a panic or an error.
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
//! Mac Catalyst, tvOS and visionOS follow the iOS version unless an item lists them: tvOS and
//! Mac Catalyst versions match iOS, and visionOS 1.0 corresponds to iOS 17 (both are 26 from
//! 26 on). `available!` returns `false` on every OS it is not given, so name them all, for example
//! `available!(macos = 26.0, ios = 26.0, tvos = 26.0, visionos = 26.0)`.
//! Exported C functions and constants that are newer than the oldest supported OS are resolved
//! at run time and return `None` when the running OS does not provide them.
//!
//! # Thread safety
//!
//! Types Apple declares
//! [`Sendable`](https://developer.apple.com/documentation/swift/sendable) are
//! `Send + Sync`. These bindings also declare `Send + Sync` on handles that are
//! safe to share in practice: [`MTLAllocation`] (and so every resource, heap,
//! function table and pipeline state), [`MTLCommandBuffer`], [`MTLIOCommandBuffer`],
//! [`MTLResidencySet`], [`MTLCounterSampleBuffer`], [`MTLBinaryArchive`],
//! [`MTLCaptureManager`], [`MTLCaptureScope`], [`MTLDrawable`],
//! [`MTLResourceViewPool`], [`MTL4CommandBuffer`], [`MTL4CommandAllocator`],
//! [`MTL4ArgumentTable`], [`MTL4CounterHeap`], [`MTL4CompilerTask`] and
//! [`MTL4PipelineDataSetSerializer`]. Descriptors, options and command encoders are neither.
//!
//! Two gaps remain that the type system does not prevent. Metal lets only one thread
//! at a time use a command buffer ([`MTLCommandBuffer`], [`MTL4CommandBuffer`],
//! [`MTLIOCommandBuffer`]) or a [`MTL4CommandAllocator`]; they can be moved to and
//! shared with other threads, but must not be used from two threads concurrently.
//! Encoders read a bound [`MTL4ArgumentTable`] on the CPU at every draw and dispatch,
//! so do not rebind a table while another thread encodes with it.
//!
//! Methods that change unsynchronized CPU-side state take a lock on the object, so
//! concurrent calls on the same object run one at a time: the [`MTLResidencySetExt`]
//! methods, the [`MTLBufferExt`] debug markers, the [`MTL4ArgumentTableExt`] binders,
//! [`MTL4CommandAllocatorExt::reset`] and [`MTLIndirectCommandBufferExt::reset`]. The
//! binders also panic on a slot index outside the table's descriptor.
//!
//! GPU-side rules stay with the caller, because breaking them corrupts only what
//! the GPU reads: reset an allocator only after its command buffers complete, and
//! reset indirect commands no in-flight GPU work executes.
//!
//! Indirect command buffers, function tables and view pools can be filled from
//! several threads at distinct indices; writing an index while another thread
//! writes it (or copies it between view pools), or resets it, leaves that entry
//! undefined for the GPU.
//!
//! Read-only reflection and result objects ([`MTLType`] and its subclasses,
//! [`MTLStructMember`], [`MTLFunctionLog`], [`MTL4CommitFeedback`] and similar) are
//! `Send + Sync` too. [`MTLIOScratchBufferAllocator`] and [`MTLIOScratchBuffer`]
//! implementations must be `Send + Sync` because Metal calls them from its own threads.
//!
//! Callback wrappers such as [`MTLCommandBufferHandler`] are `Send + Sync`: their
//! constructors accept only `Send + Sync + 'static` closures, even when a callback
//! argument is not a thread-safe object. A panic in a callback aborts the process,
//! because it must not unwind into Metal.

// `extern_protocol!` recurses once per method attribute; fully documented large protocols exceed the default 128.
#![recursion_limit = "256"]

use block2::Block;
use objc2::rc::Retained;
use objc2_foundation::NSError;

trait CallbackBlock {
    type Signature: ?Sized;

    fn as_block(&self) -> &Block<Self::Signature>;
}

/// Runs a callback Metal invoked, aborting on panic: unwinding into Metal's or libdispatch's frames is
/// undefined behavior.
fn abort_on_panic(callback: impl FnOnce()) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(callback)).is_err() {
        std::process::abort();
    }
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

// Build-time guard for the guarantees listed under "Thread safety".
const _: () = {
    use objc2::runtime::ProtocolObject;

    const fn assert_send<T: ?Sized + Send>() {}
    const fn assert_send_sync<T: ?Sized + Send + Sync>() {}

    assert_send_sync::<ProtocolObject<dyn MTLAllocation>>();
    assert_send_sync::<ProtocolObject<dyn MTLCommandBuffer>>();
    assert_send_sync::<ProtocolObject<dyn MTLResidencySet>>();
    assert_send_sync::<ProtocolObject<dyn MTLCounterSampleBuffer>>();
    assert_send_sync::<ProtocolObject<dyn MTL4CommandBuffer>>();
    assert_send_sync::<ProtocolObject<dyn MTL4CommandAllocator>>();
    assert_send_sync::<ProtocolObject<dyn MTL4ArgumentTable>>();
    assert_send_sync::<ProtocolObject<dyn MTL4CounterHeap>>();
    assert_send_sync::<ProtocolObject<dyn MTLIOCommandBuffer>>();
    assert_send_sync::<ProtocolObject<dyn MTLBinaryArchive>>();
    assert_send_sync::<ProtocolObject<dyn MTLCaptureScope>>();
    assert_send_sync::<ProtocolObject<dyn MTLDrawable>>();
    assert_send_sync::<ProtocolObject<dyn MTLResourceViewPool>>();
    assert_send_sync::<ProtocolObject<dyn MTLTextureViewPool>>();
    assert_send_sync::<ProtocolObject<dyn MTL4CompilerTask>>();
    assert_send_sync::<ProtocolObject<dyn MTL4PipelineDataSetSerializer>>();
    assert_send_sync::<MTLCaptureManager>();
    assert_send_sync::<ProtocolObject<dyn MTLDevice>>();
    assert_send_sync::<ProtocolObject<dyn MTLBinding>>();
    assert_send_sync::<MTLArgument>();
    assert_send_sync::<MTLComputePipelineReflection>();
    assert_send_sync::<MTLRenderPipelineReflection>();
    assert_send_sync::<ProtocolObject<dyn MTLRasterizationRateMap>>();
    assert_send_sync::<ProtocolObject<dyn MTL4Compiler>>();
    assert_send_sync::<ProtocolObject<dyn MTLIOScratchBufferAllocator>>();
    assert_send_sync::<ProtocolObject<dyn MTLIOScratchBuffer>>();
    assert_send_sync::<MTLType>();
    assert_send_sync::<MTLStructType>();
    assert_send_sync::<MTLArrayType>();
    assert_send_sync::<MTLPointerType>();
    assert_send_sync::<MTLTextureReferenceType>();
    assert_send_sync::<MTLTensorReferenceType>();
    assert_send_sync::<MTLStructMember>();
    assert_send_sync::<MTLAttribute>();
    assert_send_sync::<MTLVertexAttribute>();
    assert_send_sync::<MTLFunctionConstant>();
    assert_send_sync::<MTLTensorExtents>();
    assert_send_sync::<MTLTensorAuxiliaryPlaneType>();
    assert_send_sync::<MTLArchitecture>();
    assert_send_sync::<MTLSharedTextureHandle>();
    assert_send_sync::<ProtocolObject<dyn MTL4CommitFeedback>>();
    assert_send_sync::<ProtocolObject<dyn MTLFunctionLog>>();
    assert_send_sync::<ProtocolObject<dyn MTLFunctionLogDebugLocation>>();
    assert_send_sync::<ProtocolObject<dyn MTLLogContainer>>();
    assert_send_sync::<ProtocolObject<dyn MTLCommandBufferEncoderInfo>>();
    assert_send_sync::<ProtocolObject<dyn MTLTensorAuxiliaryPlane>>();
    assert_send_sync::<MTLNewLibraryCompletionHandler>();
    assert_send_sync::<
        MTLNewObjectWithReflectionCompletionHandler<
            ProtocolObject<dyn MTLComputePipelineState>,
            MTLComputePipelineReflection,
        >,
    >();
    assert_send_sync::<MTLCommandBufferHandler>();
    assert_send_sync::<MTLDrawablePresentedHandler>();
    assert_send_sync::<MTLLogHandler>();
    assert_send_sync::<MTLIOCommandBufferHandler>();
    assert_send_sync::<MTL4CommitFeedbackHandler>();
    assert_send_sync::<MTLSharedEventNotificationBlock>();
    #[cfg(target_os = "macos")]
    assert_send_sync::<MTLDeviceNotificationHandler>();
    #[cfg(target_os = "macos")]
    assert_send_sync::<MTLDeviceObserver>();
    assert_send::<MTLIOCompressionContext>();
};
