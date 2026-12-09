use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::ProtocolObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol, NSString};

use crate::{MTL4FunctionDescriptor, MTLLibrary};

extern_class!(
    /// Describes a shader function from a Metal library.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4libraryfunctiondescriptor?language=objc)
    #[unsafe(super(MTL4FunctionDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4LibraryFunctionDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4LibraryFunctionDescriptor {}
);

unsafe impl CopyingHelper for MTL4LibraryFunctionDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4LibraryFunctionDescriptor {}
);

impl MTL4LibraryFunctionDescriptor {
    extern_methods!(
        /// The library containing the function.
        #[unsafe(method(library))]
        #[unsafe(method_family = none)]
        pub fn library(&self) -> Option<Retained<ProtocolObject<dyn MTLLibrary>>>;

        /// Setter for [`library`][Self::library].
        #[unsafe(method(setLibrary:))]
        #[unsafe(method_family = none)]
        pub fn set_library(
            &self,
            library: Option<&ProtocolObject<dyn MTLLibrary>>,
        );
    );

    /// The name of the function.
    pub fn name(&self) -> Option<String> {
        let name: Option<Retained<NSString>> = unsafe { msg_send![self, name] };
        name.map(|value| value.to_string())
    }

    /// Setter for [`name`][Self::name].
    pub fn set_name(
        &self,
        name: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setName: name.map(NSString::from_str).as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4LibraryFunctionDescriptor {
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
impl MTL4LibraryFunctionDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        library: Option<&ProtocolObject<dyn MTLLibrary>>,
        name: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(library) = library {
            descriptor.set_library(Some(library));
        }
        if let Some(name) = name {
            descriptor.set_name(Some(name));
        }
        descriptor
    }
}
