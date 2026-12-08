use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};
use objc2_foundation::NSRange;

use crate::*;

extern_protocol!(
    /// Encodes a compute pass and other memory operations into a command buffer.
    ///
    /// Use this encoder to encode a compute pass into [`MTL4CommandBuffer`] instances, as well as commands
    /// that copy and modify the underlying memory of various Metal resources, and commands that build or refit
    /// acceleration structures.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4computecommandencoder?language=objc)
    pub unsafe trait MTL4ComputeCommandEncoder: MTL4CommandEncoder {
        /// Returns a bitmask of the shader stages on which the commands currently in this encoder operate.
        ///
        /// Metal updates this value as you encode commands: it sets [`MTLStages::Dispatch`] if the encoder contains
        /// any commands that dispatch a compute kernel, [`MTLStages::Blit`] if it contains any commands that copy or
        /// modify buffers, textures, or indirect command buffers, and [`MTLStages::AccelerationStructure`] if it
        /// contains any commands that build, copy, or refit acceleration structures.
        #[unsafe(method(stages))]
        #[unsafe(method_family = none)]
        fn stages(&self) -> MTLStages;

        /// Configures this encoder with a compute pipeline state that applies to your subsequent dispatch commands.
        #[unsafe(method(setComputePipelineState:))]
        #[unsafe(method_family = none)]
        fn set_compute_pipeline_state(
            &self,
            state: &ProtocolObject<dyn MTLComputePipelineState>,
        );

        /// Configures the size of a threadgroup memory buffer for a threadgroup argument in the compute shader
        /// function.
        ///
        /// `length` is the size of the threadgroup memory in bytes; use a multiple of 16 bytes. `index` corresponds
        /// to the index of the argument you annotate with attribute `[[threadgroup(index)]]` in the shader function.
        #[unsafe(method(setThreadgroupMemoryLength:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_threadgroup_memory_length(
            &self,
            length: usize,
            index: usize,
        );

        /// Specifies the size, in pixels, of imageblock data in tile memory.
        #[unsafe(method(setImageblockWidth:height:))]
        #[unsafe(method_family = none)]
        fn set_imageblock_size(
            &self,
            width: usize,
            height: usize,
        );

        /// Encodes a compute dispatch command using an arbitrarily-sized grid.
        ///
        /// `threads_per_grid` is the number of threads in the grid, and `threads_per_threadgroup` the number of
        /// threads in one threadgroup, in each dimension.
        #[unsafe(method(dispatchThreads:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn dispatch_threads(
            &self,
            threads_per_grid: MTLSize,
            threads_per_threadgroup: MTLSize,
        );

        /// Encodes a compute dispatch command with a grid that aligns to threadgroup boundaries.
        ///
        /// `threadgroups_per_grid` is the number of threadgroups in the grid, and `threads_per_threadgroup` the
        /// number of threads in one threadgroup, in each dimension.
        #[unsafe(method(dispatchThreadgroups:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn dispatch_threadgroups(
            &self,
            threadgroups_per_grid: MTLSize,
            threads_per_threadgroup: MTLSize,
        );

        /// Encodes a compute dispatch command with a grid that aligns to threadgroup boundaries, reading the
        /// threadgroups-per-grid counts from a buffer.
        ///
        /// This lets you calculate the grid size in the GPU timeline from a shader function, enabling GPU-driven
        /// workflows. `indirect_buffer` is the GPU address of an [`MTLBuffer`] whose contents match the layout of
        /// [`MTLDispatchThreadgroupsIndirectArguments`]; the address requires 4-byte alignment.
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the buffer that `indirect_buffer` references.
        #[unsafe(method(dispatchThreadgroupsWithIndirectBuffer:threadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn dispatch_threadgroups_indirect(
            &self,
            indirect_buffer: MTLGPUAddress,
            threads_per_threadgroup: MTLSize,
        );

        /// Encodes a compute dispatch command with an arbitrarily sized grid, reading its arguments from a buffer.
        ///
        /// `indirect_buffer` is the GPU address of an [`MTLBuffer`] whose contents match the layout of
        /// [`MTLDispatchThreadsIndirectArguments`]; the address requires 4-byte alignment.
        #[unsafe(method(dispatchThreadsWithIndirectBuffer:))]
        #[unsafe(method_family = none)]
        fn dispatch_threads_indirect(
            &self,
            indirect_buffer: MTLGPUAddress,
        );

        /// Encodes a command that executes commands from an indirect command buffer, reading the execution range
        /// from a buffer.
        ///
        /// This lets you calculate the span of commands Metal executes in the GPU timeline, enabling GPU-driven
        /// workflows. `indirect_range_buffer` is the GPU address of an [`MTLBuffer`] whose contents match the layout
        /// of [`MTLIndirectCommandBufferExecutionRange`]; the address requires 4-byte alignment.
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the buffer that `indirect_range_buffer` references.
        /// If `indirect_command_buffer` references any pipeline state objects, add them to a residency set in use
        /// when you commit the command buffer.
        #[unsafe(method(executeCommandsInBuffer:indirectBuffer:))]
        #[unsafe(method_family = none)]
        fn execute_commands_in_buffer_indirect(
            &self,
            indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
            indirect_range_buffer: MTLGPUAddress,
        );

        /// Encodes a command that copies data from a texture to another.
        ///
        /// `destination_texture` needs the same [`MTLTexture::pixel_format`] and [`MTLTexture::sample_count`] as
        /// `source_texture`.
        #[unsafe(method(copyFromTexture:toTexture:))]
        #[unsafe(method_family = none)]
        fn copy_all_surfaces_between_textures(
            &self,
            source_texture: &ProtocolObject<dyn MTLTexture>,
            destination_texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Encodes a command that copies slices of a texture to slices of another texture.
        ///
        /// Both textures need the same [`MTLTexture::pixel_format`] and [`MTLTexture::sample_count`], and neither
        /// may be [framebuffer-only](MTLTexture::is_framebuffer_only).
        ///
        /// # Arguments
        ///
        /// - `source_slice`, `destination_slice`: the first slice to copy from and to; pass `0` for textures that
        ///   aren't texture arrays or cube textures.
        /// - `source_level`, `destination_level`: the mipmap levels to copy from and to. The destination level
        ///   needs the same size as the source slice's mipmap at `source_level`.
        /// - `slice_count`, `level_count`: the number of slices and mipmap levels to copy. Each start plus its
        ///   count must not exceed the number of slices or levels in the corresponding texture.
        #[unsafe(method(copyFromTexture:sourceSlice:sourceLevel:toTexture:destinationSlice:destinationLevel:sliceCount:levelCount:))]
        #[unsafe(method_family = none)]
        fn copy_surfaces_between_textures(
            &self,
            source_texture: &ProtocolObject<dyn MTLTexture>,
            source_slice: usize,
            source_level: usize,
            destination_texture: &ProtocolObject<dyn MTLTexture>,
            destination_slice: usize,
            destination_level: usize,
            slice_count: usize,
            level_count: usize,
        );

        /// Encodes a command that copies image data from a region of a texture slice into a slice of another
        /// texture.
        ///
        /// Both textures need the same [`MTLTexture::pixel_format`] and [`MTLTexture::sample_count`], and neither
        /// may be [framebuffer-only](MTLTexture::is_framebuffer_only).
        ///
        /// # Arguments
        ///
        /// - `source_slice`, `destination_slice`: the slices to copy from and to; pass `0` for textures that
        ///   aren't texture arrays or cube textures.
        /// - `source_level`, `destination_level`: the mipmap levels to copy from and to.
        /// - `source_origin`, `destination_origin`: where the copy starts in each texture; assign `0` to each
        ///   dimension that isn't relevant to the texture.
        /// - `source_size`: the size of the region, in pixels; assign `1` to each dimension that isn't relevant.
        ///   For compressed pixel formats, use a multiple of the format's block size, clamped to the texture's edge.
        #[unsafe(method(copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:))]
        #[unsafe(method_family = none)]
        fn copy_from_texture_to_texture(
            &self,
            source_texture: &ProtocolObject<dyn MTLTexture>,
            source_slice: usize,
            source_level: usize,
            source_origin: MTLOrigin,
            source_size: MTLSize,
            destination_texture: &ProtocolObject<dyn MTLTexture>,
            destination_slice: usize,
            destination_level: usize,
            destination_origin: MTLOrigin,
        );

        /// Encodes a command that copies image data from a slice of a texture to a buffer.
        ///
        /// `source_texture` may not be [framebuffer-only](MTLTexture::is_framebuffer_only).
        ///
        /// # Arguments
        ///
        /// - `source_slice`: the slice to copy from; pass `0` if the texture isn't a texture array or cube texture.
        /// - `source_level`: the mipmap level to copy from.
        /// - `source_origin`: where the copy starts; assign `0` to each dimension that isn't relevant.
        /// - `source_size`: the size of the region, in pixels; assign `1` to each dimension that isn't relevant.
        ///   For compressed pixel formats, use a multiple of the format's block size, clamped to the texture's edge.
        /// - `destination_offset`: the byte offset in `destination_buffer`; a multiple of the source pixel size.
        /// - `destination_bytes_per_row`: the stride between rows, a multiple of the source pixel size and at most
        ///   the pixel size times the largest width the texture type allows. For compressed formats, the stride
        ///   between the starts of two block rows.
        /// - `destination_bytes_per_image`: the stride between 2D images of a 3D texture, a multiple of the source
        ///   pixel size; `0` if `source_size.depth` is `1`.
        #[unsafe(method(copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toBuffer:destinationOffset:destinationBytesPerRow:destinationBytesPerImage:))]
        #[unsafe(method_family = none)]
        fn copy_from_texture_to_buffer(
            &self,
            source_texture: &ProtocolObject<dyn MTLTexture>,
            source_slice: usize,
            source_level: usize,
            source_origin: MTLOrigin,
            source_size: MTLSize,
            destination_buffer: &ProtocolObject<dyn MTLBuffer>,
            destination_offset: usize,
            destination_bytes_per_row: usize,
            destination_bytes_per_image: usize,
        );

        /// Encodes a command that copies image data from a slice of a texture to a buffer, with options for
        /// special texture formats.
        ///
        /// The arguments match [`copy_from_texture_to_buffer`](Self::copy_from_texture_to_buffer). For a combined
        /// depth/stencil source, set `options` to either [`MTLBlitOption::DEPTH_FROM_DEPTH_STENCIL`] or
        /// [`MTLBlitOption::STENCIL_FROM_DEPTH_STENCIL`], but not both. For a PVRTC source, set it to
        /// [`MTLBlitOption::ROW_LINEAR_PVRTC`].
        #[unsafe(method(copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toBuffer:destinationOffset:destinationBytesPerRow:destinationBytesPerImage:options:))]
        #[unsafe(method_family = none)]
        fn copy_from_texture_to_buffer_with_options(
            &self,
            source_texture: &ProtocolObject<dyn MTLTexture>,
            source_slice: usize,
            source_level: usize,
            source_origin: MTLOrigin,
            source_size: MTLSize,
            destination_buffer: &ProtocolObject<dyn MTLBuffer>,
            destination_offset: usize,
            destination_bytes_per_row: usize,
            destination_bytes_per_image: usize,
            options: MTLBlitOption,
        );

        /// Encodes a command that copies `size` bytes from one buffer into another.
        #[unsafe(method(copyFromBuffer:sourceOffset:toBuffer:destinationOffset:size:))]
        #[unsafe(method_family = none)]
        fn copy_from_buffer_to_buffer(
            &self,
            source_buffer: &ProtocolObject<dyn MTLBuffer>,
            source_offset: usize,
            destination_buffer: &ProtocolObject<dyn MTLBuffer>,
            destination_offset: usize,
            size: usize,
        );

        /// Encodes a command that copies image data from a buffer into a texture.
        ///
        /// `destination_texture` may not be [framebuffer-only](MTLTexture::is_framebuffer_only) or use a combined
        /// depth/stencil pixel format.
        ///
        /// # Arguments
        ///
        /// - `source_offset`: the byte offset in `source_buffer`; a multiple of the destination pixel size.
        /// - `source_bytes_per_row`: the stride between rows, a multiple of the destination pixel size and at most
        ///   the pixel size times the largest width the texture type allows. For compressed formats, the stride
        ///   between the starts of two block rows.
        /// - `source_bytes_per_image`: the stride between 2D images of a 3D texture, a multiple of the destination
        ///   pixel size; `0` if `source_size.depth` is `1`.
        /// - `source_size`: the size of the destination region, in pixels; assign `1` to each dimension that isn't
        ///   relevant. For compressed formats, use a multiple of the block size, clamped to the texture's edge.
        /// - `destination_slice`: the slice to copy to; pass `0` if the texture isn't a texture array or cube texture.
        /// - `destination_level`: the mipmap level to copy to.
        /// - `destination_origin`: where the copy starts; assign `0` to each dimension that isn't relevant.
        #[unsafe(method(copyFromBuffer:sourceOffset:sourceBytesPerRow:sourceBytesPerImage:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:))]
        #[unsafe(method_family = none)]
        fn copy_from_buffer_to_texture(
            &self,
            source_buffer: &ProtocolObject<dyn MTLBuffer>,
            source_offset: usize,
            source_bytes_per_row: usize,
            source_bytes_per_image: usize,
            source_size: MTLSize,
            destination_texture: &ProtocolObject<dyn MTLTexture>,
            destination_slice: usize,
            destination_level: usize,
            destination_origin: MTLOrigin,
        );

        /// Encodes a command that copies image data from a buffer into a texture, with options for special
        /// texture formats.
        ///
        /// The arguments match [`copy_from_buffer_to_texture`](Self::copy_from_buffer_to_texture). For a combined
        /// depth/stencil destination, set `options` to either [`MTLBlitOption::DEPTH_FROM_DEPTH_STENCIL`] or
        /// [`MTLBlitOption::STENCIL_FROM_DEPTH_STENCIL`], but not both. For a PVRTC destination, set it to
        /// [`MTLBlitOption::ROW_LINEAR_PVRTC`].
        #[unsafe(method(copyFromBuffer:sourceOffset:sourceBytesPerRow:sourceBytesPerImage:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:options:))]
        #[unsafe(method_family = none)]
        fn copy_from_buffer_to_texture_with_options(
            &self,
            source_buffer: &ProtocolObject<dyn MTLBuffer>,
            source_offset: usize,
            source_bytes_per_row: usize,
            source_bytes_per_image: usize,
            source_size: MTLSize,
            destination_texture: &ProtocolObject<dyn MTLTexture>,
            destination_slice: usize,
            destination_level: usize,
            destination_origin: MTLOrigin,
            options: MTLBlitOption,
        );

        /// Encodes a command that copies a slice of the data plane of a tensor into a slice of the data plane of
        /// another tensor.
        ///
        /// If the tensors aren't aliasable, this command applies a reshape operation. Each origin holds per-dimension
        /// element offsets to the first element of a slice, and each dimensions value holds per-dimension element
        /// counts of the slice. The first dimension of every origin and dimensions value must be byte aligned.
        #[unsafe(method(copyFromTensor:sourceOrigin:sourceDimensions:toTensor:destinationOrigin:destinationDimensions:))]
        #[unsafe(method_family = none)]
        fn copy_between_tensors(
            &self,
            source_tensor: &ProtocolObject<dyn MTLTensor>,
            source_origin: &MTLTensorExtents,
            source_dimensions: &MTLTensorExtents,
            destination_tensor: &ProtocolObject<dyn MTLTensor>,
            destination_origin: &MTLTensorExtents,
            destination_dimensions: &MTLTensorExtents,
        );

        /// Encodes a command that copies a slice of a plane of a tensor into a slice of a plane of another tensor.
        ///
        /// If the tensors aren't aliasable, this command applies a reshape operation. For auxiliary planes, specify
        /// origins and dimensions in plane coordinates by applying the plane's block factors. The first dimension
        /// of every origin and dimensions value must be byte aligned.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(copyFromTensor:sourceOrigin:sourceDimensions:sourcePlane:toTensor:destinationOrigin:destinationDimensions:destinationPlane:))]
        #[unsafe(method_family = none)]
        fn copy_between_tensor_planes(
            &self,
            source_tensor: &ProtocolObject<dyn MTLTensor>,
            source_origin: &MTLTensorExtents,
            source_dimensions: &MTLTensorExtents,
            source_plane: MTLTensorPlaneType,
            destination_tensor: &ProtocolObject<dyn MTLTensor>,
            destination_origin: &MTLTensorExtents,
            destination_dimensions: &MTLTensorExtents,
            destination_plane: MTLTensorPlaneType,
        );

        /// Encodes a command that generates mipmaps for a texture from the base mipmap level up to the highest
        /// mipmap level.
        ///
        /// The texture needs a [`MTLTexture::mipmap_level_count`] greater than `1` and a color-renderable or
        /// color-filterable [`MTLTexture::pixel_format`].
        #[unsafe(method(generateMipmapsForTexture:))]
        #[unsafe(method_family = none)]
        fn generate_mipmaps_for_texture(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Encodes a command that modifies the contents of a texture to improve the performance of GPU accesses
        /// to it.
        ///
        /// This may affect the performance of CPU accesses, but the data the CPU retrieves stays consistent.
        /// Typically use it for textures the GPU accesses for an extended period, and for textures with
        /// [`MTLStorageMode::SHARED`] or [`MTLStorageMode::MANAGED`] storage.
        #[unsafe(method(optimizeContentsForGPUAccess:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_gpu_access(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Encodes a command that improves the performance of GPU accesses to one slice and mipmap level of a
        /// texture.
        ///
        /// See [`optimize_contents_for_gpu_access`](Self::optimize_contents_for_gpu_access).
        #[unsafe(method(optimizeContentsForGPUAccess:slice:level:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_gpu_access_slice_level(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            slice: usize,
            level: usize,
        );

        /// Encodes a command that modifies the contents of a texture to improve the performance of CPU accesses
        /// to it.
        ///
        /// This may affect the performance of GPU accesses, but the data the GPU retrieves stays consistent.
        /// Typically use it for textures the CPU accesses for an extended period, and for textures with
        /// [`MTLStorageMode::SHARED`] or [`MTLStorageMode::MANAGED`] storage.
        #[unsafe(method(optimizeContentsForCPUAccess:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_cpu_access(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Encodes a command that improves the performance of CPU accesses to one slice and mipmap level of a
        /// texture.
        ///
        /// See [`optimize_contents_for_cpu_access`](Self::optimize_contents_for_cpu_access).
        #[unsafe(method(optimizeContentsForCPUAccess:slice:level:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_cpu_access_slice_level(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            slice: usize,
            level: usize,
        );

        /// Sets the argument table for the compute shader stage, or clears it with `None`.
        ///
        /// Metal snapshots the resources in the table when you encode dispatch or execute commands, and makes the
        /// snapshot available to the compute function of the current pipeline state.
        #[unsafe(method(setArgumentTable:))]
        #[unsafe(method_family = none)]
        fn set_argument_table(
            &self,
            argument_table: Option<&ProtocolObject<dyn MTL4ArgumentTable>>,
        );

        /// Encodes an acceleration structure build into the command buffer.
        ///
        /// Before you build an instance acceleration structure, make sure the builds of all its primitive
        /// acceleration structures are complete. The built structure doesn't retain references to the descriptor's
        /// input buffers, such as vertex or instance buffers.
        ///
        /// The build may continue until the command buffer completes; you can safely encode ray tracing work
        /// against the structure if the command buffer containing the build completes before that work starts.
        ///
        /// `acceleration_structure` and `scratch_buffer` need to be at least the sizes
        /// [`MTLDevice::acceleration_structure_sizes_with_descriptor`] reports for `descriptor`. Metal may
        /// overwrite the scratch buffer; treat its contents as undefined afterwards. Use an [`MTLResidencySet`] to
        /// mark residency of the scratch buffer and of every primitive acceleration structure you reference
        /// directly or indirectly.
        #[unsafe(method(buildAccelerationStructure:descriptor:scratchBuffer:))]
        #[unsafe(method_family = none)]
        fn build_acceleration_structure(
            &self,
            acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            descriptor: &MTL4AccelerationStructureDescriptor,
            scratch_buffer: MTL4BufferRange,
        );

        /// Encodes an acceleration structure refit into the command buffer.
        ///
        /// Refitting updates an acceleration structure when the geometry it references changes. It's typically much
        /// faster than a rebuild, but the structure's quality, and the performance of subsequent ray tracing,
        /// degrades depending on how much the geometry changes. Refitting may not be possible after some
        /// operations, such as adding or removing geometry.
        ///
        /// Pass `None` (or the source itself) as `destination_acceleration_structure` to refit in place; otherwise
        /// the source and destination must not overlap in memory. The destination needs to be at least as large as
        /// the source, or its compacted size if you compacted the source.
        ///
        /// The scratch buffer needs to be at least the refit scratch size
        /// [`MTLDevice::acceleration_structure_sizes_with_descriptor`] reports; if that size is
        /// zero, pass a range with address `0`. Metal may overwrite the scratch buffer; treat its contents as
        /// undefined afterwards. Use an [`MTLResidencySet`] to mark residency of the scratch buffer and of every
        /// acceleration structure you reference directly or indirectly.
        #[unsafe(method(refitAccelerationStructure:descriptor:destination:scratchBuffer:))]
        #[unsafe(method_family = none)]
        fn refit_acceleration_structure(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            descriptor: &MTL4AccelerationStructureDescriptor,
            destination_acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            scratch_buffer: MTL4BufferRange,
        );

        /// Encodes an acceleration structure refit into the command buffer, with `options` selecting the elements
        /// to refit.
        ///
        /// See [`refit_acceleration_structure`](Self::refit_acceleration_structure).
        #[unsafe(method(refitAccelerationStructure:descriptor:destination:scratchBuffer:options:))]
        #[unsafe(method_family = none)]
        fn refit_acceleration_structure_with_options(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            descriptor: &MTL4AccelerationStructureDescriptor,
            destination_acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            scratch_buffer: MTL4BufferRange,
            options: MTLAccelerationStructureRefitOptions,
        );

        /// Encodes an acceleration structure copy into the command buffer.
        ///
        /// The source and destination must not overlap in memory. Copying an instance acceleration structure
        /// preserves its references to primitive acceleration structures. The destination needs to be at least as
        /// large as the source, or its compacted size if you compacted the source.
        #[unsafe(method(copyAccelerationStructure:toAccelerationStructure:))]
        #[unsafe(method_family = none)]
        fn copy_acceleration_structure(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            destination_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
        );

        /// Encodes a command that writes the size an acceleration structure can compact into to a buffer.
        ///
        /// Metal writes the compacted size in bytes as a 64-bit unsigned integer. Typically you read it once the
        /// command buffer completes, allocate a new, potentially smaller acceleration structure, and copy into it
        /// with [`copy_and_compact_acceleration_structure`](Self::copy_and_compact_acceleration_structure).
        #[unsafe(method(writeCompactedAccelerationStructureSize:toBuffer:))]
        #[unsafe(method_family = none)]
        fn write_compacted_acceleration_structure_size(
            &self,
            acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            buffer: MTL4BufferRange,
        );

        /// Encodes a command that copies and compacts an acceleration structure.
        ///
        /// The source and destination must not overlap in memory, and the destination needs to be at least the
        /// compacted size that
        /// [`write_compacted_acceleration_structure_size`](Self::write_compacted_acceleration_structure_size)
        /// reports. Copying an instance acceleration structure preserves its references to primitive acceleration
        /// structures.
        #[unsafe(method(copyAndCompactAccelerationStructure:toAccelerationStructure:))]
        #[unsafe(method_family = none)]
        fn copy_and_compact_acceleration_structure(
            &self,
            source_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
            destination_acceleration_structure: &ProtocolObject<dyn MTLAccelerationStructure>,
        );

        /// Writes a GPU timestamp into `counter_heap` at `index`.
        ///
        /// The command ensures that prior work finishes, but doesn't delay subsequent work.
        /// [`MTL4TimestampGranularity::RELAXED`] lets Metal provide less detailed timestamps with minimal runtime
        /// impact, for example grouping all timestamps for a pass; [`MTL4TimestampGranularity::PRECISE`] requests
        /// the most detail, which can affect runtime performance.
        #[unsafe(method(writeTimestampWithGranularity:intoHeap:atIndex:))]
        #[unsafe(method_family = none)]
        fn write_timestamp(
            &self,
            granularity: MTL4TimestampGranularity,
            counter_heap: &ProtocolObject<dyn MTL4CounterHeap>,
            index: usize,
        );
    }
);

/// Range-taking [`MTL4ComputeCommandEncoder`] methods.
pub trait MTL4ComputeCommandEncoderExt: MTL4ComputeCommandEncoder + Message {
    /// Encodes a command that executes a range of commands from an indirect command buffer.
    ///
    /// If `indirect_command_buffer` references any pipeline state objects, add them to an [`MTLResidencySet`] in
    /// use when you commit the command buffer.
    ///
    /// # Panics
    ///
    /// Panics if `execution_range.start` exceeds `execution_range.end`.
    fn execute_commands_in_buffer(
        &self,
        indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        execution_range: Range<usize>,
    ) {
        let execution_range = NSRange::from(execution_range);
        unsafe {
            let _: () = msg_send![
                self,
                executeCommandsInBuffer: indirect_command_buffer,
                withRange: execution_range
            ];
        }
    }

    /// Encodes a command that fills a byte range of a buffer with `value`.
    ///
    /// # Panics
    ///
    /// Panics if `range` is empty.
    fn fill_buffer(
        &self,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        range: Range<usize>,
        value: u8,
    ) {
        assert!(!range.is_empty(), "fill range must not be empty");
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![self, fillBuffer: buffer, range: range, value: value];
        }
    }

    /// Encodes a command that resets a range of commands in an indirect command buffer.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    fn reset_commands_in_buffer(
        &self,
        buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        range: Range<usize>,
    ) {
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![self, resetCommandsInBuffer: buffer, withRange: range];
        }
    }

    /// Encodes a command that copies commands from an indirect command buffer into another.
    ///
    /// `source_range` needs to start at a valid execution point in `source`, and `destination_index` needs to be
    /// a valid execution point in `destination` with room for every command in `source_range`.
    ///
    /// # Panics
    ///
    /// Panics if `source_range.start` exceeds `source_range.end`.
    fn copy_indirect_command_buffer(
        &self,
        source: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        source_range: Range<usize>,
        destination: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        destination_index: usize,
    ) {
        let source_range = NSRange::from(source_range);
        unsafe {
            let _: () = msg_send![
                self,
                copyIndirectCommandBuffer: source,
                sourceRange: source_range,
                destination: destination,
                destinationIndex: destination_index
            ];
        }
    }

    /// Encodes a command that attempts to improve the performance of a range of commands in an indirect command
    /// buffer.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    fn optimize_indirect_command_buffer(
        &self,
        indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        range: Range<usize>,
    ) {
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![
                self,
                optimizeIndirectCommandBuffer: indirect_command_buffer,
                withRange: range
            ];
        }
    }
}

impl<T: MTL4ComputeCommandEncoder + Message> MTL4ComputeCommandEncoderExt for T {}
