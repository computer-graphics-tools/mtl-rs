use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MTLBuffer, MTLCoordinate2D, MTLDevice, MTLSize, MTLSizeAndAlign};

extern_protocol!(
    /// A compiled read-only object that determines how variable rasterization rate is applied when rendering.
    ///
    /// A device compiles a rate map from an
    /// [`MTLRasterizationRateMapDescriptor`](crate::MTLRasterizationRateMapDescriptor). Quality samples may be
    /// rounded up, never down, so rasterization always happens at a quality matching or exceeding the requested
    /// samples, and never above 1:1. Lower-quality regions occupy fewer texels of the framebuffer, which saves
    /// fragment shader invocations and bandwidth. Use it to reduce quality in less important regions, such as the
    /// periphery of a VR display or a far cascade of a shadow map.
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrasterizationratemap?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLRasterizationRateMap` protocol.
    #[expect(
        clippy::missing_safety_doc,
        reason = "extern_protocol does not attach this safety section to its generated unsafe trait"
    )]
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlrasterizationratemap):
    ///
    /// > `protocol MTLRasterizationRateMap : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLRasterizationRateMap: NSObjectProtocol + Send + Sync {
        /// The device on which the rasterization rate map was created.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The dimensions, in screen space pixels, of the region where variable rasterization is applied.
        ///
        /// The region always has its origin at `[0, 0]`; the depth component is always 0.
        #[unsafe(method(screenSize))]
        #[unsafe(method_family = none)]
        fn screen_size(&self) -> MTLSize;

        /// The granularity, in physical pixels, at which the variable rasterization rate varies.
        ///
        /// Rendering algorithms that bin or tile screen space can use it to choose their bin size. The depth
        /// component is always 0.
        #[unsafe(method(physicalGranularity))]
        #[unsafe(method_family = none)]
        fn physical_granularity(&self) -> MTLSize;

        /// The number of configured layers in the rate map.
        ///
        /// The layer for a primitive is selected by its `[[render_target_layer_index]]`.
        #[unsafe(method(layerCount))]
        #[unsafe(method_family = none)]
        fn layer_count(&self) -> usize;

        /// The size and alignment requirements of the parameter buffer for this rate map.
        ///
        /// Copy the parameter data into such a buffer with [`copy_parameter_data`](Self::copy_parameter_data).
        #[unsafe(method(parameterBufferSizeAndAlign))]
        #[unsafe(method_family = none)]
        fn parameter_data_size_and_align(&self) -> MTLSizeAndAlign;

        /// Copies the parameter data into `buffer` at `offset`.
        ///
        /// Bind the buffer to a shader stage to map screen space to physical fragment space, or vice versa.
        ///
        /// # Safety
        ///
        /// `buffer` must use [`MTLStorageMode::SHARED`](crate::MTLStorageMode::SHARED) and be at least
        /// `size + offset` bytes long, and `offset` must be a multiple of `align`, where both come from
        /// [`parameter_data_size_and_align`](Self::parameter_data_size_and_align).
        #[unsafe(method(copyParameterDataToBuffer:offset:))]
        #[unsafe(method_family = none)]
        unsafe fn copy_parameter_data(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
        );

        /// The dimensions, in physical fragments, of the render target area where variable rasterization is
        /// applied for `layer_index`.
        #[unsafe(method(physicalSizeForLayer:))]
        #[unsafe(method_family = none)]
        fn physical_size(
            &self,
            layer_index: usize,
        ) -> MTLSize;

        /// Maps an offset from the top-left of screen space, in screen pixels, to physical fragments in the
        /// framebuffer for `layer_index`.
        ///
        /// The result is less than or equal to the input because quality never exceeds 1:1.
        #[unsafe(method(mapScreenToPhysicalCoordinates:forLayer:))]
        #[unsafe(method_family = none)]
        fn physical_coordinates(
            &self,
            screen_coordinates: MTLCoordinate2D,
            layer_index: usize,
        ) -> MTLCoordinate2D;

        /// Maps an offset from the top-left of the framebuffer, in physical pixels, to screen space pixels for
        /// `layer_index`.
        ///
        /// The result is greater than or equal to the input because quality never exceeds 1:1.
        #[unsafe(method(mapPhysicalToScreenCoordinates:forLayer:))]
        #[unsafe(method_family = none)]
        fn screen_coordinates(
            &self,
            physical_coordinates: MTLCoordinate2D,
            layer_index: usize,
        ) -> MTLCoordinate2D;
    }
);

/// Methods of [`MTLRasterizationRateMap`] that convert Foundation types to Rust types.
pub trait MTLRasterizationRateMapExt: MTLRasterizationRateMap + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }
}

impl<T: MTLRasterizationRateMap + Message> MTLRasterizationRateMapExt for T {}
