use objc2::{AnyThread, extern_class, extern_conformance, extern_methods, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLRasterizationRateSampleArray, MTLSize};

extern_class!(
    /// Describes the minimum rasterization rate in screen space using two piecewise linear functions.
    ///
    /// The two functions describe the desired rasterization quality on the horizontal and vertical axes. Each
    /// quality sample is a value between 0 (lowest quality) and 1 (highest quality). The first sample describes
    /// the left (horizontal) or top (vertical) edge of screen space, the last sample the right or bottom edge, and
    /// all other samples are spaced equidistantly in between.
    ///
    /// Layer descriptors are stored in an [`MTLRasterizationRateMapDescriptor`](crate::MTLRasterizationRateMapDescriptor),
    /// which a device compiles into an [`MTLRasterizationRateMap`](crate::MTLRasterizationRateMap). Because a
    /// device may not support the requested granularity, samples may be rounded up towards higher quality during
    /// compilation.
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrasterizationratelayerdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRasterizationRateLayerDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRasterizationRateLayerDescriptor {}
);

unsafe impl CopyingHelper for MTLRasterizationRateLayerDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRasterizationRateLayerDescriptor {}
);

impl MTLRasterizationRateLayerDescriptor {
    extern_methods!(
        /// The number of quality samples this descriptor currently uses on the horizontal and vertical axes.
        ///
        /// The depth component is always 0.
        #[unsafe(method(sampleCount))]
        #[unsafe(method_family = none)]
        pub fn sample_count(&self) -> MTLSize;

        /// Setter for [`sample_count`][Self::sample_count].
        ///
        /// The value must not exceed [`max_sample_count`](Self::max_sample_count); it lets the descriptor be
        /// reused with a different number of samples.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_count(
            &self,
            sample_count: MTLSize,
        );

        /// The maximum number of quality samples on the horizontal and vertical axes, which is the sample count
        /// the descriptor was created with.
        ///
        /// The depth component is always 0.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(maxSampleCount))]
        #[unsafe(method_family = none)]
        pub fn max_sample_count(&self) -> MTLSize;

        /// Direct mutable access to the horizontal quality samples.
        ///
        /// # Safety
        ///
        /// The pointer is valid for [`sample_count`](Self::sample_count)`().width` elements. Calling
        /// [`set_sample_count`](Self::set_sample_count) or dropping the descriptor invalidates it. The caller
        /// must not create aliasing mutable access, including through [`horizontal`](Self::horizontal).
        #[unsafe(method(horizontalSampleStorage))]
        #[unsafe(method_family = none)]
        pub unsafe fn horizontal_sample_storage(&self) -> *mut f32;

        /// Direct mutable access to the vertical quality samples.
        ///
        /// # Safety
        ///
        /// The pointer is valid for [`sample_count`](Self::sample_count)`().height` elements. Calling
        /// [`set_sample_count`](Self::set_sample_count) or dropping the descriptor invalidates it. The caller
        /// must not create aliasing mutable access, including through [`vertical`](Self::vertical).
        #[unsafe(method(verticalSampleStorage))]
        #[unsafe(method_family = none)]
        pub unsafe fn vertical_sample_storage(&self) -> *mut f32;

        /// Bounds-checked access to the horizontal quality samples.
        #[unsafe(method(horizontal))]
        #[unsafe(method_family = none)]
        pub fn horizontal(&self) -> Retained<MTLRasterizationRateSampleArray>;

        /// Bounds-checked access to the vertical quality samples.
        #[unsafe(method(vertical))]
        #[unsafe(method_family = none)]
        pub fn vertical(&self) -> Retained<MTLRasterizationRateSampleArray>;
    );

    /// Creates a layer descriptor with `sample_count.width` horizontal and `sample_count.height` vertical
    /// quality samples, all initialized to zero.
    ///
    /// The depth component of `sample_count` is ignored.
    pub fn with_sample_count(sample_count: MTLSize) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(), initWithSampleCount: sample_count] }
    }

    /// Creates a layer descriptor whose quality samples are copied from `horizontal` and `vertical`.
    pub fn with_samples(
        horizontal: &[f32],
        vertical: &[f32],
    ) -> Retained<Self> {
        let sample_count = MTLSize::new(horizontal.len(), vertical.len(), 0);
        unsafe {
            msg_send![
                Self::alloc(),
                initWithSampleCount: sample_count,
                horizontal: horizontal.as_ptr(),
                vertical: vertical.as_ptr(),
            ]
        }
    }
}
