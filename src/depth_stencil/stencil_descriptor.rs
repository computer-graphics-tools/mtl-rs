use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLCompareFunction, MTLStencilOperation};

extern_class!(
    /// The stencil test and stencil update configuration for one primitive facing.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstencildescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLStencilDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLStencilDescriptor {}
);

unsafe impl CopyingHelper for MTLStencilDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLStencilDescriptor {}
);

impl MTLStencilDescriptor {
    extern_methods!(
        /// The comparison the stencil test performs between the masked reference value and the stored value.
        #[unsafe(method(stencilCompareFunction))]
        #[unsafe(method_family = none)]
        pub fn stencil_compare_function(&self) -> MTLCompareFunction;

        /// Setter for [`stencil_compare_function`][Self::stencil_compare_function].
        #[unsafe(method(setStencilCompareFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_compare_function(
            &self,
            value: MTLCompareFunction,
        );

        /// How the stencil buffer is updated when the stencil test fails.
        ///
        /// The stencil test runs first.
        #[unsafe(method(stencilFailureOperation))]
        #[unsafe(method_family = none)]
        pub fn stencil_failure_operation(&self) -> MTLStencilOperation;

        /// Setter for [`stencil_failure_operation`][Self::stencil_failure_operation].
        #[unsafe(method(setStencilFailureOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_failure_operation(
            &self,
            value: MTLStencilOperation,
        );

        /// How the stencil buffer is updated when the stencil test passes but the depth test fails.
        #[unsafe(method(depthFailureOperation))]
        #[unsafe(method_family = none)]
        pub fn depth_failure_operation(&self) -> MTLStencilOperation;

        /// Setter for [`depth_failure_operation`][Self::depth_failure_operation].
        #[unsafe(method(setDepthFailureOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_failure_operation(
            &self,
            value: MTLStencilOperation,
        );

        /// How the stencil buffer is updated when both the stencil and depth tests pass.
        #[unsafe(method(depthStencilPassOperation))]
        #[unsafe(method_family = none)]
        pub fn depth_stencil_pass_operation(&self) -> MTLStencilOperation;

        /// Setter for [`depth_stencil_pass_operation`][Self::depth_stencil_pass_operation].
        #[unsafe(method(setDepthStencilPassOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_stencil_pass_operation(
            &self,
            value: MTLStencilOperation,
        );

        /// The bitmask applied to both the stencil reference value and the stored stencil value for the test.
        #[unsafe(method(readMask))]
        #[unsafe(method_family = none)]
        pub fn read_mask(&self) -> u32;

        /// Setter for [`read_mask`][Self::read_mask].
        #[unsafe(method(setReadMask:))]
        #[unsafe(method_family = none)]
        pub fn set_read_mask(
            &self,
            value: u32,
        );

        /// The bitmask applied to values written to the stencil buffer.
        #[unsafe(method(writeMask))]
        #[unsafe(method_family = none)]
        pub fn write_mask(&self) -> u32;

        /// Setter for [`write_mask`][Self::write_mask].
        #[unsafe(method(setWriteMask:))]
        #[unsafe(method_family = none)]
        pub fn set_write_mask(
            &self,
            value: u32,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLStencilDescriptor {
    extern_methods!(
        /// Initializes a newly allocated stencil descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a stencil descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLStencilDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        stencil_compare_function: Option<MTLCompareFunction>,
        stencil_failure_operation: Option<MTLStencilOperation>,
        depth_failure_operation: Option<MTLStencilOperation>,
        depth_stencil_pass_operation: Option<MTLStencilOperation>,
        read_mask: Option<u32>,
        write_mask: Option<u32>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(stencil_compare_function) = stencil_compare_function {
            descriptor.set_stencil_compare_function(stencil_compare_function);
        }
        if let Some(stencil_failure_operation) = stencil_failure_operation {
            descriptor.set_stencil_failure_operation(stencil_failure_operation);
        }
        if let Some(depth_failure_operation) = depth_failure_operation {
            descriptor.set_depth_failure_operation(depth_failure_operation);
        }
        if let Some(depth_stencil_pass_operation) = depth_stencil_pass_operation {
            descriptor.set_depth_stencil_pass_operation(depth_stencil_pass_operation);
        }
        if let Some(read_mask) = read_mask {
            descriptor.set_read_mask(read_mask);
        }
        if let Some(write_mask) = write_mask {
            descriptor.set_write_mask(write_mask);
        }
        descriptor
    }
}
