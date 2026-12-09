use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLStepFunction;

extern_class!(
    /// The layout of the data in one stage input buffer.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbufferlayoutdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLBufferLayoutDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLBufferLayoutDescriptor {}
);

unsafe impl CopyingHelper for MTLBufferLayoutDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLBufferLayoutDescriptor {}
);

impl MTLBufferLayoutDescriptor {
    extern_methods!(
        /// The distance, in bytes, between the data of two elements in the buffer.
        #[unsafe(method(stride))]
        #[unsafe(method_family = none)]
        pub fn stride(&self) -> usize;

        /// Setter for [`stride`][Self::stride].
        #[unsafe(method(setStride:))]
        #[unsafe(method_family = none)]
        pub fn set_stride(
            &self,
            stride: usize,
        );

        /// How often the function fetches new data from the buffer.
        #[unsafe(method(stepFunction))]
        #[unsafe(method_family = none)]
        pub fn step_function(&self) -> MTLStepFunction;

        /// Setter for [`step_function`][Self::step_function].
        #[unsafe(method(setStepFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_step_function(
            &self,
            step_function: MTLStepFunction,
        );

        /// The interval between fetches for the step function.
        #[unsafe(method(stepRate))]
        #[unsafe(method_family = none)]
        pub fn step_rate(&self) -> usize;

        /// Setter for [`step_rate`][Self::step_rate].
        #[unsafe(method(setStepRate:))]
        #[unsafe(method_family = none)]
        pub fn set_step_rate(
            &self,
            step_rate: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLBufferLayoutDescriptor {
    extern_methods!(
        /// Initializes a newly allocated buffer layout descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a buffer layout descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLBufferLayoutDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        stride: Option<usize>,
        step_function: Option<MTLStepFunction>,
        step_rate: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(stride) = stride {
            descriptor.set_stride(stride);
        }
        if let Some(step_function) = step_function {
            descriptor.set_step_function(step_function);
        }
        if let Some(step_rate) = step_rate {
            descriptor.set_step_rate(step_rate);
        }
        descriptor
    }
}
