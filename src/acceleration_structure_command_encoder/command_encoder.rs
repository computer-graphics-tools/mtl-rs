use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};

use crate::{
    MTLAccelerationStructure, MTLAccelerationStructureDescriptor, MTLAccelerationStructureRefitOptions, MTLBuffer,
    MTLCommandEncoder, MTLCounterSampleBuffer, MTLDataType, MTLFence, MTLHeap, MTLResource, MTLResourceUsage,
    util::ref_slice_as_ptr,
};

extern_protocol!(
    /// Command encoder for building, refitting, copying, and compacting acceleration structures.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructurecommandencoder?language=objc)
    pub unsafe trait MTLAccelerationStructureCommandEncoder: MTLCommandEncoder {
        /// Encodes an acceleration structure build into the command buffer.
        ///
        /// All bottom-level acceleration structure builds must have completed before a top-level acceleration
        /// structure build may begin. The resulting acceleration structure will not retain any references to
        /// the input vertex buffer, instance buffer, etc.
        ///
        /// The build will not be completed until the command buffer has been committed and finished
        /// executing. However, it is safe to encode ray tracing work against the acceleration structure as
        /// long as the command buffers are scheduled and synchronized such that the command buffer will have
        /// completed by the time the ray tracing starts.
        ///
        /// The acceleration structure and scratch buffer must be at least the size returned by
        /// [`acceleration_structure_sizes_with_descriptor`](crate::MTLDevice::acceleration_structure_sizes_with_descriptor)
        /// for `descriptor`.
        ///
        /// # Arguments
        ///
        /// - `acceleration_structure`: Acceleration structure storage to build into.
        /// - `descriptor`: Object describing the acceleration structure to build.
        /// - `scratch_buffer`: Scratch buffer to use while building the acceleration structure. The contents may
        ///   be overwritten and are undefined after the build has started/completed.
        /// - `scratch_buffer_offset`: Offset into the scratch buffer.
        #[unsafe(method(buildAccelerationStructure:descriptor:scratchBuffer:scratchBufferOffset:))]
        #[unsafe(method_family = none)]
        fn build(
            &self,
            acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            descriptor: &MTLAccelerationStructureDescriptor,
            scratch_buffer: &ProtocolObject<dyn MTLBuffer>,
            scratch_buffer_offset: usize,
        );

        /// Encodes an acceleration structure refit into the command buffer.
        ///
        /// Refitting can be used to update the acceleration structure when geometry changes and is much
        /// faster than rebuilding from scratch. However, the quality of the acceleration structure and the
        /// subsequent ray tracing performance will degrade depending on how much the geometry changes.
        ///
        /// Refitting can not be used after certain changes, such as adding or removing geometry. Acceleration
        /// structures can be refit in place by specifying the same source and destination acceleration
        /// structures or by passing `None` as the destination. If the source and destination acceleration
        /// structures are not the same, they must not overlap in memory.
        ///
        /// The destination acceleration structure must be at least as large as the source acceleration
        /// structure, unless the source acceleration structure has been compacted, in which case the
        /// destination must be at least as large as the compacted size of the source.
        ///
        /// The scratch buffer must be at least the size returned by
        /// [`acceleration_structure_sizes_with_descriptor`](crate::MTLDevice::acceleration_structure_sizes_with_descriptor)
        /// for `descriptor`.
        ///
        /// # Arguments
        ///
        /// - `source_acceleration_structure`: Acceleration structure to copy from.
        /// - `descriptor`: Object describing the acceleration structure to build.
        /// - `destination_acceleration_structure`: Acceleration structure to copy to.
        /// - `scratch_buffer`: Scratch buffer to use while refitting the acceleration structure. The contents may
        ///   be overwritten and are undefined after the refit has started/completed.
        /// - `scratch_buffer_offset`: Offset into the scratch buffer.
        #[unsafe(method(refitAccelerationStructure:descriptor:destination:scratchBuffer:scratchBufferOffset:))]
        #[unsafe(method_family = none)]
        fn refit(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            descriptor: &MTLAccelerationStructureDescriptor,
            destination_acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            scratch_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            scratch_buffer_offset: usize,
        );

        /// Encodes an acceleration structure refit of the elements selected by `options` into the command
        /// buffer.
        ///
        /// Behaves like [`refit`][Self::refit], with `options` specifying the elements of the acceleration
        /// structure to refit.
        ///
        /// # Arguments
        ///
        /// - `source_acceleration_structure`: Acceleration structure to copy from.
        /// - `descriptor`: Object describing the acceleration structure to build.
        /// - `destination_acceleration_structure`: Acceleration structure to copy to.
        /// - `scratch_buffer`: Scratch buffer to use while refitting the acceleration structure. The contents may
        ///   be overwritten and are undefined after the refit has started/completed.
        /// - `scratch_buffer_offset`: Offset into the scratch buffer.
        /// - `options`: Options specifying the elements of the acceleration structure to refit.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(refitAccelerationStructure:descriptor:destination:scratchBuffer:scratchBufferOffset:options:))]
        #[unsafe(method_family = none)]
        fn refit_with_options(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            descriptor: &MTLAccelerationStructureDescriptor,
            destination_acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            scratch_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            scratch_buffer_offset: usize,
            options: MTLAccelerationStructureRefitOptions,
        );

        /// Copies an acceleration structure.
        ///
        /// The source and destination acceleration structures must not overlap in memory. If this is a
        /// top-level acceleration structure, references to bottom-level acceleration structures will be
        /// preserved.
        ///
        /// The destination acceleration structure must be at least as large as the source acceleration
        /// structure, unless the source acceleration structure has been compacted, in which case the
        /// destination must be at least as large as the compacted size of the source.
        #[unsafe(method(copyAccelerationStructure:toAccelerationStructure:))]
        #[unsafe(method_family = none)]
        fn copy(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            destination_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
        );

        /// Computes the compacted size for an acceleration structure and writes it into a buffer.
        ///
        /// This size is potentially smaller than the source acceleration structure. To perform compaction,
        /// read this size from the buffer once the command buffer has completed and use it to allocate a
        /// smaller acceleration structure. Then create another encoder and call
        /// [`copy_and_compact`][Self::copy_and_compact].
        ///
        /// # Arguments
        ///
        /// - `acceleration_structure`: Source acceleration structure.
        /// - `buffer`: Destination size buffer. The compacted size is written as a 32-bit unsigned integer
        ///   representing the compacted size in bytes.
        /// - `offset`: Offset into the size buffer.
        #[unsafe(method(writeCompactedAccelerationStructureSize:toBuffer:offset:))]
        #[unsafe(method_family = none)]
        fn write_compacted_size(
            &self,
            acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
        );

        /// Computes the compacted size for an acceleration structure and writes it into a buffer as a value
        /// of `size_data_type`.
        ///
        /// This size is potentially smaller than the source acceleration structure. To perform compaction,
        /// read this size from the buffer once the command buffer has completed and use it to allocate a
        /// smaller acceleration structure. Then create another encoder and call
        /// [`copy_and_compact`][Self::copy_and_compact].
        ///
        /// # Arguments
        ///
        /// - `acceleration_structure`: Source acceleration structure.
        /// - `buffer`: Destination size buffer. The compacted size in bytes is written as either a 32-bit or
        ///   64-bit unsigned integer depending on `size_data_type`.
        /// - `offset`: Offset into the size buffer.
        /// - `size_data_type`: Data type of the size to write into the buffer. Must be either
        ///   [`MTLDataType::UINT`] (32-bit) or [`MTLDataType::ULONG`] (64-bit).
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(writeCompactedAccelerationStructureSize:toBuffer:offset:sizeDataType:))]
        #[unsafe(method_family = none)]
        fn write_compacted_size_with_data_type(
            &self,
            acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            size_data_type: MTLDataType,
        );

        /// Copies and compacts an acceleration structure.
        ///
        /// The source and destination acceleration structures must not overlap in memory. If this is a
        /// top-level acceleration structure, references to bottom-level acceleration structures will be
        /// preserved.
        ///
        /// The destination acceleration structure must be at least as large as the compacted size of the
        /// source acceleration structure, which is computed by
        /// [`write_compacted_size`][Self::write_compacted_size].
        #[unsafe(method(copyAndCompactAccelerationStructure:toAccelerationStructure:))]
        #[unsafe(method_family = none)]
        fn copy_and_compact(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            destination_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
        );

        /// Updates the fence to capture all GPU work so far enqueued by this encoder.
        ///
        /// The fence is updated at build submission to maintain global order and prevent deadlock. Drivers
        /// may delay fence updates until the end of the encoder. Drivers may also wait on fences at the
        /// beginning of an encoder. It is therefore illegal to wait on a fence after it has been updated in
        /// the same encoder.
        #[unsafe(method(updateFence:))]
        #[unsafe(method_family = none)]
        fn update_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
        );

        /// Prevents further GPU work until the fence is reached.
        ///
        /// The fence is evaluated at build submission to maintain global order and prevent deadlock. Drivers
        /// may delay fence updates until the end of the encoder. Drivers may also wait on fences at the
        /// beginning of an encoder. It is therefore illegal to wait on a fence after it has been updated in
        /// the same encoder.
        #[unsafe(method(waitForFence:))]
        #[unsafe(method_family = none)]
        fn wait_for_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
        );

        /// Declares that a resource may be accessed by the command encoder through an argument buffer.
        ///
        /// For tracked resources, this method protects against data hazards. This method must be called
        /// before encoding any acceleration structure commands which may access the resource through an
        /// argument buffer.
        ///
        /// Prior to iOS 13 and macOS 10.15, this method does not protect against data hazards. If you are
        /// deploying to older versions of macOS or iOS, use fences to ensure data hazards are resolved.
        #[unsafe(method(useResource:usage:))]
        #[unsafe(method_family = none)]
        fn use_resource(
            &self,
            resource: &ProtocolObject<dyn MTLResource>,
            usage: MTLResourceUsage,
        );

        /// Declares that the resources allocated from a heap may be accessed as read-only by the encoder
        /// through an argument buffer.
        ///
        /// For tracked heaps, this method protects against data hazards. This method must be called before
        /// encoding any acceleration structure commands which may access the resources allocated from the
        /// heap through an argument buffer. This method may cause all of the color attachments allocated from
        /// the heap to become decompressed. Therefore, it is recommended that
        /// [`use_resource`][Self::use_resource] or
        /// [`use_resources`][MTLAccelerationStructureCommandEncoderExt::use_resources] be used for color
        /// attachments instead, with a minimal (i.e. read-only) usage.
        ///
        /// Prior to iOS 13 and macOS 10.15, this method does not protect against data hazards. If you are
        /// deploying to older versions of macOS or iOS, use fences to ensure data hazards are resolved.
        #[unsafe(method(useHeap:))]
        #[unsafe(method_family = none)]
        fn use_heap(
            &self,
            heap: &ProtocolObject<dyn MTLHeap>,
        );

        /// Samples hardware counters at this point in the acceleration structure encoder and stores the
        /// counter sample into the sample buffer at the specified index.
        ///
        /// # Arguments
        ///
        /// - `sample_buffer`: The sample buffer to sample into.
        /// - `sample_index`: The index into the counter buffer to write the sample.
        /// - `barrier`: Insert a barrier before taking the sample. Passing `true` will ensure that all work
        ///   encoded before this operation in the encoder is complete but does not isolate the work with respect
        ///   to other encoders. Passing `false` will allow the sample to be taken concurrently with other
        ///   operations in this encoder. In general, passing `true` will lead to more repeatable counter results
        ///   but may negatively impact performance. Passing `false` will generally be higher performance but
        ///   counter results may not be repeatable.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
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

/// Slice-taking methods of [`MTLAccelerationStructureCommandEncoder`].
pub trait MTLAccelerationStructureCommandEncoderExt: MTLAccelerationStructureCommandEncoder + Message {
    /// Declares that an array of resources may be accessed through an argument buffer by the command encoder.
    ///
    /// For tracked resources, this method protects against data hazards. This method must be called before
    /// encoding any acceleration structure commands which may access the resources through an argument
    /// buffer.
    ///
    /// Prior to iOS 13 and macOS 10.15, this method does not protect against data hazards. If you are
    /// deploying to older versions of macOS or iOS, use fences to ensure data hazards are resolved.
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

    /// Declares that the resources allocated from an array of heaps may be accessed as read-only by the
    /// encoder through an argument buffer.
    ///
    /// For tracked heaps, this method protects against data hazards. This method must be called before
    /// encoding any acceleration structure commands which may access the resources allocated from the heaps
    /// through an argument buffer. This method may cause all of the color attachments allocated from the
    /// heaps to become decompressed. Therefore, it is recommended that
    /// [`use_resource`][MTLAccelerationStructureCommandEncoder::use_resource] or
    /// [`use_resources`][Self::use_resources] be used for color attachments instead, with a minimal (i.e.
    /// read-only) usage.
    ///
    /// Prior to iOS 13 and macOS 10.15, this method does not protect against data hazards. If you are
    /// deploying to older versions of macOS or iOS, use fences to ensure data hazards are resolved.
    fn use_heaps(
        &self,
        heaps: &[&ProtocolObject<dyn MTLHeap>],
    ) where
        Self: Sized,
    {
        let ptr = ref_slice_as_ptr(heaps);
        unsafe { msg_send![self, useHeaps: ptr, count: heaps.len()] }
    }
}

impl<T: MTLAccelerationStructureCommandEncoder + Message> MTLAccelerationStructureCommandEncoderExt for T {}
