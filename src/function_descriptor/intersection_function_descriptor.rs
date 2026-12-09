#[cfg(feature = "bon")]
use objc2::runtime::ProtocolObject;
use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use super::MTLFunctionDescriptor;
#[cfg(feature = "bon")]
use crate::{MTLBinaryArchive, MTLFunctionConstantValues, MTLFunctionOptions};

extern_class!(
    /// Describes an intersection function to create from a library.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlintersectionfunctiondescriptor?language=objc)
    #[unsafe(super(MTLFunctionDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLIntersectionFunctionDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLIntersectionFunctionDescriptor {}
);

unsafe impl CopyingHelper for MTLIntersectionFunctionDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLIntersectionFunctionDescriptor {}
);

impl MTLIntersectionFunctionDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLIntersectionFunctionDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<MTLFunctionOptions>,
        constant_values: Option<&MTLFunctionConstantValues>,
        name: Option<&str>,
        specialized_name: Option<&str>,
        binary_archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(options);
        }
        if let Some(constant_values) = constant_values {
            descriptor.set_constant_values(Some(constant_values));
        }
        if let Some(name) = name {
            descriptor.set_name(Some(name));
        }
        if let Some(specialized_name) = specialized_name {
            descriptor.set_specialized_name(Some(specialized_name));
        }
        if let Some(binary_archives) = binary_archives {
            descriptor.set_binary_archives(Some(binary_archives));
        }
        descriptor
    }
}
