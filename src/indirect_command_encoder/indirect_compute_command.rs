use objc2::{extern_protocol, runtime::ProtocolObject};
use objc2_foundation::NSObjectProtocol;

use crate::{
    MTLBuffer, MTLComputePipelineState,
    types::{MTLRegion, MTLSize},
};

extern_protocol!(
    /// A compute command in an indirect command buffer, recorded on the CPU.
    ///
    /// Obtain one with [`MTLIndirectCommandBuffer::indirect_compute_command`](crate::MTLIndirectCommandBuffer::indirect_compute_command).
    ///
    /// Availability: macOS 11.0+, iOS 13.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectcomputecommand?language=objc)
    pub unsafe trait MTLIndirectComputeCommand: NSObjectProtocol {
        /// Sets the compute pipeline state of the command.
        ///
        /// Availability: macOS 11.0+, iOS 13.0+
        #[unsafe(method(setComputePipelineState:))]
        #[unsafe(method_family = none)]
        fn set_compute_pipeline_state(
            &self,
            pipeline_state: &ProtocolObject<dyn MTLComputePipelineState>,
        );

        /// Sets a kernel buffer at the bind point `index`.
        #[unsafe(method(setKernelBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_kernel_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            index: usize,
        );

        /// Sets a kernel buffer at the bind point `index` with an offset and attribute stride.
        ///
        /// Only call this when the buffer is part of the stage input descriptor and its stride is
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setKernelBuffer:offset:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_kernel_buffer_with_attribute_stride(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            stride: usize,
            index: usize,
        );

        /// Encodes a concurrent dispatch whose grid is a multiple of the threadgroup size.
        #[unsafe(method(concurrentDispatchThreadgroups:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn concurrent_dispatch_threadgroups(
            &self,
            threadgroups_per_grid: MTLSize,
            threads_per_threadgroup: MTLSize,
        );

        /// Encodes a concurrent dispatch over an arbitrarily sized grid.
        #[unsafe(method(concurrentDispatchThreads:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn concurrent_dispatch_threads(
            &self,
            threads_per_grid: MTLSize,
            threads_per_threadgroup: MTLSize,
        );

        /// Adds a barrier so the command waits for the previous commands to complete.
        #[unsafe(method(setBarrier))]
        #[unsafe(method_family = none)]
        fn set_barrier(&self);

        /// Removes the barrier set by [`set_barrier`](Self::set_barrier).
        #[unsafe(method(clearBarrier))]
        #[unsafe(method_family = none)]
        fn clear_barrier(&self);

        /// Sets the imageblock size.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(setImageblockWidth:height:))]
        #[unsafe(method_family = none)]
        fn set_imageblock_size(
            &self,
            width: usize,
            height: usize,
        );

        /// Resets the command to its default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        fn reset(&self);

        /// Sets the threadgroup memory byte length at the bind point `index`.
        #[unsafe(method(setThreadgroupMemoryLength:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_threadgroup_memory_length(
            &self,
            length: usize,
            index: usize,
        );

        /// Sets the region of the stage-in attributes to apply the compute kernel to.
        #[unsafe(method(setStageInRegion:))]
        #[unsafe(method_family = none)]
        fn set_stage_in_region(
            &self,
            region: MTLRegion,
        );
    }
);
