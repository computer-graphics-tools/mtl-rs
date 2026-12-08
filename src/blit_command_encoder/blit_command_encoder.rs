use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};
use objc2_foundation::NSRange;

#[cfg(any(target_os = "macos", target_abi = "macabi"))]
use crate::MTLResource;
use crate::{
    MTLBlitOption, MTLBuffer, MTLCommandEncoder, MTLCounterSampleBuffer, MTLFence, MTLIndirectCommandBuffer, MTLTensor,
    MTLTensorExtents, MTLTensorPlaneType, MTLTexture,
    types::{MTLOrigin, MTLRegion, MTLSize},
};

extern_protocol!(
    /// A command encoder that performs basic copies and blits between buffers and textures.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlblitcommandencoder?language=objc)
    pub unsafe trait MTLBlitCommandEncoder: MTLCommandEncoder {
        /// Flushes any copy of `resource` from the device's caches, and invalidates any CPU caches if needed.
        ///
        /// When the device writes to a resource with
        /// [`MTLStorageMode::MANAGED`](crate::MTLStorageMode::MANAGED) storage, those writes may be
        /// cached (for example, in VRAM or on-chip renderer cache), making any CPU access (through
        /// [`MTLBuffer::contents`] or reading and replacing [`MTLTexture`] regions) produce undefined
        /// results. To let the CPU see what the device has written, a command buffer containing this
        /// synchronization must run. After that command buffer completes, the CPU can access the
        /// resource's contents safely.
        ///
        /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        #[deprecated(note = "managed storage has no effect on Apple Silicon; use shared storage instead")]
        #[unsafe(method(synchronizeResource:))]
        #[unsafe(method_family = none)]
        fn synchronize_resource(
            &self,
            resource: &ProtocolObject<dyn MTLResource>,
        );

        /// Flushes any copy of one texture image from the device's caches, and invalidates CPU caches if needed.
        ///
        /// Performs the same role as [`synchronize_resource`](Self::synchronize_resource), except
        /// that it may flush only `slice` at mipmap `level` rather than the entire texture.
        ///
        /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        #[deprecated(note = "managed storage has no effect on Apple Silicon; use shared storage instead")]
        #[unsafe(method(synchronizeTexture:slice:level:))]
        #[unsafe(method_family = none)]
        fn synchronize_texture(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            slice: usize,
            level: usize,
        );

        /// Copies a rectangle of pixels between textures.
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

        /// Copies an image from a buffer into a texture.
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

        /// Copies an image from a buffer into a texture, with blit `options`.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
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

        /// Copies an image from a texture into a buffer.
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

        /// Copies an image from a texture into a buffer, with blit `options`.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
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

        /// Generates mipmaps for a texture from the base level up to the max level.
        #[unsafe(method(generateMipmapsForTexture:))]
        #[unsafe(method_family = none)]
        fn generate_mipmaps_for_texture(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Copies whole surfaces between textures.
        ///
        /// Copies `slice_count * level_count` whole surfaces. Requirements:
        ///
        /// - the source and destination pixel formats must be identical;
        /// - the source and destination sample counts must be identical;
        /// - mip `source_level` of `source_texture` must have the same dimensions as mip
        ///   `destination_level` of `destination_texture`;
        /// - `source_texture` must have at least `source_level + level_count` mips, and
        ///   `destination_texture` at least `destination_level + level_count` mips;
        /// - `source_texture` must have at least `source_slice + slice_count` array slices, and
        ///   `destination_texture` at least `destination_slice + slice_count` array slices.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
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

        /// Copies as many whole surfaces as possible between textures.
        ///
        /// Calls [`copy_surfaces_between_textures`](Self::copy_surfaces_between_textures) with
        /// computed parameters. The source and destination pixel formats and sample counts must be
        /// identical. Either `source_texture` must have a mip `M` with the same dimensions as the
        /// first mip of `destination_texture` (source level `M`, destination level 0), or
        /// `destination_texture` must have a mip `M` with the same dimensions as the first mip of
        /// `source_texture` (source level 0, destination level `M`).
        ///
        /// The level count is the smaller of the remaining mip counts of both textures from those
        /// levels, and the slice count is the smaller of both textures' array lengths.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(copyFromTexture:toTexture:))]
        #[unsafe(method_family = none)]
        fn copy_all_surfaces_between_textures(
            &self,
            source_texture: &ProtocolObject<dyn MTLTexture>,
            destination_texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Copies `size` bytes between buffers.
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

        /// Copies the tile access counters within `region` into `counters_buffer`.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+; deprecated in macOS 26.4, Mac Catalyst 26.4, iOS 26.4, tvOS 26.4
        #[optional]
        #[deprecated(note = "access counters are no longer supported in Metal")]
        #[unsafe(method(getTextureAccessCounters:region:mipLevel:slice:resetCounters:countersBuffer:countersBufferOffset:))]
        #[unsafe(method_family = none)]
        fn get_texture_access_counters(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            region: MTLRegion,
            mip_level: usize,
            slice: usize,
            reset_counters: bool,
            counters_buffer: &ProtocolObject<dyn MTLBuffer>,
            counters_buffer_offset: usize,
        );

        /// Resets the tile access counters within `region`.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+; deprecated in macOS 26.4, Mac Catalyst 26.4, iOS 26.4, tvOS 26.4
        #[optional]
        #[deprecated(note = "access counters are no longer supported in Metal")]
        #[unsafe(method(resetTextureAccessCounters:region:mipLevel:slice:))]
        #[unsafe(method_family = none)]
        fn reset_texture_access_counters(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            region: MTLRegion,
            mip_level: usize,
            slice: usize,
        );

        /// Optimizes the texture data for GPU access, at the expense of CPU-access performance.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(optimizeContentsForGPUAccess:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_gpu_access(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Optimizes one slice and mipmap level of the texture data for GPU access, at the expense of CPU-access performance.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(optimizeContentsForGPUAccess:slice:level:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_gpu_access_slice_level(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            slice: usize,
            level: usize,
        );

        /// Optimizes the texture data for CPU access, at the expense of GPU-access performance.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(optimizeContentsForCPUAccess:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_cpu_access(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
        );

        /// Optimizes one slice and mipmap level of the texture data for CPU access, at the expense of GPU-access performance.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(optimizeContentsForCPUAccess:slice:level:))]
        #[unsafe(method_family = none)]
        fn optimize_contents_for_cpu_access_slice_level(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            slice: usize,
            level: usize,
        );

        /// Samples hardware counters at this point in the blit encoder and stores the sample into
        /// `sample_buffer` at `sample_index`.
        ///
        /// When `barrier` is `true`, Metal inserts a barrier before taking the sample, so all work
        /// encoded before it in this encoder completes first (work in other encoders is not
        /// isolated). This gives more repeatable counter results but may reduce performance.
        /// When `barrier` is `false`, the sample may be taken concurrently with other operations in
        /// this encoder.
        ///
        /// On devices that don't support
        /// [`MTLCounterSamplingPoint::AtBlitBoundary`](crate::MTLCounterSamplingPoint::AtBlitBoundary),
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

        /// Encodes a command to copy a slice of the data plane of one tensor into a slice of the
        /// data plane of another tensor.
        ///
        /// If `source_tensor` and `destination_tensor` are not aliasable, this command applies a
        /// reshape. The first dimension of every origin and dimensions argument must be byte
        /// aligned.
        ///
        /// `source_origin` holds the per-dimension offsets, in elements, of the first element to
        /// copy from `source_tensor`, and `source_dimensions` the per-dimension sizes, in elements,
        /// of the slice to copy. `destination_origin` and `destination_dimensions` describe the
        /// slice of `destination_tensor` to write in the same way.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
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

        /// Encodes a command to copy a slice of one plane of a tensor into a slice of one plane of
        /// another tensor.
        ///
        /// If `source_tensor` and `destination_tensor` are not aliasable, this command applies a
        /// reshape. For auxiliary planes, specify origins and dimensions in plane coordinates by
        /// applying that plane's block factors. The first dimension of every origin and dimensions
        /// argument must be byte aligned.
        ///
        /// The origins and dimensions are per-dimension offsets and sizes, in elements, as in
        /// [`copy_between_tensors`](Self::copy_between_tensors); `source_plane` and
        /// `destination_plane` select the planes to copy from and to.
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
    }
);

/// Range-based blit commands for [`MTLBlitCommandEncoder`].
pub trait MTLBlitCommandEncoderExt: MTLBlitCommandEncoder + Message {
    /// Fills the bytes of `buffer` in `range` with `value`.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    fn fill_buffer(
        &self,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        range: Range<usize>,
        value: u8,
    ) where
        Self: Sized,
    {
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![self, fillBuffer: buffer, range: range, value: value];
        }
    }

    /// Resets the commands in `range` of an indirect command buffer using the GPU.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    fn reset_commands_in_buffer(
        &self,
        buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![
                self,
                resetCommandsInBuffer: buffer,
                withRange: range
            ];
        }
    }

    /// Copies the commands in `source_range` of `source` into `destination`, starting at
    /// `destination_index`, using the GPU.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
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
    ) where
        Self: Sized,
    {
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

    /// Encodes a command that can improve the performance of the commands in `range` of an
    /// indirect command buffer.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    fn optimize_indirect_command_buffer(
        &self,
        indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![
                self,
                optimizeIndirectCommandBuffer: indirect_command_buffer,
                withRange: range
            ];
        }
    }

    /// Resolves the raw counter samples in `range` of `sample_buffer` into `destination_buffer`.
    ///
    /// Samples that encountered an error during resolve are set to
    /// [`MTL_COUNTER_ERROR_VALUE`](crate::MTL_COUNTER_ERROR_VALUE). `destination_offset` is the
    /// byte offset to begin writing at and must be a multiple of the minimum constant buffer
    /// alignment.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    fn resolve_counters(
        &self,
        sample_buffer: &ProtocolObject<dyn MTLCounterSampleBuffer>,
        range: Range<usize>,
        destination_buffer: &ProtocolObject<dyn MTLBuffer>,
        destination_offset: usize,
    ) where
        Self: Sized,
    {
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![
                self,
                resolveCounters: sample_buffer,
                inRange: range,
                destinationBuffer: destination_buffer,
                destinationOffset: destination_offset
            ];
        }
    }
}

impl<T: MTLBlitCommandEncoder + Message> MTLBlitCommandEncoderExt for T {}
