use std::{ops::Range, os::raw::c_void, ptr::NonNull};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSRange;
use objc2_io_surface::IOSurfaceRef;

#[cfg(target_os = "macos")]
use crate::MTLDevice;
use crate::{
    MTLBuffer, MTLPixelFormat, MTLRegion, MTLResource, MTLResourceID, MTLSharedTextureHandle,
    MTLTextureCompressionType, MTLTextureSparseTier, MTLTextureSwizzleChannels, MTLTextureType, MTLTextureUsage,
    MTLTextureViewDescriptor,
};

extern_protocol!(
    /// A collection of 1D, 2D, or 3D images.
    ///
    /// Each image in a texture is a 1D, 2D, 2DMultisample, or 3D image. The texture contains one or more images
    /// arranged in a mipmap stack. If there are multiple mipmap stacks, each one is referred to as a slice of the
    /// texture. 1D, 2D, 2DMultisample, and 3D textures have a single slice. In 1DArray and 2DArray textures, every
    /// slice is an array element. A Cube texture always has 6 slices, one for each face. In a CubeArray texture, each
    /// set of six slices is one element in the array.
    ///
    /// Most APIs that operate on individual images in a texture address those images via a tuple of a slice, and
    /// mipmap level within that slice.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexture?language=objc)
    pub unsafe trait MTLTexture: MTLResource {
        /// The resource this texture was created from. It may be a texture or a buffer.
        ///
        /// `None` if this texture is not reusing storage of another [`MTLResource`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 10.12, iOS 10.0
        #[deprecated = "use parent_texture or buffer instead"]
        #[unsafe(method(rootResource))]
        #[unsafe(method_family = none)]
        fn root_resource(&self) -> Option<Retained<ProtocolObject<dyn MTLResource>>>;

        /// The texture this texture view was created from.
        ///
        /// `None` if this is not a texture view or it was not created from a texture.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(parentTexture))]
        #[unsafe(method_family = none)]
        fn parent_texture(&self) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// The base level of the texture this texture view was created from, or 0 if this is not a texture view.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(parentRelativeLevel))]
        #[unsafe(method_family = none)]
        fn parent_relative_level(&self) -> usize;

        /// The base slice of the texture this texture view was created from, or 0 if this is not a texture view.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(parentRelativeSlice))]
        #[unsafe(method_family = none)]
        fn parent_relative_slice(&self) -> usize;

        /// The buffer this texture view was created from.
        ///
        /// `None` if this is not a texture view or it was not created from a buffer.
        ///
        /// Availability: macOS 10.12+, iOS 9.0+
        #[unsafe(method(buffer))]
        #[unsafe(method_family = none)]
        fn buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// The offset of the buffer this texture view was created from, or 0 if this is not a texture view.
        ///
        /// Availability: macOS 10.12+, iOS 9.0+
        #[unsafe(method(bufferOffset))]
        #[unsafe(method_family = none)]
        fn buffer_offset(&self) -> usize;

        /// The bytes per row of the buffer this texture view was created from, or 0 if this is not a texture view.
        ///
        /// Availability: macOS 10.12+, iOS 9.0+
        #[unsafe(method(bufferBytesPerRow))]
        #[unsafe(method_family = none)]
        fn buffer_bytes_per_row(&self) -> usize;

        /// The IOSurface this texture was created from.
        ///
        /// `None` if this texture was not created from an IOSurface.
        ///
        /// Availability: macOS 10.11+, iOS 11.0+
        #[unsafe(method(iosurface))]
        #[unsafe(method_family = none)]
        fn iosurface(&self) -> Option<Retained<IOSurfaceRef>>;

        /// The plane of the IOSurface from which this texture was created.
        ///
        /// 0 if this texture was not created from an IOSurface.
        ///
        /// Availability: macOS 10.11+, iOS 11.0+
        #[unsafe(method(iosurfacePlane))]
        #[unsafe(method_family = none)]
        fn iosurface_plane(&self) -> usize;

        /// The type of this texture.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        fn texture_type(&self) -> MTLTextureType;

        /// The [`MTLPixelFormat`] that is used to interpret this texture's contents.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(pixelFormat))]
        #[unsafe(method_family = none)]
        fn pixel_format(&self) -> MTLPixelFormat;

        /// The width of the texture in pixels.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(width))]
        #[unsafe(method_family = none)]
        fn width(&self) -> usize;

        /// The height of the texture in pixels.
        ///
        /// The height is 1 if the texture is 1D.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(height))]
        #[unsafe(method_family = none)]
        fn height(&self) -> usize;

        /// The depth of the texture in pixels.
        ///
        /// If this texture is not a 3D texture, the depth is 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(depth))]
        #[unsafe(method_family = none)]
        fn depth(&self) -> usize;

        /// The number of mipmap levels in each slice of this texture.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(mipmapLevelCount))]
        #[unsafe(method_family = none)]
        fn mipmap_level_count(&self) -> usize;

        /// The number of samples in each pixel of this texture.
        ///
        /// If this texture is any type other than [`MTLTextureType::TYPE_2D_MULTISAMPLE`], the sample count is 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(sampleCount))]
        #[unsafe(method_family = none)]
        fn sample_count(&self) -> usize;

        /// The number of array elements in this texture.
        ///
        /// For non-array texture types, the array length is 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(arrayLength))]
        #[unsafe(method_family = none)]
        fn array_length(&self) -> usize;

        /// Description of texture usage.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(usage))]
        #[unsafe(method_family = none)]
        fn usage(&self) -> MTLTextureUsage;

        /// If `true`, this texture can be shared with other processes.
        ///
        /// The texture can be shared across process address space boundaries through use of
        /// [`new_shared_texture_handle`](Self::new_shared_texture_handle) and XPC.
        ///
        /// Availability: macOS 10.14+, iOS 13.0+
        #[unsafe(method(isShareable))]
        #[unsafe(method_family = none)]
        fn is_shareable(&self) -> bool;

        /// If `true`, this texture can only be used with an attachment descriptor, and cannot be used as a texture
        /// argument for [`MTLRenderCommandEncoder`](crate::MTLRenderCommandEncoder),
        /// [`MTLBlitCommandEncoder`](crate::MTLBlitCommandEncoder), or
        /// [`MTLComputeCommandEncoder`](crate::MTLComputeCommandEncoder).
        ///
        /// Furthermore, when this property's value is `true`, [`get_bytes`](Self::get_bytes) and
        /// [`replace_region`](Self::replace_region) may not be used with this texture. Textures obtained from a
        /// `CAMetalDrawable` may have this property set to `true`, depending on the framebuffer-only setting of
        /// their parent `CAMetalLayer`. Textures created directly by the application will not have any restrictions.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(isFramebufferOnly))]
        #[unsafe(method_family = none)]
        fn is_framebuffer_only(&self) -> bool;

        /// For sparse textures, the index of the first mipmap that is packed in the tail.
        ///
        /// Mapping this mipmap level will map all subsequent mipmap levels.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
        #[unsafe(method(firstMipmapInTail))]
        #[unsafe(method_family = none)]
        fn first_mipmap_in_tail(&self) -> usize;

        /// Amount of memory in bytes required to map the sparse texture tail.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
        #[unsafe(method(tailSizeInBytes))]
        #[unsafe(method_family = none)]
        fn tail_size_in_bytes(&self) -> usize;

        /// Whether this is a sparse texture.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[optional]
        #[unsafe(method(isSparse))]
        #[unsafe(method_family = none)]
        fn is_sparse(&self) -> bool;

        /// Allow GPU-optimization for the contents of this texture. The default value is `true`.
        ///
        /// Useful for opting-out of GPU-optimization when implicit optimization (e.g. render-target writes) is
        /// regressing CPU-read-back performance. See the documentation for the optimize-contents-for-GPU-access and
        /// optimize-contents-for-CPU-access methods of [`MTLBlitCommandEncoder`](crate::MTLBlitCommandEncoder).
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(allowGPUOptimizedContents))]
        #[unsafe(method_family = none)]
        fn allow_gpu_optimized_contents(&self) -> bool;

        /// The compression type of the texture.
        ///
        /// See [`MTLTextureDescriptor::compression_type`](crate::MTLTextureDescriptor::compression_type).
        ///
        /// Availability: macOS 12.5+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(compressionType))]
        #[unsafe(method_family = none)]
        fn compression_type(&self) -> MTLTextureCompressionType;

        /// Handle of the GPU resource suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;

        /// Copies a block of pixels from a texture into the application's memory.
        ///
        /// Convenience for [`get_bytes_in_slice`](Self::get_bytes_in_slice) that doesn't require slice related
        /// arguments.
        ///
        /// # Safety
        ///
        /// `pixel_bytes` must be writable for the full destination layout
        /// described by `region` and `bytes_per_row`, and remain valid for the
        /// duration of the call. The region and mip level must belong to this
        /// texture, and the row stride must satisfy the pixel format's rules.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(getBytes:bytesPerRow:fromRegion:mipmapLevel:))]
        #[unsafe(method_family = none)]
        unsafe fn get_bytes(
            &self,
            pixel_bytes: NonNull<c_void>,
            bytes_per_row: usize,
            region: MTLRegion,
            level: usize,
        );

        /// Copies a block of pixels from a texture slice into the application's memory.
        ///
        /// # Safety
        ///
        /// `pixel_bytes` must be writable for the full destination layout
        /// described by the region and strides, and remain valid for the
        /// duration of the call. The region, mip level, slice, and strides must
        /// satisfy this texture's type and pixel format.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(getBytes:bytesPerRow:bytesPerImage:fromRegion:mipmapLevel:slice:))]
        #[unsafe(method_family = none)]
        unsafe fn get_bytes_in_slice(
            &self,
            pixel_bytes: NonNull<c_void>,
            bytes_per_row: usize,
            bytes_per_image: usize,
            region: MTLRegion,
            level: usize,
            slice: usize,
        );

        /// Copies a block of pixel data from the caller's pointer into a texture.
        ///
        /// Convenience for [`replace_region_in_slice`](Self::replace_region_in_slice) that doesn't require slice
        /// related arguments.
        ///
        /// # Safety
        ///
        /// `pixel_bytes` must be readable for the full source layout described
        /// by `region` and `bytes_per_row`, and remain valid for the duration
        /// of the call. The region and mip level must belong to this texture,
        /// and the row stride must satisfy the pixel format's rules.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(replaceRegion:mipmapLevel:withBytes:bytesPerRow:))]
        #[unsafe(method_family = none)]
        unsafe fn replace_region(
            &self,
            region: MTLRegion,
            level: usize,
            pixel_bytes: NonNull<c_void>,
            bytes_per_row: usize,
        );

        /// Copies a block of pixel data from the caller's pointer into a texture slice.
        ///
        /// # Safety
        ///
        /// `pixel_bytes` must be readable for the full source layout described
        /// by the region and strides, and remain valid for the duration of the
        /// call. The region, mip level, slice, and strides must satisfy this
        /// texture's type and pixel format.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(replaceRegion:mipmapLevel:slice:withBytes:bytesPerRow:bytesPerImage:))]
        #[unsafe(method_family = none)]
        unsafe fn replace_region_in_slice(
            &self,
            region: MTLRegion,
            level: usize,
            slice: usize,
            pixel_bytes: NonNull<c_void>,
            bytes_per_row: usize,
            bytes_per_image: usize,
        );

        /// Creates a new texture which shares the same storage as the source texture, but with a different (but
        /// compatible) pixel format.
        ///
        /// Returns `None` if Metal cannot create the view.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(newTextureViewWithPixelFormat:))]
        #[unsafe(method_family = new)]
        fn new_texture_view(
            &self,
            pixel_format: MTLPixelFormat,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// Creates a new texture handle that can be shared across process address space boundaries.
        ///
        /// Returns `None` if Metal cannot create the handle.
        ///
        /// Availability: macOS 10.14+, iOS 13.0+
        #[unsafe(method(newSharedTextureHandle))]
        #[unsafe(method_family = new)]
        fn new_shared_texture_handle(&self) -> Option<Retained<MTLSharedTextureHandle>>;

        /// Creates a new texture which shares the same storage as the source texture, but with different (but
        /// compatible) properties specified by the descriptor.
        ///
        /// Returns `None` if Metal cannot create the view.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(newTextureViewWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_texture_view_with_descriptor(
            &self,
            descriptor: &MTLTextureViewDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// For Metal texture objects that are remote views, returns the texture associated with the storage on the
        /// originating device; otherwise `None`.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(remoteStorageTexture))]
        #[unsafe(method_family = none)]
        fn remote_storage_texture(&self) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// Creates a remote texture view on another device within the peer group, on Metal devices that support peer
        /// to peer transfers.
        ///
        /// The receiver must use [`MTLStorageMode::PRIVATE`](crate::MTLStorageMode::PRIVATE) or be backed by an
        /// IOSurface. Returns `None` if Metal cannot create the view.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(newRemoteTextureViewForDevice:))]
        #[unsafe(method_family = new)]
        fn new_remote_texture_view(
            &self,
            device: &ProtocolObject<dyn MTLDevice>,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// The channel swizzle used when reading or sampling from this texture.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(swizzle))]
        #[unsafe(method_family = none)]
        fn swizzle(&self) -> MTLTextureSwizzleChannels;

        /// Queries the support tier for sparse textures.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(sparseTextureTier))]
        #[unsafe(method_family = none)]
        fn sparse_texture_tier(&self) -> MTLTextureSparseTier;

        /// The lowest mipmap level of detail for the texture.
        ///
        /// The property represents the lower limit of the level-of-detail (LOD) range that texture operations access
        /// for the texture. When the GPU calculates a mipmap level, it applies the value of this property as the
        /// final step, after clamping the sampler LOD and applying the texture view level range offsets.
        ///
        /// Each of the following texture operations has a requirement for the `min_lod` value, where `level_range`
        /// is the texture view's
        /// [`MTLTextureViewDescriptor::level_range`](crate::MTLTextureViewDescriptor::level_range):
        ///
        /// | Operation | Requirement |
        /// | --- | --- |
        /// | Read   | `floor(min_lod)` ≤ mip level |
        /// | Gather | `floor(min_lod)` ≤ `level_range.start` |
        /// | Sample | `min_lod` ≤ `level_range.end` |
        ///
        /// Each operation returns an out-of-bounds value if a parameter doesn't meet a requirement. For the specific
        /// out-of-bounds value for each operation, see the *Texture Functions* section of the
        /// [Metal Shading Language Specification (PDF)](https://developer.apple.com/metal/Metal-Shading-Language-Specification.pdf).
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(minLOD))]
        #[unsafe(method_family = none)]
        fn min_lod(&self) -> f32;
    }
);

/// Rust-native wrappers for [`MTLTexture`] methods that take Foundation ranges.
///
/// Availability: macOS 10.11+, iOS 8.0+
pub trait MTLTextureExt: MTLTexture + Message {
    /// Creates a new texture which shares the same storage as the source texture, but with a different (but
    /// compatible) pixel format, texture type, levels and slices.
    ///
    /// Returns `None` if Metal cannot create the view.
    ///
    /// # Panics
    ///
    /// Panics if the start of `levels` or `slices` exceeds its end.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    fn new_texture_view_with_type(
        &self,
        pixel_format: MTLPixelFormat,
        texture_type: MTLTextureType,
        levels: Range<usize>,
        slices: Range<usize>,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

    /// Creates a new texture which shares the same storage as the source texture, but with a different (but
    /// compatible) pixel format, texture type, levels, slices and swizzle.
    ///
    /// Returns `None` if Metal cannot create the view.
    ///
    /// # Panics
    ///
    /// Panics if the start of `levels` or `slices` exceeds its end.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+
    fn new_texture_view_with_swizzle(
        &self,
        pixel_format: MTLPixelFormat,
        texture_type: MTLTextureType,
        levels: Range<usize>,
        slices: Range<usize>,
        swizzle: MTLTextureSwizzleChannels,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;
}

impl MTLTextureExt for ProtocolObject<dyn MTLTexture> {
    fn new_texture_view_with_type(
        &self,
        pixel_format: MTLPixelFormat,
        texture_type: MTLTextureType,
        levels: Range<usize>,
        slices: Range<usize>,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
        unsafe {
            msg_send![
                self,
                newTextureViewWithPixelFormat: pixel_format,
                textureType: texture_type,
                levels: NSRange::from(levels),
                slices: NSRange::from(slices),
            ]
        }
    }

    fn new_texture_view_with_swizzle(
        &self,
        pixel_format: MTLPixelFormat,
        texture_type: MTLTextureType,
        levels: Range<usize>,
        slices: Range<usize>,
        swizzle: MTLTextureSwizzleChannels,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
        unsafe {
            msg_send![
                self,
                newTextureViewWithPixelFormat: pixel_format,
                textureType: texture_type,
                levels: NSRange::from(levels),
                slices: NSRange::from(slices),
                swizzle: swizzle,
            ]
        }
    }
}
