use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSRange, NSString};

use crate::{util::ref_slice_as_ptr, *};

extern_protocol!(
    /// Records a sequence of GPU commands.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandbuffer?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4commandbuffer):
    ///
    /// > `protocol MTL4CommandBuffer : NSObjectProtocol`
    ///
    /// Apple does not declare this mutable protocol `Sendable`. These bindings
    /// declare `Send + Sync`, so a command buffer can be moved to and shared with
    /// other threads, for example to encode on a worker and commit elsewhere.
    /// Metal still requires one thread at a time: using it from two threads
    /// concurrently is a documented gap that the type system does not prevent.
    pub unsafe trait MTL4CommandBuffer: NSObjectProtocol + Send + Sync {
        /// Returns the GPU device that this command buffer belongs to.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Prepares a command buffer for encoding.
        ///
        /// Attaches the command buffer to `allocator` and declares that the application is ready to
        /// encode commands into the command buffer.
        ///
        /// Command allocators only service a single command buffer at a time. If you need to issue
        /// multiple calls to this method simultaneously, for example, in a multi-threaded command
        /// encoding scenario, create multiple instances of [`MTL4CommandAllocator`] and use one for each
        /// call.
        ///
        /// You can safely reuse command allocators after ending the command buffer using it by calling
        /// [`end_command_buffer`](Self::end_command_buffer).
        ///
        /// After calling this method, any prior calls to [`use_residency_set`](Self::use_residency_set)
        /// and [`MTL4CommandBufferExt::use_residency_sets`] on this command buffer no longer apply. Make
        /// sure to call these methods again to signal your residency requirements to Metal.
        #[unsafe(method(beginCommandBufferWithAllocator:))]
        #[unsafe(method_family = none)]
        fn begin_command_buffer(
            &self,
            allocator: &ProtocolObject<dyn MTL4CommandAllocator>,
        );

        /// Prepares a command buffer for encoding with additional options.
        ///
        /// Attaches the command buffer to `allocator` and declares that the application is ready to
        /// encode commands into the command buffer.
        ///
        /// Command allocators only service a single command buffer at a time. If you need to issue
        /// multiple calls to this method simultaneously, for example, in a multi-threaded command
        /// encoding scenario, create multiple instances of [`MTL4CommandAllocator`] and use one for each
        /// call.
        ///
        /// You can safely reuse command allocators after ending the command buffer using it by calling
        /// [`end_command_buffer`](Self::end_command_buffer).
        ///
        /// After calling this method, any prior calls to [`use_residency_set`](Self::use_residency_set)
        /// and [`MTL4CommandBufferExt::use_residency_sets`] on this command buffer no longer apply. Make
        /// sure to call these methods again to signal your residency requirements to Metal.
        ///
        /// `options` configure the command buffer only until the command buffer ends, in the next call
        /// to [`end_command_buffer`](Self::end_command_buffer).
        #[unsafe(method(beginCommandBufferWithAllocator:options:))]
        #[unsafe(method_family = none)]
        fn begin_command_buffer_with_options(
            &self,
            allocator: &ProtocolObject<dyn MTL4CommandAllocator>,
            options: &MTL4CommandBufferOptions,
        );

        /// Finalizes a command buffer which makes it ready for you to submit it to a command queue.
        ///
        /// Metal generates an error if you submit a command buffer to a queue, such as with
        /// [`MTL4CommandQueueExt::commit`], before calling this method.
        ///
        /// Ending a command buffer also marks its [`MTL4CommandAllocator`] as available for you to assign
        /// it to work with another command buffer.
        #[unsafe(method(endCommandBuffer))]
        #[unsafe(method_family = none)]
        fn end_command_buffer(&self);

        /// Creates a render command encoder from a render pass descriptor.
        ///
        /// Returns `None` if Metal fails to create the encoder.
        #[unsafe(method(renderCommandEncoderWithDescriptor:))]
        #[unsafe(method_family = none)]
        fn render_command_encoder(
            &self,
            descriptor: &MTL4RenderPassDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTL4RenderCommandEncoder>>>;

        /// Creates a render command encoder from a render pass descriptor with additional options.
        ///
        /// Use [`MTL4RenderEncoderOptions`] to configure suspending and resuming render command encoders,
        /// which allow you to encode a render pass from multiple threads simultaneously.
        ///
        /// Returns `None` if Metal fails to create the encoder.
        #[unsafe(method(renderCommandEncoderWithDescriptor:options:))]
        #[unsafe(method_family = none)]
        fn render_command_encoder_with_options(
            &self,
            descriptor: &MTL4RenderPassDescriptor,
            options: MTL4RenderEncoderOptions,
        ) -> Option<Retained<ProtocolObject<dyn MTL4RenderCommandEncoder>>>;

        /// Creates a compute command encoder.
        ///
        /// Returns `None` if Metal fails to create the encoder.
        #[unsafe(method(computeCommandEncoder))]
        #[unsafe(method_family = none)]
        fn compute_command_encoder(&self) -> Option<Retained<ProtocolObject<dyn MTL4ComputeCommandEncoder>>>;

        /// Creates a machine learning command encoder.
        ///
        /// Returns `None` if Metal fails to create the encoder.
        #[unsafe(method(machineLearningCommandEncoder))]
        #[unsafe(method_family = none)]
        fn machine_learning_command_encoder(
            &self
        ) -> Option<Retained<ProtocolObject<dyn MTL4MachineLearningCommandEncoder>>>;

        /// Marks a residency set as part of the command buffer's execution.
        ///
        /// Ensures that Metal makes resident the resources that `residency_set` contains during execution
        /// of this command buffer.
        #[unsafe(method(useResidencySet:))]
        #[unsafe(method_family = none)]
        fn use_residency_set(
            &self,
            residency_set: &ProtocolObject<dyn MTLResidencySet>,
        );

        /// Pops the latest string from the stack of debug groups for this command buffer.
        #[unsafe(method(popDebugGroup))]
        #[unsafe(method_family = none)]
        fn pop_debug_group(&self);

        /// Writes a GPU timestamp into entry `index` of `counter_heap`.
        ///
        /// The timestamp is captured after work prior to this command in the command buffer is complete.
        /// Work after this call may or may not have started.
        ///
        /// You are responsible for ensuring `counter_heap` is of type [`MTL4CounterHeapType::TIMESTAMP`].
        #[unsafe(method(writeTimestampIntoHeap:atIndex:))]
        #[unsafe(method_family = none)]
        fn write_timestamp(
            &self,
            counter_heap: &ProtocolObject<dyn MTL4CounterHeap>,
            index: usize,
        );
    }
);

/// Rust-native wrappers for [`MTL4CommandBuffer`] methods that take Foundation types or C arrays.
pub trait MTL4CommandBufferExt: MTL4CommandBuffer + Message {
    /// An optional label for this command buffer, for debug purposes.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    /// Sets the [`label`][Self::label].
    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    /// Pushes a string onto the stack of debug groups for this command buffer.
    fn push_debug_group(
        &self,
        string: &str,
    ) {
        unsafe {
            let _: () = msg_send![self, pushDebugGroup: &*NSString::from_str(string)];
        }
    }

    /// Encodes a command that resolves an opaque counter heap into a buffer.
    ///
    /// The command converts the entries of `counter_heap` within `range` into a common format and
    /// stores them sequentially into `buffer_range`. Each entry has a fixed size that you can query
    /// with [`MTLDeviceExt::size_of_counter_heap_entry`].
    ///
    /// This command runs during the [`MTLStages::Blit`] stage of the GPU timeline. Barrier against this
    /// stage to ensure the data is present in `buffer_range` before you access it.
    ///
    /// Your app needs to ensure the GPU places data in the heap before you resolve it by synchronizing
    /// this stage with other GPU operations. Similarly, synchronize any GPU accesses to `buffer_range`
    /// after the command completes with a barrier.
    ///
    /// If your app needs to access `buffer_range` from the CPU, signal an [`MTLSharedEvent`] to notify
    /// the CPU when it's ready. Alternatively, resolve the heap's data on the CPU with
    /// [`MTL4CounterHeapExt::resolve_counter_range`].
    ///
    /// The GPU waits for `fence_to_wait`, if any, before starting, and Metal updates `fence_to_update`,
    /// if any, after the command finishes resolving the data.
    fn resolve_counter_heap(
        &self,
        counter_heap: &ProtocolObject<dyn MTL4CounterHeap>,
        range: Range<usize>,
        buffer_range: MTL4BufferRange,
        fence_to_wait: Option<&ProtocolObject<dyn MTLFence>>,
        fence_to_update: Option<&ProtocolObject<dyn MTLFence>>,
    ) {
        let ns_range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![
                self,
                resolveCounterHeap: counter_heap,
                withRange: ns_range,
                intoBuffer: buffer_range,
                waitFence: fence_to_wait,
                updateFence: fence_to_update
            ];
        }
    }

    /// Marks residency sets as part of the command buffer's execution.
    ///
    /// Ensures that Metal makes resident the resources that `residency_sets` contain during execution
    /// of this command buffer.
    fn use_residency_sets(
        &self,
        residency_sets: &[&ProtocolObject<dyn MTLResidencySet>],
    ) {
        let ptr = ref_slice_as_ptr(residency_sets);
        unsafe {
            let _: () = msg_send![self, useResidencySets: ptr, count: residency_sets.len()];
        }
    }
}

impl<T: ?Sized + MTL4CommandBuffer + Message> MTL4CommandBufferExt for T {}
