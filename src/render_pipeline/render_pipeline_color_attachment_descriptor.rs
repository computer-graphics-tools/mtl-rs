use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLBlendFactor, MTLBlendOperation, MTLColorWriteMask, MTLPixelFormat};

extern_class!(
    /// The pixel format and blend state of one color attachment of a render pipeline.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpipelinecolorattachmentdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPipelineColorAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPipelineColorAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPipelineColorAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPipelineColorAttachmentDescriptor {}
);

impl MTLRenderPipelineColorAttachmentDescriptor {
    extern_methods!(
        /// The pixel format. Defaults to [`MTLPixelFormat::INVALID`].
        #[unsafe(method(pixelFormat))]
        #[unsafe(method_family = none)]
        pub fn pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`pixel_format`][Self::pixel_format].
        #[unsafe(method(setPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_pixel_format(
            &self,
            pixel_format: MTLPixelFormat,
        );

        /// Whether blending is enabled. Defaults to `false`.
        #[unsafe(method(isBlendingEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_blending_enabled(&self) -> bool;

        /// Setter for [`is_blending_enabled`][Self::is_blending_enabled].
        #[unsafe(method(setBlendingEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_blending_enabled(
            &self,
            enabled: bool,
        );

        /// The source RGB blend factor. Defaults to [`MTLBlendFactor::ONE`].
        #[unsafe(method(sourceRGBBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn source_rgb_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`source_rgb_blend_factor`][Self::source_rgb_blend_factor].
        #[unsafe(method(setSourceRGBBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_source_rgb_blend_factor(
            &self,
            factor: MTLBlendFactor,
        );

        /// The destination RGB blend factor. Defaults to [`MTLBlendFactor::ZERO`].
        #[unsafe(method(destinationRGBBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn destination_rgb_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`destination_rgb_blend_factor`][Self::destination_rgb_blend_factor].
        #[unsafe(method(setDestinationRGBBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_destination_rgb_blend_factor(
            &self,
            factor: MTLBlendFactor,
        );

        /// The RGB blend operation. Defaults to [`MTLBlendOperation::ADD`].
        #[unsafe(method(rgbBlendOperation))]
        #[unsafe(method_family = none)]
        pub fn rgb_blend_operation(&self) -> MTLBlendOperation;

        /// Setter for [`rgb_blend_operation`][Self::rgb_blend_operation].
        #[unsafe(method(setRgbBlendOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_rgb_blend_operation(
            &self,
            op: MTLBlendOperation,
        );

        /// The source alpha blend factor. Defaults to [`MTLBlendFactor::ONE`].
        #[unsafe(method(sourceAlphaBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn source_alpha_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`source_alpha_blend_factor`][Self::source_alpha_blend_factor].
        #[unsafe(method(setSourceAlphaBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_source_alpha_blend_factor(
            &self,
            factor: MTLBlendFactor,
        );

        /// The destination alpha blend factor. Defaults to [`MTLBlendFactor::ZERO`].
        #[unsafe(method(destinationAlphaBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn destination_alpha_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`destination_alpha_blend_factor`][Self::destination_alpha_blend_factor].
        #[unsafe(method(setDestinationAlphaBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_destination_alpha_blend_factor(
            &self,
            factor: MTLBlendFactor,
        );

        /// The alpha blend operation. Defaults to [`MTLBlendOperation::ADD`].
        #[unsafe(method(alphaBlendOperation))]
        #[unsafe(method_family = none)]
        pub fn alpha_blend_operation(&self) -> MTLBlendOperation;

        /// Setter for [`alpha_blend_operation`][Self::alpha_blend_operation].
        #[unsafe(method(setAlphaBlendOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_alpha_blend_operation(
            &self,
            op: MTLBlendOperation,
        );

        /// The color channels to write. Defaults to [`MTLColorWriteMask::All`].
        #[unsafe(method(writeMask))]
        #[unsafe(method_family = none)]
        pub fn write_mask(&self) -> MTLColorWriteMask;

        /// Setter for [`write_mask`][Self::write_mask].
        #[unsafe(method(setWriteMask:))]
        #[unsafe(method_family = none)]
        pub fn set_write_mask(
            &self,
            mask: MTLColorWriteMask,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPipelineColorAttachmentDescriptor {
    extern_methods!(
        /// Initializes a newly allocated color attachment descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a color attachment descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRenderPipelineColorAttachmentDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        pixel_format: Option<MTLPixelFormat>,
        blending_enabled: Option<bool>,
        source_rgb_blend_factor: Option<MTLBlendFactor>,
        destination_rgb_blend_factor: Option<MTLBlendFactor>,
        rgb_blend_operation: Option<MTLBlendOperation>,
        source_alpha_blend_factor: Option<MTLBlendFactor>,
        destination_alpha_blend_factor: Option<MTLBlendFactor>,
        alpha_blend_operation: Option<MTLBlendOperation>,
        write_mask: Option<MTLColorWriteMask>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(pixel_format) = pixel_format {
            descriptor.set_pixel_format(pixel_format);
        }
        if let Some(blending_enabled) = blending_enabled {
            descriptor.set_blending_enabled(blending_enabled);
        }
        if let Some(source_rgb_blend_factor) = source_rgb_blend_factor {
            descriptor.set_source_rgb_blend_factor(source_rgb_blend_factor);
        }
        if let Some(destination_rgb_blend_factor) = destination_rgb_blend_factor {
            descriptor.set_destination_rgb_blend_factor(destination_rgb_blend_factor);
        }
        if let Some(rgb_blend_operation) = rgb_blend_operation {
            descriptor.set_rgb_blend_operation(rgb_blend_operation);
        }
        if let Some(source_alpha_blend_factor) = source_alpha_blend_factor {
            descriptor.set_source_alpha_blend_factor(source_alpha_blend_factor);
        }
        if let Some(destination_alpha_blend_factor) = destination_alpha_blend_factor {
            descriptor.set_destination_alpha_blend_factor(destination_alpha_blend_factor);
        }
        if let Some(alpha_blend_operation) = alpha_blend_operation {
            descriptor.set_alpha_blend_operation(alpha_blend_operation);
        }
        if let Some(write_mask) = write_mask {
            descriptor.set_write_mask(write_mask);
        }
        descriptor
    }
}
