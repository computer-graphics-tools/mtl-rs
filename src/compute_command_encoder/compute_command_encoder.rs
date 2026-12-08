use core::{ffi::c_void, ops::Range};

use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};
use objc2_foundation::NSRange;

use crate::{
    MTLAccelerationStructure, MTLBarrierScope, MTLBuffer, MTLCommandEncoder, MTLCounterSampleBuffer, MTLDispatchType,
    MTLFence, MTLHeap, MTLIndirectCommandBuffer, MTLResource, MTLResourceUsage, MTLSamplerState, MTLTexture,
    compute_pipeline::MTLComputePipelineState,
    intersection_function_table::MTLIntersectionFunctionTable,
    types::{MTLRegion, MTLSize},
    util::{checked_range, opt_ref_slice_as_ptr, ref_slice_as_ptr},
    visible_function_table::MTLVisibleFunctionTable,
};

extern_protocol!(
    /// A command encoder that writes data parallel compute commands.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcomputecommandencoder?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be Objective-C objects that conform to the
    /// `MTLComputeCommandEncoder` protocol.
    pub unsafe trait MTLComputeCommandEncoder: MTLCommandEncoder {
        /// The dispatch type of the compute command encoder.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(dispatchType))]
        #[unsafe(method_family = none)]
        fn dispatch_type(&self) -> MTLDispatchType;

        /// Sets the compute pipeline state that subsequent dispatches use.
        #[unsafe(method(setComputePipelineState:))]
        #[unsafe(method_family = none)]
        fn set_compute_pipeline_state(
            &self,
            state: &ProtocolObject<dyn MTLComputePipelineState>,
        );

        /// Sets a global buffer for all compute kernels at the bind point `index`.
        #[unsafe(method(setBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Sets the offset within the current global buffer for all compute kernels at the bind point `index`.
        ///
        /// Availability: macOS 10.11+, iOS 8.3+
        #[unsafe(method(setBufferOffset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_buffer_offset(
            &self,
            offset: usize,
            index: usize,
        );

        /// Sets a kernel buffer at the bind point `index` with an offset and attribute stride.
        ///
        /// Only call this when the buffer is part of the stage input descriptor and its stride is
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setBuffer:offset:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_buffer_with_attribute_stride(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            stride: usize,
            index: usize,
        );

        /// Sets the offset and attribute stride of the buffer at the bind point `index`.
        ///
        /// Only call this when the buffer is part of the stage input descriptor and its stride is
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setBufferOffset:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_buffer_offset_with_attribute_stride(
            &self,
            offset: usize,
            stride: usize,
            index: usize,
        );

        /// Sets a visible function table at the buffer index `buffer_index`.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(setVisibleFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_visible_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets an intersection function table at the buffer index `buffer_index`.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(setIntersectionFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_intersection_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global ray-tracing acceleration structure for all compute kernels at the buffer
        /// index `buffer_index`.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(setAccelerationStructure:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_acceleration_structure(
            &self,
            structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            buffer_index: usize,
        );

        /// Sets a global texture for all compute kernels at the bind point `index`.
        #[unsafe(method(setTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_texture(
            &self,
            texture: Option<&ProtocolObject<dyn MTLTexture>>,
            index: usize,
        );

        /// Sets a global sampler for all compute kernels at the bind point `index`.
        #[unsafe(method(setSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_sampler_state(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            index: usize,
        );

        /// Sets a global sampler for all compute kernels at the bind point `index`, overriding its
        /// level-of-detail clamp values.
        #[unsafe(method(setSamplerState:lodMinClamp:lodMaxClamp:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_sampler_state_with_lod(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            lod_min_clamp: f32,
            lod_max_clamp: f32,
            index: usize,
        );

        /// Sets the threadgroup memory byte length at the bind point `index` for all compute kernels.
        #[unsafe(method(setThreadgroupMemoryLength:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_threadgroup_memory_length(
            &self,
            length: usize,
            index: usize,
        );

        /// Sets the imageblock size.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setImageblockWidth:height:))]
        #[unsafe(method_family = none)]
        fn set_imageblock_size(
            &self,
            width: usize,
            height: usize,
        );

        /// Sets the region of the stage-in attributes to apply the compute kernel to.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setStageInRegion:))]
        #[unsafe(method_family = none)]
        fn set_stage_in_region(
            &self,
            region: MTLRegion,
        );

        /// Sets the stage-in region indirectly for the following indirect dispatches.
        ///
        /// The device reads a [`MTLStageInRegionIndirectArguments`](crate::MTLStageInRegionIndirectArguments)
        /// from `indirect_buffer` at the byte offset `indirect_buffer_offset`, which must be a
        /// multiple of 4.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(setStageInRegionWithIndirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn set_stage_in_region_indirect(
            &self,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Encodes a compute dispatch whose grid is a multiple of the threadgroup size.
        #[unsafe(method(dispatchThreadgroups:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn dispatch_threadgroups(
            &self,
            threadgroups_per_grid: MTLSize,
            threads_per_threadgroup: MTLSize,
        );

        /// Encodes a compute dispatch that reads its threadgroups per grid from a buffer.
        ///
        /// The device reads a
        /// [`MTLDispatchThreadgroupsIndirectArguments`](crate::MTLDispatchThreadgroupsIndirectArguments)
        /// from `indirect_buffer` at the byte offset `indirect_buffer_offset`, which must be a
        /// multiple of 4.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(dispatchThreadgroupsWithIndirectBuffer:indirectBufferOffset:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn dispatch_threadgroups_indirect(
            &self,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
            threads_per_threadgroup: MTLSize,
        );

        /// Encodes a compute dispatch over an arbitrarily sized grid.
        ///
        /// `threads_per_grid` doesn't have to be a multiple of the threadgroup size.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(dispatchThreads:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn dispatch_threads(
            &self,
            threads_per_grid: MTLSize,
            threads_per_threadgroup: MTLSize,
        );

        /// Updates `fence` to capture all GPU work so far enqueued by this encoder.
        ///
        /// The fence is updated at kernel submission to maintain global order and prevent
        /// deadlock. Drivers may delay fence updates until the end of the encoder, and may wait on
        /// fences at the beginning of an encoder, so waiting on a fence after updating it in the
        /// same encoder is illegal.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(updateFence:))]
        #[unsafe(method_family = none)]
        fn update_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
        );

        /// Prevents further GPU work until `fence` is reached.
        ///
        /// The fence is evaluated at kernel submission to maintain global order and prevent
        /// deadlock. Drivers may delay fence updates until the end of the encoder, and may wait on
        /// fences at the beginning of an encoder, so waiting on a fence after updating it in the
        /// same encoder is illegal.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(waitForFence:))]
        #[unsafe(method_family = none)]
        fn wait_for_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
        );

        /// Declares that `resource` may be accessed by the encoder through an argument buffer.
        ///
        /// For tracked resources, this protects against data hazards. Call it before encoding any
        /// dispatch that may access the resource through an argument buffer. Before iOS 13 and
        /// macOS 10.15 it does not protect against data hazards; use fences there.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(useResource:usage:))]
        #[unsafe(method_family = none)]
        fn use_resource(
            &self,
            resource: &ProtocolObject<dyn MTLResource>,
            usage: MTLResourceUsage,
        );

        /// Declares that the resources allocated from `heap` may be read by the encoder through an
        /// argument buffer.
        ///
        /// For tracked heaps, this protects against data hazards. Call it before encoding any
        /// dispatch that may access those resources through an argument buffer. It may decompress
        /// all color attachments allocated from the heap, so prefer
        /// [`use_resource`](Self::use_resource) with read-only usage for color attachments. Before
        /// iOS 13 and macOS 10.15 it does not protect against data hazards; use fences there.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(useHeap:))]
        #[unsafe(method_family = none)]
        fn use_heap(
            &self,
            heap: &ProtocolObject<dyn MTLHeap>,
        );

        /// Runs the commands of an indirect command buffer with an execution range that Metal
        /// reads from a buffer.
        ///
        /// The device reads a
        /// [`MTLIndirectCommandBufferExecutionRange`](crate::MTLIndirectCommandBufferExecutionRange)
        /// from `indirect_range_buffer` at the byte offset `indirect_buffer_offset`, which must be
        /// a multiple of 4. The same indirect command buffer can run any number of times within the
        /// same encoder.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        #[unsafe(method(executeCommandsInBuffer:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn execute_commands_in_buffer_indirect(
            &self,
            icb: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
            indirect_range_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Encodes a barrier between the kernels already dispatched in a concurrent encoder and any
        /// subsequent ones, for the resource types in `scope`.
        ///
        /// All dispatches in the encoder complete and their side effects become visible to
        /// subsequent dispatches in that encoder. On a serial encoder the barrier is allowed but
        /// ignored.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(memoryBarrierWithScope:))]
        #[unsafe(method_family = none)]
        fn memory_barrier_with_scope(
            &self,
            scope: MTLBarrierScope,
        );

        /// Samples hardware counters at this point in the compute encoder and stores the sample
        /// into `sample_buffer` at `sample_index`.
        ///
        /// When `barrier` is `true`, Metal inserts a barrier before taking the sample, so all work
        /// encoded before it in this encoder completes first (work in other encoders is not
        /// isolated). This gives more repeatable counter results but may reduce performance.
        /// When `barrier` is `false`, the sample may be taken concurrently with other operations in
        /// this encoder.
        ///
        /// On devices that don't support
        /// [`MTLCounterSamplingPoint::AtDispatchBoundary`](crate::MTLCounterSamplingPoint::AtDispatchBoundary),
        /// this method is unavailable and generates an error if called.
        ///
        /// Availability: macOS 10.15+, iOS 14.0+
        #[unsafe(method(sampleCountersInBuffer:atSampleIndex:withBarrier:))]
        #[unsafe(method_family = none)]
        fn sample_counters_in_buffer(
            &self,
            sample_buffer: &ProtocolObject<dyn MTLCounterSampleBuffer>,
            sample_index: usize,
            barrier: bool,
        );
    }
);

/// Slice- and range-based compute commands for [`MTLComputeCommandEncoder`].
///
/// Bulk binding methods panic unless each input slice length equals the
/// binding range length, preventing Metal from reading beyond the slices
/// passed across FFI. Methods with an explicit `count` derive it from the
/// corresponding slice.
pub trait MTLComputeCommandEncoderExt: MTLComputeCommandEncoder + Message {
    /// Copies `bytes` into the buffer bind point `index`, replacing any buffer bound there.
    ///
    /// Availability: macOS 10.11+, iOS 8.3+
    fn set_bytes(
        &self,
        bytes: &[u8],
        index: usize,
    ) where
        Self: Sized,
    {
        unsafe {
            let _: () = msg_send![self, setBytes: bytes.as_ptr().cast::<c_void>(), length: bytes.len(), atIndex: index];
        }
    }

    /// Copies `bytes` into the buffer bind point `index` with an attribute stride.
    ///
    /// Only call this when the buffer is part of the stage input descriptor and its stride is
    /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    fn set_bytes_with_attribute_stride(
        &self,
        bytes: &[u8],
        stride: usize,
        index: usize,
    ) where
        Self: Sized,
    {
        unsafe {
            let _: () = msg_send![
                self,
                setBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                attributeStride: stride,
                atIndex: index
            ];
        }
    }

    /// Sets global buffers for all compute kernels over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets` and `range` have the same length.
    fn set_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        let ptr = opt_ref_slice_as_ptr(buffers);
        unsafe { msg_send![self, setBuffers: ptr, offsets: offsets.as_ptr(), withRange: range] }
    }

    /// Sets kernel buffers with offsets and attribute strides over the bind point `range`.
    ///
    /// Only call this when at least one buffer is part of the stage input descriptor; the
    /// others must use [`MTL_ATTRIBUTE_STRIDE_STATIC`](crate::MTL_ATTRIBUTE_STRIDE_STATIC).
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, `strides` and `range` have the same length.
    fn set_buffers_with_attribute_strides(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        strides: &[usize],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        assert_eq!(buffers.len(), strides.len(), "buffers and strides must have equal lengths");
        let range = checked_range(range, buffers.len());
        let ptr = opt_ref_slice_as_ptr(buffers);
        unsafe {
            msg_send![
                self,
                setBuffers: ptr,
                offsets: offsets.as_ptr(),
                attributeStrides: strides.as_ptr(),
                withRange: range
            ]
        }
    }

    /// Sets visible function tables over the buffer index `range`.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_visible_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = checked_range(range, tables.len());
        let ptr = opt_ref_slice_as_ptr(tables);
        unsafe { msg_send![self, setVisibleFunctionTables: ptr, withBufferRange: range] }
    }

    /// Sets intersection function tables over the buffer index `range`.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_intersection_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = checked_range(range, tables.len());
        let ptr = opt_ref_slice_as_ptr(tables);
        unsafe { msg_send![self, setIntersectionFunctionTables: ptr, withBufferRange: range] }
    }

    /// Sets global textures for all compute kernels over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = checked_range(range, textures.len());
        let ptr = opt_ref_slice_as_ptr(textures);
        unsafe { msg_send![self, setTextures: ptr, withRange: range] }
    }

    /// Sets global samplers for all compute kernels over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = checked_range(range, samplers.len());
        let ptr = opt_ref_slice_as_ptr(samplers);
        unsafe { msg_send![self, setSamplerStates: ptr, withRange: range] }
    }

    /// Sets global samplers for all compute kernels over the bind point `range`, overriding
    /// their level-of-detail clamp values.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers`, `lod_min_clamps`, `lod_max_clamps` and `range` have the same
    /// length.
    fn set_sampler_states_with_lods(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        lod_min_clamps: &[f32],
        lod_max_clamps: &[f32],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_eq!(samplers.len(), lod_min_clamps.len(), "samplers and minimum LODs must have equal lengths");
        assert_eq!(samplers.len(), lod_max_clamps.len(), "samplers and maximum LODs must have equal lengths");
        let range = checked_range(range, samplers.len());
        let ptr = opt_ref_slice_as_ptr(samplers);
        unsafe {
            msg_send![
                self,
                setSamplerStates: ptr,
                lodMinClamps: lod_min_clamps.as_ptr(),
                lodMaxClamps: lod_max_clamps.as_ptr(),
                withRange: range
            ]
        }
    }

    /// Runs the commands of `icb` in `execution_range`.
    ///
    /// The same indirect command buffer can run any number of times within the same encoder.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
    ///
    /// # Panics
    ///
    /// Panics if `execution_range.start` exceeds `execution_range.end`.
    fn execute_commands_in_buffer(
        &self,
        icb: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        execution_range: Range<usize>,
    ) where
        Self: Sized,
    {
        unsafe {
            let _: () = msg_send![
                self,
                executeCommandsInBuffer: icb,
                withRange: NSRange::from(execution_range)
            ];
        }
    }

    /// Declares that `resources` may be accessed by the encoder through an argument buffer.
    ///
    /// For tracked resources, this protects against data hazards. Call it before encoding any
    /// dispatch that may access the resources through an argument buffer. Before iOS 13 and
    /// macOS 10.15 it does not protect against data hazards; use fences there.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    fn use_resources(
        &self,
        resources: &[&ProtocolObject<dyn MTLResource>],
        usage: MTLResourceUsage,
    ) where
        Self: Sized,
    {
        let ptr = ref_slice_as_ptr(resources);
        unsafe { msg_send![self, useResources: ptr, count: resources.len(), usage: usage] }
    }

    /// Declares that the resources allocated from `heaps` may be read by the encoder through an
    /// argument buffer.
    ///
    /// See [`MTLComputeCommandEncoder::use_heap`] for the hazard-tracking and color-attachment
    /// caveats.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    fn use_heaps(
        &self,
        heaps: &[&ProtocolObject<dyn MTLHeap>],
    ) where
        Self: Sized,
    {
        let ptr = ref_slice_as_ptr(heaps);
        unsafe { msg_send![self, useHeaps: ptr, count: heaps.len()] }
    }

    /// Encodes a barrier between the kernels already dispatched in a concurrent encoder and any
    /// subsequent ones, for `resources`.
    ///
    /// All dispatches in the encoder complete and their side effects on `resources` become
    /// visible to subsequent dispatches in that encoder. On a serial encoder the barrier is
    /// allowed but ignored.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    fn memory_barrier_with_resources(
        &self,
        resources: &[&ProtocolObject<dyn MTLResource>],
    ) where
        Self: Sized,
    {
        let ptr = ref_slice_as_ptr(resources);
        unsafe { msg_send![self, memoryBarrierWithResources: ptr, count: resources.len()] }
    }
}

impl<T: MTLComputeCommandEncoder + Message> MTLComputeCommandEncoderExt for T {}

#[cfg(test)]
mod tests {
    use core::mem::{align_of, size_of};

    use crate::{
        MTLDispatchThreadgroupsIndirectArguments, MTLDispatchThreadsIndirectArguments,
        MTLStageInRegionIndirectArguments,
    };

    #[test]
    fn indirect_argument_structs_match_metal_abi() {
        assert_eq!(size_of::<MTLDispatchThreadgroupsIndirectArguments>(), 12);
        assert_eq!(size_of::<MTLDispatchThreadsIndirectArguments>(), 24);
        assert_eq!(size_of::<MTLStageInRegionIndirectArguments>(), 24);
        assert_eq!(align_of::<MTLDispatchThreadgroupsIndirectArguments>(), 4);
        assert_eq!(align_of::<MTLDispatchThreadsIndirectArguments>(), 4);
        assert_eq!(align_of::<MTLStageInRegionIndirectArguments>(), 4);
    }
}
