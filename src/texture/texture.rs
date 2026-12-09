use std::{ops::Range, os::raw::c_void, ptr::NonNull};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSRange;
use objc2_io_surface::IOSurfaceRef;

#[cfg(target_os = "macos")]
use crate::MTLDevice;
use crate::{
    MTLBuffer, MTLPixelFormat, MTLRegion, MTLResource, MTLResourceID, MTLSharedTextureHandle, MTLStorageMode,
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
        /// Furthermore, when this property's value is `true`, [`get_bytes`](MTLTextureExt::get_bytes) and
        /// [`replace_region`](MTLTextureExt::replace_region) may not be used with this texture. Textures obtained from a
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

/// Rust-native wrappers for [`MTLTexture`] methods that take Foundation ranges or CPU memory.
///
/// Availability: macOS 10.11+, iOS 8.0+
pub trait MTLTextureExt: MTLTexture + Message {
    /// Copies the pixels of `region` in mip `level` of slice 0 into `pixel_bytes`.
    ///
    /// Equivalent to [`get_bytes_in_slice`](Self::get_bytes_in_slice) with `bytes_per_image` and `slice` of 0.
    ///
    /// # Panics
    ///
    /// Panics if `region` has a depth greater than 1, or for any reason listed on
    /// [`get_bytes_in_slice`](Self::get_bytes_in_slice).
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn get_bytes(
        &self,
        pixel_bytes: &mut [u8],
        bytes_per_row: usize,
        region: MTLRegion,
        level: usize,
    );

    /// Copies the pixels of `region` in mip `level` of `slice` into `pixel_bytes`.
    ///
    /// Rows are `bytes_per_row` apart and, for 3D regions, images are `bytes_per_image` apart. For compressed
    /// formats a row is one row of blocks. The copy doesn't wait for GPU work that writes the texture.
    ///
    /// # Panics
    ///
    /// Panics if the texture's storage is private or memoryless, it's framebuffer-only or multisampled, its pixel
    /// format has no [row-linear layout](MTLPixelFormat::bytes_per_block_and_block_size), `level` or `slice` is out
    /// of range, `region` is empty, outside the mip level or not block-aligned, a stride is smaller than one
    /// row or image when more than one is copied, or `pixel_bytes` is shorter than the copied layout.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn get_bytes_in_slice(
        &self,
        pixel_bytes: &mut [u8],
        bytes_per_row: usize,
        bytes_per_image: usize,
        region: MTLRegion,
        level: usize,
        slice: usize,
    );

    /// Copies `pixel_bytes` into `region` of mip `level` of slice 0.
    ///
    /// Equivalent to [`replace_region_in_slice`](Self::replace_region_in_slice) with `slice` and
    /// `bytes_per_image` of 0.
    ///
    /// # Panics
    ///
    /// Panics if `region` has a depth greater than 1, or for any reason listed on
    /// [`get_bytes_in_slice`](Self::get_bytes_in_slice).
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn replace_region(
        &self,
        region: MTLRegion,
        level: usize,
        pixel_bytes: &[u8],
        bytes_per_row: usize,
    );

    /// Copies `pixel_bytes` into `region` of mip `level` of `slice`.
    ///
    /// The layout of `pixel_bytes` is as described on [`get_bytes_in_slice`](Self::get_bytes_in_slice). The copy
    /// doesn't wait for GPU work that uses the texture.
    ///
    /// # Panics
    ///
    /// Panics for any reason listed on [`get_bytes_in_slice`](Self::get_bytes_in_slice).
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn replace_region_in_slice(
        &self,
        region: MTLRegion,
        level: usize,
        slice: usize,
        pixel_bytes: &[u8],
        bytes_per_row: usize,
        bytes_per_image: usize,
    );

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

/// Checks a CPU copy of `region` against the texture and returns the number of bytes Metal reads or writes.
fn copy_len(
    texture: &ProtocolObject<dyn MTLTexture>,
    bytes_per_row: usize,
    bytes_per_image: usize,
    region: MTLRegion,
    level: usize,
    slice: usize,
) -> usize {
    let storage_mode = texture.storage_mode();
    assert!(
        storage_mode != MTLStorageMode::PRIVATE && storage_mode != MTLStorageMode::MEMORYLESS,
        "CPU copies need a texture with CPU-accessible storage, not {storage_mode:?}"
    );
    assert!(!texture.is_framebuffer_only(), "CPU copies can't access a framebuffer-only texture");
    assert_eq!(texture.sample_count(), 1, "CPU copies can't access a multisample texture");
    let pixel_format = texture.pixel_format();
    let (bytes_per_block, block_width, block_height) = pixel_format
        .bytes_per_block_and_block_size()
        .unwrap_or_else(|| panic!("{pixel_format:?} has no row-linear CPU layout"));
    let level_count = texture.mipmap_level_count();
    assert!(level < level_count, "mip level {level} is out of range for {level_count} levels");
    let faces = match texture.texture_type() {
        MTLTextureType::TYPE_CUBE | MTLTextureType::TYPE_CUBE_ARRAY => 6,
        _ => 1,
    };
    let slice_count = texture.array_length() * faces;
    assert!(slice < slice_count, "slice {slice} is out of range for {slice_count} slices");

    let MTLRegion {
        origin,
        size,
    } = region;
    assert!(size.width > 0 && size.height > 0 && size.depth > 0, "region {size:?} is empty");
    let level_width = (texture.width() >> level).max(1);
    let level_height = (texture.height() >> level).max(1);
    let level_depth = (texture.depth() >> level).max(1);
    for (start, length, level_extent, block_extent) in [
        (origin.x, size.width, level_width, block_width),
        (origin.y, size.height, level_height, block_height),
        (origin.z, size.depth, level_depth, 1),
    ] {
        assert!(
            length <= level_extent && start <= level_extent - length,
            "region {region:?} exceeds mip level {level} of size {level_width}x{level_height}x{level_depth}"
        );
        let end = start + length;
        assert!(
            start.is_multiple_of(block_extent) && (end.is_multiple_of(block_extent) || end == level_extent),
            "region {region:?} isn't aligned to {block_width}x{block_height} blocks of {pixel_format:?}"
        );
    }

    let row_bytes = size.width.div_ceil(block_width) * bytes_per_block;
    let rows = size.height.div_ceil(block_height);
    assert!(
        rows == 1 || bytes_per_row >= row_bytes,
        "bytes_per_row {bytes_per_row} is smaller than one row of {row_bytes} bytes"
    );
    let image_bytes = bytes_per_row
        .checked_mul(rows - 1)
        .and_then(|bytes| bytes.checked_add(row_bytes))
        .expect("image size overflows usize");
    assert!(
        size.depth == 1 || bytes_per_image >= image_bytes,
        "bytes_per_image {bytes_per_image} is smaller than one image of {image_bytes} bytes"
    );
    bytes_per_image
        .checked_mul(size.depth - 1)
        .and_then(|bytes| bytes.checked_add(image_bytes))
        .expect("copy size overflows usize")
}

impl MTLTextureExt for ProtocolObject<dyn MTLTexture> {
    fn get_bytes(
        &self,
        pixel_bytes: &mut [u8],
        bytes_per_row: usize,
        region: MTLRegion,
        level: usize,
    ) {
        self.get_bytes_in_slice(pixel_bytes, bytes_per_row, 0, region, level, 0);
    }

    fn get_bytes_in_slice(
        &self,
        pixel_bytes: &mut [u8],
        bytes_per_row: usize,
        bytes_per_image: usize,
        region: MTLRegion,
        level: usize,
        slice: usize,
    ) {
        let required = copy_len(self, bytes_per_row, bytes_per_image, region, level, slice);
        assert!(
            pixel_bytes.len() >= required,
            "pixel_bytes holds {} bytes but the copy writes {required}",
            pixel_bytes.len()
        );
        let pixel_bytes = NonNull::from(pixel_bytes).cast::<c_void>();
        unsafe {
            msg_send![
                self,
                getBytes: pixel_bytes,
                bytesPerRow: bytes_per_row,
                bytesPerImage: bytes_per_image,
                fromRegion: region,
                mipmapLevel: level,
                slice: slice,
            ]
        }
    }

    fn replace_region(
        &self,
        region: MTLRegion,
        level: usize,
        pixel_bytes: &[u8],
        bytes_per_row: usize,
    ) {
        self.replace_region_in_slice(region, level, 0, pixel_bytes, bytes_per_row, 0);
    }

    fn replace_region_in_slice(
        &self,
        region: MTLRegion,
        level: usize,
        slice: usize,
        pixel_bytes: &[u8],
        bytes_per_row: usize,
        bytes_per_image: usize,
    ) {
        let required = copy_len(self, bytes_per_row, bytes_per_image, region, level, slice);
        assert!(
            pixel_bytes.len() >= required,
            "pixel_bytes holds {} bytes but the copy reads {required}",
            pixel_bytes.len()
        );
        let pixel_bytes = NonNull::from(pixel_bytes).cast::<c_void>();
        unsafe {
            msg_send![
                self,
                replaceRegion: region,
                mipmapLevel: level,
                slice: slice,
                withBytes: pixel_bytes,
                bytesPerRow: bytes_per_row,
                bytesPerImage: bytes_per_image,
            ]
        }
    }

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

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use crate::{
        MTLDevice, MTLDeviceExt, MTLOrigin, MTLPixelFormat, MTLRegion, MTLSize, MTLStorageMode, MTLTextureDescriptor,
        MTLTextureExt, MTLTextureType,
    };

    #[test]
    fn copies_check_the_strided_layout_length() {
        let device = <dyn MTLDevice>::system_default().expect("Metal device");
        let descriptor = MTLTextureDescriptor::new();
        descriptor.set_texture_type(MTLTextureType::TYPE_3D);
        descriptor.set_pixel_format(MTLPixelFormat::RGBA8_UNORM);
        descriptor.set_width(3);
        descriptor.set_height(2);
        descriptor.set_depth(2);
        descriptor.set_storage_mode(MTLStorageMode::SHARED);
        let texture = device.new_texture_with_descriptor(&descriptor).expect("texture");
        let region = MTLRegion {
            origin: MTLOrigin {
                x: 0,
                y: 0,
                z: 0,
            },
            size: MTLSize {
                width: 3,
                height: 2,
                depth: 2,
            },
        };
        // Rows of 12 bytes padded to 16, images of 28 bytes padded to 32: 32 + 16 + 12 bytes.
        let source: Vec<u8> = (0..60).collect();
        texture.replace_region_in_slice(region, 0, 0, &source, 16, 32);
        let mut copy = vec![0; 60];
        texture.get_bytes_in_slice(&mut copy, 16, 32, region, 0, 0);
        for offset in [0, 16, 32, 48] {
            assert_eq!(copy[offset..offset + 12], source[offset..offset + 12]);
        }

        assert!(
            catch_unwind(AssertUnwindSafe(|| texture.get_bytes_in_slice(&mut copy[..59], 16, 32, region, 0, 0)))
                .is_err()
        );
        assert!(catch_unwind(AssertUnwindSafe(|| texture.replace_region(region, 0, &source, 16))).is_err());
        let outside = MTLRegion {
            origin: MTLOrigin {
                x: 1,
                y: 0,
                z: 0,
            },
            ..region
        };
        assert!(
            catch_unwind(AssertUnwindSafe(|| texture.get_bytes_in_slice(&mut copy, 16, 32, outside, 0, 0))).is_err()
        );
    }
}
