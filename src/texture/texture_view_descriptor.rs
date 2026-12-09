use core::ops::Range;

use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSRange};

use crate::{MTLPixelFormat, MTLTextureSwizzleChannels, MTLTextureType};

extern_class!(
    /// Describes a texture view to create with [`MTLTexture::new_texture_view_with_descriptor`](crate::MTLTexture::new_texture_view_with_descriptor).
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltextureviewdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTextureViewDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTextureViewDescriptor {}
);

unsafe impl CopyingHelper for MTLTextureViewDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTextureViewDescriptor {}
);

impl MTLTextureViewDescriptor {
    extern_methods!(
        /// A desired pixel format of a texture view.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(pixelFormat))]
        #[unsafe(method_family = none)]
        pub fn pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`pixel_format`](Self::pixel_format).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_pixel_format(
            &self,
            pixel_format: MTLPixelFormat,
        );

        /// A desired texture type of a texture view.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        pub fn texture_type(&self) -> MTLTextureType;

        /// Setter for [`texture_type`](Self::texture_type).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setTextureType:))]
        #[unsafe(method_family = none)]
        pub fn set_texture_type(
            &self,
            texture_type: MTLTextureType,
        );

        /// A desired swizzle format of a texture view.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(swizzle))]
        #[unsafe(method_family = none)]
        pub fn swizzle(&self) -> MTLTextureSwizzleChannels;

        /// Setter for [`swizzle`](Self::swizzle).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setSwizzle:))]
        #[unsafe(method_family = none)]
        pub fn set_swizzle(
            &self,
            swizzle: MTLTextureSwizzleChannels,
        );

        /// The minimum level of detail for texture views you create with the descriptor.
        ///
        /// The property configures the lower limit of the level-of-detail (LOD) range that texture operations access
        /// for texture views you create with the descriptor. When the GPU calculates a mipmap level, it applies the
        /// value of this property as the final step, after clamping the sampler LOD and applying the texture view
        /// level range offsets. The default value is 0.0.
        ///
        /// Each of the following texture operations has a requirement for the `min_lod` value:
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
        pub fn min_lod(&self) -> f32;

        /// Setter for [`min_lod`](Self::min_lod).
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(setMinLOD:))]
        #[unsafe(method_family = none)]
        pub fn set_min_lod(
            &self,
            min_lod: f32,
        );
    );

    /// A desired range of mip levels of a texture view.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn level_range(&self) -> Range<usize> {
        let ns_range: NSRange = unsafe { msg_send![self, levelRange] };
        ns_range.into()
    }

    /// Setter for [`level_range`](Self::level_range).
    ///
    /// # Panics
    ///
    /// Panics if `level_range.start` exceeds `level_range.end`.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn set_level_range(
        &self,
        level_range: Range<usize>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLevelRange: NSRange::from(level_range)];
        }
    }

    /// A desired range of slices of a texture view.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn slice_range(&self) -> Range<usize> {
        let ns_range: NSRange = unsafe { msg_send![self, sliceRange] };
        ns_range.into()
    }

    /// Setter for [`slice_range`](Self::slice_range).
    ///
    /// # Panics
    ///
    /// Panics if `slice_range.start` exceeds `slice_range.end`.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn set_slice_range(
        &self,
        slice_range: Range<usize>,
    ) {
        unsafe {
            let _: () = msg_send![self, setSliceRange: NSRange::from(slice_range)];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLTextureViewDescriptor {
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
impl MTLTextureViewDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        pixel_format: Option<MTLPixelFormat>,
        texture_type: Option<MTLTextureType>,
        swizzle: Option<MTLTextureSwizzleChannels>,
        level_range: Option<Range<usize>>,
        slice_range: Option<Range<usize>>,
        min_lod: Option<f32>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(pixel_format) = pixel_format {
            descriptor.set_pixel_format(pixel_format);
        }
        if let Some(texture_type) = texture_type {
            descriptor.set_texture_type(texture_type);
        }
        if let Some(swizzle) = swizzle {
            descriptor.set_swizzle(swizzle);
        }
        if let Some(level_range) = level_range {
            descriptor.set_level_range(level_range);
        }
        if let Some(slice_range) = slice_range {
            descriptor.set_slice_range(slice_range);
        }
        if let Some(min_lod) = min_lod {
            descriptor.set_min_lod(min_lod);
        }
        descriptor
    }
}
