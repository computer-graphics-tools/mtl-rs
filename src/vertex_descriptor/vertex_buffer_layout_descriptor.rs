use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLVertexStepFunction;

/// A vertex buffer layout stride that marks the stride as dynamic.
///
/// The stride must then be set explicitly when binding a buffer to a render command encoder.
///
/// Availability: macOS 14.0+, iOS 17.0+
pub const MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC: usize = usize::MAX;

extern_class!(
    /// The layout of the data in one vertex buffer.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexbufferlayoutdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLVertexBufferLayoutDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLVertexBufferLayoutDescriptor {}
);

unsafe impl CopyingHelper for MTLVertexBufferLayoutDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLVertexBufferLayoutDescriptor {}
);

impl MTLVertexBufferLayoutDescriptor {
    extern_methods!(
        /// The distance, in bytes, between the attribute data of two vertices in the buffer.
        ///
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC) makes the stride
        /// dynamic.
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

        /// How often the vertex function fetches new data from the buffer.
        #[unsafe(method(stepFunction))]
        #[unsafe(method_family = none)]
        pub fn step_function(&self) -> MTLVertexStepFunction;

        /// Setter for [`step_function`][Self::step_function].
        #[unsafe(method(setStepFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_step_function(
            &self,
            step_function: MTLVertexStepFunction,
        );

        /// The interval between fetches for instance-based step functions.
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
impl MTLVertexBufferLayoutDescriptor {
    extern_methods!(
        /// Initializes a newly allocated vertex buffer layout descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a vertex buffer layout descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLVertexBufferLayoutDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        stride: Option<usize>,
        step_function: Option<MTLVertexStepFunction>,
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
