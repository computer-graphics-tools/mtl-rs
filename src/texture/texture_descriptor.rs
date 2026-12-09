use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{
    MTLCPUCacheMode, MTLHazardTrackingMode, MTLPixelFormat, MTLResourceOptions, MTLSparsePageSize, MTLStorageMode,
    MTLTextureCompressionType, MTLTextureSwizzleChannels, MTLTextureType, MTLTextureUsage,
};

extern_class!(
    /// An object that you use to configure new Metal texture objects.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexturedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTextureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTextureDescriptor {}
);

unsafe impl CopyingHelper for MTLTextureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTextureDescriptor {}
);

impl MTLTextureDescriptor {
    extern_methods!(
        /// Creates a texture descriptor for a common 2D texture.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(texture2DDescriptorWithPixelFormat:width:height:mipmapped:))]
        #[unsafe(method_family = none)]
        pub fn texture_2d_descriptor(
            pixel_format: MTLPixelFormat,
            width: usize,
            height: usize,
            mipmapped: bool,
        ) -> Retained<MTLTextureDescriptor>;

        /// Creates a texture descriptor for a common cube texture.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(textureCubeDescriptorWithPixelFormat:size:mipmapped:))]
        #[unsafe(method_family = none)]
        pub fn texture_cube_descriptor(
            pixel_format: MTLPixelFormat,
            size: usize,
            mipmapped: bool,
        ) -> Retained<MTLTextureDescriptor>;

        /// Creates a texture descriptor for a common texture buffer.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(textureBufferDescriptorWithPixelFormat:width:resourceOptions:usage:))]
        #[unsafe(method_family = none)]
        pub fn texture_buffer_descriptor(
            pixel_format: MTLPixelFormat,
            width: usize,
            resource_options: MTLResourceOptions,
            usage: MTLTextureUsage,
        ) -> Retained<MTLTextureDescriptor>;

        /// The overall type of the texture to be created. The default value is [`MTLTextureType::TYPE_2D`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        pub fn texture_type(&self) -> MTLTextureType;

        /// Setter for [`texture_type`](Self::texture_type).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setTextureType:))]
        #[unsafe(method_family = none)]
        pub fn set_texture_type(
            &self,
            texture_type: MTLTextureType,
        );

        /// The pixel format to use when allocating this texture.
        ///
        /// This is also the pixel format that will be used when the caller writes or reads pixels from this texture.
        /// The default value is [`MTLPixelFormat::RGBA8_UNORM`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(pixelFormat))]
        #[unsafe(method_family = none)]
        pub fn pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`pixel_format`](Self::pixel_format).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_pixel_format(
            &self,
            pixel_format: MTLPixelFormat,
        );

        /// The width of the texture to create. The default value is 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(width))]
        #[unsafe(method_family = none)]
        pub fn width(&self) -> usize;

        /// Setter for [`width`](Self::width).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_width(
            &self,
            width: usize,
        );

        /// The height of the texture to create. The default value is 1.
        ///
        /// If allocating a 1D texture, height must be 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(height))]
        #[unsafe(method_family = none)]
        pub fn height(&self) -> usize;

        /// Setter for [`height`](Self::height).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setHeight:))]
        #[unsafe(method_family = none)]
        pub fn set_height(
            &self,
            height: usize,
        );

        /// The depth of the texture to create. The default value is 1.
        ///
        /// When allocating any texture types other than 3D, depth must be 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(depth))]
        #[unsafe(method_family = none)]
        pub fn depth(&self) -> usize;

        /// Setter for [`depth`](Self::depth).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setDepth:))]
        #[unsafe(method_family = none)]
        pub fn set_depth(
            &self,
            depth: usize,
        );

        /// The number of mipmap levels to allocate. The default value is 1.
        ///
        /// When creating buffer and multisample textures, the mipmap level count must be 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(mipmapLevelCount))]
        #[unsafe(method_family = none)]
        pub fn mipmap_level_count(&self) -> usize;

        /// Setter for [`mipmap_level_count`](Self::mipmap_level_count).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setMipmapLevelCount:))]
        #[unsafe(method_family = none)]
        pub fn set_mipmap_level_count(
            &self,
            mipmap_level_count: usize,
        );

        /// The number of samples in the texture to create. The default value is 1.
        ///
        /// When creating buffer textures the sample count must be 1. Implementations may round sample counts up to the next supported value.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(sampleCount))]
        #[unsafe(method_family = none)]
        pub fn sample_count(&self) -> usize;

        /// Setter for [`sample_count`](Self::sample_count).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_count(
            &self,
            sample_count: usize,
        );

        /// The number of array elements to allocate. The default value is 1.
        ///
        /// When allocating any non-array texture type, the array length has to be 1. Otherwise it must be set to something greater than 1 and less than 2048.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(arrayLength))]
        #[unsafe(method_family = none)]
        pub fn array_length(&self) -> usize;

        /// Setter for [`array_length`](Self::array_length).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setArrayLength:))]
        #[unsafe(method_family = none)]
        pub fn set_array_length(
            &self,
            array_length: usize,
        );

        /// Options to control memory allocation parameters, etc.
        ///
        /// Contains a packed set of the [`storage_mode`](Self::storage_mode), [`cpu_cache_mode`](Self::cpu_cache_mode)
        /// and [`hazard_tracking_mode`](Self::hazard_tracking_mode) properties.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(resourceOptions))]
        #[unsafe(method_family = none)]
        pub fn resource_options(&self) -> MTLResourceOptions;

        /// Setter for [`resource_options`](Self::resource_options).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setResourceOptions:))]
        #[unsafe(method_family = none)]
        pub fn set_resource_options(
            &self,
            resource_options: MTLResourceOptions,
        );

        /// CPU cache mode of the texture resource.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(cpuCacheMode))]
        #[unsafe(method_family = none)]
        pub fn cpu_cache_mode(&self) -> MTLCPUCacheMode;

        /// Setter for [`cpu_cache_mode`](Self::cpu_cache_mode).
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(setCpuCacheMode:))]
        #[unsafe(method_family = none)]
        pub fn set_cpu_cache_mode(
            &self,
            cpu_cache_mode: MTLCPUCacheMode,
        );

        /// Storage mode of the texture resource.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(storageMode))]
        #[unsafe(method_family = none)]
        pub fn storage_mode(&self) -> MTLStorageMode;

        /// Setter for [`storage_mode`](Self::storage_mode).
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(setStorageMode:))]
        #[unsafe(method_family = none)]
        pub fn set_storage_mode(
            &self,
            storage_mode: MTLStorageMode,
        );

        /// Hazard tracking mode for the texture. The default value is [`MTLHazardTrackingMode::DEFAULT`].
        ///
        /// For resources created from the device, [`MTLHazardTrackingMode::DEFAULT`] is treated as [`MTLHazardTrackingMode::TRACKED`].
        /// For resources created on a heap, [`MTLHazardTrackingMode::DEFAULT`] is treated as the hazard tracking mode of the heap itself.
        /// In either case, it is possible to opt-out of hazard tracking by setting [`MTLHazardTrackingMode::UNTRACKED`].
        /// It is not possible to opt-in to hazard tracking on a heap that itself is not hazard tracked.
        /// For optimal performance, perform hazard tracking manually through [`MTLFence`](crate::MTLFence) or [`MTLEvent`](crate::MTLEvent) instead.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(hazardTrackingMode))]
        #[unsafe(method_family = none)]
        pub fn hazard_tracking_mode(&self) -> MTLHazardTrackingMode;

        /// Setter for [`hazard_tracking_mode`](Self::hazard_tracking_mode).
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(setHazardTrackingMode:))]
        #[unsafe(method_family = none)]
        pub fn set_hazard_tracking_mode(
            &self,
            hazard_tracking_mode: MTLHazardTrackingMode,
        );

        /// Description of texture usage.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(usage))]
        #[unsafe(method_family = none)]
        pub fn usage(&self) -> MTLTextureUsage;

        /// Setter for [`usage`](Self::usage).
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(setUsage:))]
        #[unsafe(method_family = none)]
        pub fn set_usage(
            &self,
            usage: MTLTextureUsage,
        );

        /// Allow GPU-optimization for the contents of this texture. The default value is `true`.
        ///
        /// Useful for opting-out of GPU-optimization when implicit optimization (e.g. render-target writes) is
        /// regressing CPU-read-back performance. See the documentation for the optimize-contents-for-GPU-access and
        /// optimize-contents-for-CPU-access methods of [`MTLBlitCommandEncoder`](crate::MTLBlitCommandEncoder).
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(allowGPUOptimizedContents))]
        #[unsafe(method_family = none)]
        pub fn allow_gpu_optimized_contents(&self) -> bool;

        /// Setter for [`allow_gpu_optimized_contents`](Self::allow_gpu_optimized_contents).
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(setAllowGPUOptimizedContents:))]
        #[unsafe(method_family = none)]
        pub fn set_allow_gpu_optimized_contents(
            &self,
            allow_gpu_optimized_contents: bool,
        );

        /// Controls how the texture contents will be compressed when written to by the GPU.
        ///
        /// Compression can be used to reduce the bandwidth usage and storage requirements of a texture.
        ///
        /// The default compression type is lossless, meaning that no loss of precision will occur when the texture content is modified.
        /// Losslessly compressed textures may benefit from reduced bandwidth usage when regions of correlated color values are written, but do not benefit from reduced storage requirements.
        /// Enabling lossy compression for textures that can tolerate some precision loss will guarantee both reduced bandwidth usage and reduced storage requirements.
        /// The amount of precision loss depends on the color values stored; regions with correlated color values can be represented with limited to no precision loss, whereas regions with unrelated color values suffer more precision loss.
        /// Enabling lossy compression requires both [`storage_mode`](Self::storage_mode) to be [`MTLStorageMode::PRIVATE`] and [`allow_gpu_optimized_contents`](Self::allow_gpu_optimized_contents) to be `true`, and cannot be combined with either [`MTLTextureUsage::PIXEL_FORMAT_VIEW`], [`MTLTextureUsage::SHADER_WRITE`], [`MTLTextureUsage::SHADER_ATOMIC`], [`MTLTextureType::TYPE_1D`], [`MTLTextureType::TYPE_1D_ARRAY`] or [`MTLTextureType::TEXTURE_BUFFER`].
        /// Moreover, not all [`MTLPixelFormat`] values are supported with lossy compression; verify that the [`MTLDevice`](crate::MTLDevice)'s GPU family supports the lossy compression feature for the requested pixel format.
        /// Set [`allow_gpu_optimized_contents`](Self::allow_gpu_optimized_contents) to `false` to opt out of both lossless and lossy compression; such textures do not benefit from either reduced bandwidth usage or reduced storage requirements, but have predictable CPU readback performance.
        ///
        /// Availability: macOS 12.5+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(compressionType))]
        #[unsafe(method_family = none)]
        pub fn compression_type(&self) -> MTLTextureCompressionType;

        /// Setter for [`compression_type`](Self::compression_type).
        ///
        /// Availability: macOS 12.5+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setCompressionType:))]
        #[unsafe(method_family = none)]
        pub fn set_compression_type(
            &self,
            compression_type: MTLTextureCompressionType,
        );

        /// Channel swizzle to use when reading or sampling from the texture.
        ///
        /// The default value is [`MTLTextureSwizzleChannels::DEFAULT`].
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(swizzle))]
        #[unsafe(method_family = none)]
        pub fn swizzle(&self) -> MTLTextureSwizzleChannels;

        /// Setter for [`swizzle`](Self::swizzle).
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(setSwizzle:))]
        #[unsafe(method_family = none)]
        pub fn set_swizzle(
            &self,
            swizzle: MTLTextureSwizzleChannels,
        );
    );

    /// Determines the page size for a placement sparse texture.
    ///
    /// Set this property to `Some` to create a *placement sparse texture*.
    ///
    /// Placement sparse textures are instances of [`MTLTexture`](crate::MTLTexture) that you assign memory to using
    /// an [`MTLHeap`](crate::MTLHeap) instance of type [`MTLHeapType::PLACEMENT`](crate::MTLHeapType::PLACEMENT) and
    /// a [`MTLHeapDescriptor::max_compatible_placement_sparse_page_size`](crate::MTLHeapDescriptor::max_compatible_placement_sparse_page_size)
    /// at least as large as the [`MTLSparsePageSize`] value you assign to this property.
    ///
    /// This value is 0 by default, which maps to `None`.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn placement_sparse_page_size(&self) -> Option<MTLSparsePageSize> {
        let page_size: MTLSparsePageSize = unsafe { msg_send![self, placementSparsePageSize] };
        (page_size.0 != 0).then_some(page_size)
    }

    /// Setter for [`placement_sparse_page_size`](Self::placement_sparse_page_size); `None` disables placement sparse.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn set_placement_sparse_page_size(
        &self,
        placement_sparse_page_size: Option<MTLSparsePageSize>,
    ) {
        let raw = placement_sparse_page_size.map_or(0, |page_size| page_size.0);
        unsafe {
            let _: () = msg_send![self, setPlacementSparsePageSize: raw];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLTextureDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLTextureDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        texture_type: Option<MTLTextureType>,
        pixel_format: Option<MTLPixelFormat>,
        width: Option<usize>,
        height: Option<usize>,
        depth: Option<usize>,
        mipmap_level_count: Option<usize>,
        sample_count: Option<usize>,
        array_length: Option<usize>,
        resource_options: Option<MTLResourceOptions>,
        cpu_cache_mode: Option<MTLCPUCacheMode>,
        storage_mode: Option<MTLStorageMode>,
        hazard_tracking_mode: Option<MTLHazardTrackingMode>,
        usage: Option<MTLTextureUsage>,
        allow_gpu_optimized_contents: Option<bool>,
        compression_type: Option<MTLTextureCompressionType>,
        swizzle: Option<MTLTextureSwizzleChannels>,
        placement_sparse_page_size: Option<MTLSparsePageSize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(texture_type) = texture_type {
            descriptor.set_texture_type(texture_type);
        }
        if let Some(pixel_format) = pixel_format {
            descriptor.set_pixel_format(pixel_format);
        }
        if let Some(width) = width {
            descriptor.set_width(width);
        }
        if let Some(height) = height {
            descriptor.set_height(height);
        }
        if let Some(depth) = depth {
            descriptor.set_depth(depth);
        }
        if let Some(mipmap_level_count) = mipmap_level_count {
            descriptor.set_mipmap_level_count(mipmap_level_count);
        }
        if let Some(sample_count) = sample_count {
            descriptor.set_sample_count(sample_count);
        }
        if let Some(array_length) = array_length {
            descriptor.set_array_length(array_length);
        }
        if let Some(resource_options) = resource_options {
            descriptor.set_resource_options(resource_options);
        }
        if let Some(cpu_cache_mode) = cpu_cache_mode {
            descriptor.set_cpu_cache_mode(cpu_cache_mode);
        }
        if let Some(storage_mode) = storage_mode {
            descriptor.set_storage_mode(storage_mode);
        }
        if let Some(hazard_tracking_mode) = hazard_tracking_mode {
            descriptor.set_hazard_tracking_mode(hazard_tracking_mode);
        }
        if let Some(usage) = usage {
            descriptor.set_usage(usage);
        }
        if let Some(allow_gpu_optimized_contents) = allow_gpu_optimized_contents {
            descriptor.set_allow_gpu_optimized_contents(allow_gpu_optimized_contents);
        }
        if let Some(compression_type) = compression_type {
            descriptor.set_compression_type(compression_type);
        }
        if let Some(swizzle) = swizzle {
            descriptor.set_swizzle(swizzle);
        }
        if let Some(placement_sparse_page_size) = placement_sparse_page_size {
            descriptor.set_placement_sparse_page_size(Some(placement_sparse_page_size));
        }
        descriptor
    }
}
