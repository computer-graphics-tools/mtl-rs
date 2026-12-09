use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

use super::{
    MTLSamplerAddressMode, MTLSamplerBorderColor, MTLSamplerMinMagFilter, MTLSamplerMipFilter, MTLSamplerReductionMode,
};
use crate::MTLCompareFunction;

extern_class!(
    /// A mutable descriptor used to configure a sampler.
    ///
    /// When complete, this can be used to create an immutable [`MTLSamplerState`](crate::MTLSamplerState).
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsamplerdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLSamplerDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLSamplerDescriptor {}
);

unsafe impl CopyingHelper for MTLSamplerDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLSamplerDescriptor {}
);

impl MTLSamplerDescriptor {
    extern_methods!(
        /// Filter option for combining texels within a mipmap level when the sample footprint is larger than a pixel
        /// (minification).
        ///
        /// The default value is [`MTLSamplerMinMagFilter::NEAREST`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(minFilter))]
        #[unsafe(method_family = none)]
        pub fn min_filter(&self) -> MTLSamplerMinMagFilter;

        /// Setter for [`min_filter`](Self::min_filter).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setMinFilter:))]
        #[unsafe(method_family = none)]
        pub fn set_min_filter(
            &self,
            min_filter: MTLSamplerMinMagFilter,
        );

        /// Filter option for combining texels within a mipmap level when the sample footprint is smaller than a pixel
        /// (magnification).
        ///
        /// The default value is [`MTLSamplerMinMagFilter::NEAREST`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(magFilter))]
        #[unsafe(method_family = none)]
        pub fn mag_filter(&self) -> MTLSamplerMinMagFilter;

        /// Setter for [`mag_filter`](Self::mag_filter).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setMagFilter:))]
        #[unsafe(method_family = none)]
        pub fn set_mag_filter(
            &self,
            mag_filter: MTLSamplerMinMagFilter,
        );

        /// Filter options for filtering between two mipmap levels.
        ///
        /// The default value is [`MTLSamplerMipFilter::NOT_MIPMAPPED`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(mipFilter))]
        #[unsafe(method_family = none)]
        pub fn mip_filter(&self) -> MTLSamplerMipFilter;

        /// Setter for [`mip_filter`](Self::mip_filter).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setMipFilter:))]
        #[unsafe(method_family = none)]
        pub fn set_mip_filter(
            &self,
            mip_filter: MTLSamplerMipFilter,
        );

        /// The number of samples that can be taken to improve quality of sample footprints that are anisotropic.
        ///
        /// The default value is 1.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(maxAnisotropy))]
        #[unsafe(method_family = none)]
        pub fn max_anisotropy(&self) -> usize;

        /// Setter for [`max_anisotropy`](Self::max_anisotropy).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setMaxAnisotropy:))]
        #[unsafe(method_family = none)]
        pub fn set_max_anisotropy(
            &self,
            max_anisotropy: usize,
        );

        /// The wrap mode for the S texture coordinate. The default value is [`MTLSamplerAddressMode::CLAMP_TO_EDGE`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(sAddressMode))]
        #[unsafe(method_family = none)]
        pub fn s_address_mode(&self) -> MTLSamplerAddressMode;

        /// Setter for [`s_address_mode`](Self::s_address_mode).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setSAddressMode:))]
        #[unsafe(method_family = none)]
        pub fn set_s_address_mode(
            &self,
            mode: MTLSamplerAddressMode,
        );

        /// The wrap mode for the T texture coordinate. The default value is [`MTLSamplerAddressMode::CLAMP_TO_EDGE`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(tAddressMode))]
        #[unsafe(method_family = none)]
        pub fn t_address_mode(&self) -> MTLSamplerAddressMode;

        /// Setter for [`t_address_mode`](Self::t_address_mode).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setTAddressMode:))]
        #[unsafe(method_family = none)]
        pub fn set_t_address_mode(
            &self,
            mode: MTLSamplerAddressMode,
        );

        /// The wrap mode for the R texture coordinate. The default value is [`MTLSamplerAddressMode::CLAMP_TO_EDGE`].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(rAddressMode))]
        #[unsafe(method_family = none)]
        pub fn r_address_mode(&self) -> MTLSamplerAddressMode;

        /// Setter for [`r_address_mode`](Self::r_address_mode).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setRAddressMode:))]
        #[unsafe(method_family = none)]
        pub fn set_r_address_mode(
            &self,
            mode: MTLSamplerAddressMode,
        );

        /// The border color used when an address mode is [`MTLSamplerAddressMode::CLAMP_TO_BORDER_COLOR`], one of the
        /// predefined [`MTLSamplerBorderColor`] values.
        ///
        /// Availability: macOS 10.12+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(borderColor))]
        #[unsafe(method_family = none)]
        pub fn border_color(&self) -> MTLSamplerBorderColor;

        /// Setter for [`border_color`](Self::border_color).
        ///
        /// Availability: macOS 10.12+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(setBorderColor:))]
        #[unsafe(method_family = none)]
        pub fn set_border_color(
            &self,
            color: MTLSamplerBorderColor,
        );

        /// The reduction mode for filtering contributing samples.
        ///
        /// The default value is [`MTLSamplerReductionMode::WEIGHTED_AVERAGE`]. The sampler ignores this property if
        /// any of the following holds:
        /// - [`mip_filter`](Self::mip_filter) is [`MTLSamplerMipFilter::NOT_MIPMAPPED`].
        /// - [`mip_filter`](Self::mip_filter) is [`MTLSamplerMipFilter::NEAREST`].
        /// - [`min_filter`](Self::min_filter) is [`MTLSamplerMinMagFilter::NEAREST`].
        /// - [`mag_filter`](Self::mag_filter) is [`MTLSamplerMinMagFilter::NEAREST`].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(reductionMode))]
        #[unsafe(method_family = none)]
        pub fn reduction_mode(&self) -> MTLSamplerReductionMode;

        /// Setter for [`reduction_mode`](Self::reduction_mode).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setReductionMode:))]
        #[unsafe(method_family = none)]
        pub fn set_reduction_mode(
            &self,
            mode: MTLSamplerReductionMode,
        );

        /// If `true`, texture coordinates are from 0 to 1. If `false`, texture coordinates are 0..width, 0..height.
        ///
        /// Defaults to `true`. Non-normalized coordinates should only be used with 1D and 2D textures with the
        /// [`MTLSamplerAddressMode::CLAMP_TO_EDGE`] wrap mode, otherwise the results of sampling are undefined.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(normalizedCoordinates))]
        #[unsafe(method_family = none)]
        pub fn normalized_coordinates(&self) -> bool;

        /// Setter for [`normalized_coordinates`](Self::normalized_coordinates).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setNormalizedCoordinates:))]
        #[unsafe(method_family = none)]
        pub fn set_normalized_coordinates(
            &self,
            normalized_coordinates: bool,
        );

        /// The minimum level of detail that will be used when sampling from a texture.
        ///
        /// The default value is 0.0. Clamp values are ignored for texture sample variants that specify an explicit
        /// level of detail.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(lodMinClamp))]
        #[unsafe(method_family = none)]
        pub fn lod_min_clamp(&self) -> f32;

        /// Setter for [`lod_min_clamp`](Self::lod_min_clamp).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setLodMinClamp:))]
        #[unsafe(method_family = none)]
        pub fn set_lod_min_clamp(
            &self,
            lod_min_clamp: f32,
        );

        /// The maximum level of detail that will be used when sampling from a texture.
        ///
        /// The default value is [`f32::MAX`]. Clamp values are ignored for texture sample variants that specify an
        /// explicit level of detail.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(lodMaxClamp))]
        #[unsafe(method_family = none)]
        pub fn lod_max_clamp(&self) -> f32;

        /// Setter for [`lod_max_clamp`](Self::lod_max_clamp).
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setLodMaxClamp:))]
        #[unsafe(method_family = none)]
        pub fn set_lod_max_clamp(
            &self,
            lod_max_clamp: f32,
        );

        /// If `true`, an average level of detail will be used when sampling from a texture. If `false`, no averaging
        /// is performed.
        ///
        /// Defaults to `false`. This option is a performance hint. An implementation is free to ignore this property.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 9.0+
        #[unsafe(method(lodAverage))]
        #[unsafe(method_family = none)]
        pub fn lod_average(&self) -> bool;

        /// Setter for [`lod_average`](Self::lod_average).
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 9.0+
        #[unsafe(method(setLodAverage:))]
        #[unsafe(method_family = none)]
        pub fn set_lod_average(
            &self,
            lod_average: bool,
        );

        /// The level-of-detail (LOD) bias when sampling from a texture.
        ///
        /// The default value is 0.0. The precision format is S4.6, and the range is -16.0 to 15.999.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(lodBias))]
        #[unsafe(method_family = none)]
        pub fn lod_bias(&self) -> f32;

        /// Setter for [`lod_bias`](Self::lod_bias).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setLodBias:))]
        #[unsafe(method_family = none)]
        pub fn set_lod_bias(
            &self,
            lod_bias: f32,
        );

        /// The comparison function used when sampling shadow maps. The default value is [`MTLCompareFunction::NEVER`].
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(compareFunction))]
        #[unsafe(method_family = none)]
        pub fn compare_function(&self) -> MTLCompareFunction;

        /// Setter for [`compare_function`](Self::compare_function).
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(setCompareFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_compare_function(
            &self,
            compare_function: MTLCompareFunction,
        );

        /// `true` if the sampler can be used inside an argument buffer.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(supportArgumentBuffers))]
        #[unsafe(method_family = none)]
        pub fn support_argument_buffers(&self) -> bool;

        /// Setter for [`support_argument_buffers`](Self::support_argument_buffers).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setSupportArgumentBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_support_argument_buffers(
            &self,
            support_argument_buffers: bool,
        );
    );

    /// A string to help identify the created object.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Setter for [`label`](Self::label); `None` clears it.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLSamplerDescriptor {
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
impl MTLSamplerDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        min_filter: Option<MTLSamplerMinMagFilter>,
        mag_filter: Option<MTLSamplerMinMagFilter>,
        mip_filter: Option<MTLSamplerMipFilter>,
        max_anisotropy: Option<usize>,
        s_address_mode: Option<MTLSamplerAddressMode>,
        t_address_mode: Option<MTLSamplerAddressMode>,
        r_address_mode: Option<MTLSamplerAddressMode>,
        border_color: Option<MTLSamplerBorderColor>,
        reduction_mode: Option<MTLSamplerReductionMode>,
        normalized_coordinates: Option<bool>,
        lod_min_clamp: Option<f32>,
        lod_max_clamp: Option<f32>,
        lod_average: Option<bool>,
        lod_bias: Option<f32>,
        compare_function: Option<MTLCompareFunction>,
        support_argument_buffers: Option<bool>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(min_filter) = min_filter {
            descriptor.set_min_filter(min_filter);
        }
        if let Some(mag_filter) = mag_filter {
            descriptor.set_mag_filter(mag_filter);
        }
        if let Some(mip_filter) = mip_filter {
            descriptor.set_mip_filter(mip_filter);
        }
        if let Some(max_anisotropy) = max_anisotropy {
            descriptor.set_max_anisotropy(max_anisotropy);
        }
        if let Some(s_address_mode) = s_address_mode {
            descriptor.set_s_address_mode(s_address_mode);
        }
        if let Some(t_address_mode) = t_address_mode {
            descriptor.set_t_address_mode(t_address_mode);
        }
        if let Some(r_address_mode) = r_address_mode {
            descriptor.set_r_address_mode(r_address_mode);
        }
        if let Some(border_color) = border_color {
            descriptor.set_border_color(border_color);
        }
        if let Some(reduction_mode) = reduction_mode {
            descriptor.set_reduction_mode(reduction_mode);
        }
        if let Some(normalized_coordinates) = normalized_coordinates {
            descriptor.set_normalized_coordinates(normalized_coordinates);
        }
        if let Some(lod_min_clamp) = lod_min_clamp {
            descriptor.set_lod_min_clamp(lod_min_clamp);
        }
        if let Some(lod_max_clamp) = lod_max_clamp {
            descriptor.set_lod_max_clamp(lod_max_clamp);
        }
        if let Some(lod_average) = lod_average {
            descriptor.set_lod_average(lod_average);
        }
        if let Some(lod_bias) = lod_bias {
            descriptor.set_lod_bias(lod_bias);
        }
        if let Some(compare_function) = compare_function {
            descriptor.set_compare_function(compare_function);
        }
        if let Some(support_argument_buffers) = support_argument_buffers {
            descriptor.set_support_argument_buffers(support_argument_buffers);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        descriptor
    }
}
