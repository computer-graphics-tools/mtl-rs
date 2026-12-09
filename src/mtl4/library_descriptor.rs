use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol, NSString};

use crate::MTLCompileOptions;

extern_class!(
    /// Serves as the base descriptor for creating a Metal library.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4librarydescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4LibraryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4LibraryDescriptor {}
);

unsafe impl CopyingHelper for MTL4LibraryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4LibraryDescriptor {}
);

impl MTL4LibraryDescriptor {
    extern_methods!(
        /// Compile-time options for the Metal library.
        #[unsafe(method(options))]
        #[unsafe(method_family = none)]
        pub fn options(&self) -> Option<Retained<MTLCompileOptions>>;

        /// Setter for [`options`][Self::options].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setOptions:))]
        #[unsafe(method_family = none)]
        pub fn set_options(
            &self,
            options: Option<&MTLCompileOptions>,
        );
    );

    /// Optional source code of the shader language program to compile into a Metal library.
    pub fn source(&self) -> Option<String> {
        let source: Option<Retained<NSString>> = unsafe { msg_send![self, source] };
        source.map(|value| value.to_string())
    }

    /// Setter for [`source`][Self::source].
    pub fn set_source(
        &self,
        source: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setSource: source.map(NSString::from_str).as_deref()];
        }
    }

    /// An optional name for the Metal library.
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
impl MTL4LibraryDescriptor {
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
impl MTL4LibraryDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<&MTLCompileOptions>,
        source: Option<&str>,
        name: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(Some(options));
        }
        if let Some(source) = source {
            descriptor.set_source(Some(source));
        }
        if let Some(name) = name {
            descriptor.set_name(Some(name));
        }
        descriptor
    }
}
