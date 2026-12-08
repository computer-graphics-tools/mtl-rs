use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};

use crate::{
    MTLBuffer, MTLCommandEncoder, MTLFence, MTLSparseTextureMappingMode, MTLTexture,
    types::{MTLOrigin, MTLRegion, MTLSize},
};

extern_protocol!(
    /// A command encoder that updates the page mappings of sparse textures.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourcestatecommandencoder?language=objc)
    pub unsafe trait MTLResourceStateCommandEncoder: MTLCommandEncoder {
        /// Updates the mapping of one region of a sparse texture.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
        #[unsafe(method(updateTextureMapping:mode:region:mipLevel:slice:))]
        #[unsafe(method_family = none)]
        fn update_texture_mapping(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            mode: MTLSparseTextureMappingMode,
            region: MTLRegion,
            mip_level: usize,
            slice: usize,
        );

        /// Updates the mappings of a sparse texture from a buffer.
        ///
        /// `indirect_buffer` holds, at the byte offset `indirect_buffer_offset`, a `u32` mapping
        /// count followed by that many [`MTLMapIndirectArguments`](crate::MTLMapIndirectArguments).
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
        #[unsafe(method(updateTextureMapping:mode:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn update_texture_mapping_indirect(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            mode: MTLSparseTextureMappingMode,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Updates `fence` to capture all GPU work so far enqueued by this encoder.
        ///
        /// The fence is updated at kernel submission to maintain global order and prevent
        /// deadlock. Drivers may delay fence updates until the end of the encoder, and may wait on
        /// fences at the beginning of an encoder, so waiting on a fence after updating it in the
        /// same encoder is illegal.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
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
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
        #[unsafe(method(waitForFence:))]
        #[unsafe(method_family = none)]
        fn wait_for_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
        );

        /// Moves sparse page mappings from one sparse texture to another from the same heap.
        ///
        /// A tile mapping moves only if the destination tile is unmapped. Both textures must have
        /// matching texture format, texture type, sample count, usage and resource options.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[optional]
        #[unsafe(method(moveTextureMappingsFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:))]
        #[unsafe(method_family = none)]
        fn move_texture_mappings(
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
    }
);

/// Slice-based sparse texture mapping for [`MTLResourceStateCommandEncoder`].
pub trait MTLResourceStateCommandEncoderExt: MTLResourceStateCommandEncoder + Message {
    /// Updates the mappings of multiple regions of a sparse texture.
    ///
    /// Region `i` is `regions[i]` at mipmap level `mip_levels[i]` of slice `slices[i]`.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `regions`, `mip_levels` and `slices` have the same length.
    fn update_texture_mappings(
        &self,
        texture: &ProtocolObject<dyn MTLTexture>,
        mode: MTLSparseTextureMappingMode,
        regions: &[MTLRegion],
        mip_levels: &[usize],
        slices: &[usize],
    ) where
        Self: Sized,
    {
        assert_eq!(regions.len(), mip_levels.len(), "regions and mip levels must have equal lengths");
        assert_eq!(regions.len(), slices.len(), "regions and slices must have equal lengths");
        unsafe {
            let _: () = msg_send![
                self,
                updateTextureMappings: texture,
                mode: mode,
                regions: regions.as_ptr(),
                mipLevels: mip_levels.as_ptr(),
                slices: slices.as_ptr(),
                numRegions: regions.len()
            ];
        }
    }
}

impl<T: MTLResourceStateCommandEncoder + Message> MTLResourceStateCommandEncoderExt for T {}
