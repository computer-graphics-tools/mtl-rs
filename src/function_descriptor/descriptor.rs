use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol, NSString};

use crate::{MTLBinaryArchive, MTLFunctionConstantValues, MTLFunctionOptions};

extern_class!(
    /// Describes a function to create from a library.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctiondescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLFunctionDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLFunctionDescriptor {}
);

unsafe impl CopyingHelper for MTLFunctionDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLFunctionDescriptor {}
);

impl MTLFunctionDescriptor {
    extern_methods!(
        /// The options to use for the new function.
        #[unsafe(method(options))]
        #[unsafe(method_family = none)]
        pub fn options(&self) -> MTLFunctionOptions;

        /// Sets [`options`][Self::options].
        #[unsafe(method(setOptions:))]
        #[unsafe(method_family = none)]
        pub fn set_options(
            &self,
            options: MTLFunctionOptions,
        );

        /// The constant values assigned to the function constants.
        ///
        /// Compilation fails if valid constant values are not provided for all required function constants.
        #[unsafe(method(constantValues))]
        #[unsafe(method_family = none)]
        pub fn constant_values(&self) -> Option<Retained<MTLFunctionConstantValues>>;

        /// Sets [`constant_values`][Self::constant_values]; the values are copied.
        #[unsafe(method(setConstantValues:))]
        #[unsafe(method_family = none)]
        pub fn set_constant_values(
            &self,
            values: Option<&MTLFunctionConstantValues>,
        );

        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );

    /// The name of the `visible` function to find.
    pub fn name(&self) -> Option<String> {
        let name: Option<Retained<NSString>> = unsafe { msg_send![self, name] };
        name.map(|name| name.to_string())
    }

    /// Sets [`name`][Self::name].
    pub fn set_name(
        &self,
        name: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setName: name.map(NSString::from_str).as_deref()];
        }
    }

    /// An optional new name for a `visible` function to allow reuse with different specializations.
    pub fn specialized_name(&self) -> Option<String> {
        let name: Option<Retained<NSString>> = unsafe { msg_send![self, specializedName] };
        name.map(|name| name.to_string())
    }

    /// Sets [`specialized_name`][Self::specialized_name].
    pub fn set_specialized_name(
        &self,
        specialized_name: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setSpecializedName: specialized_name.map(NSString::from_str).as_deref()
            ];
        }
    }

    /// The binary archives to search for precompiled functions during the compilation of this function.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn binary_archives(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLBinaryArchive>>]>> {
        let archives: Option<Retained<NSArray<ProtocolObject<dyn MTLBinaryArchive>>>> =
            unsafe { msg_send![self, binaryArchives] };
        archives.map(|archives| archives.to_vec().into_boxed_slice())
    }

    /// Sets [`binary_archives`][Self::binary_archives].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn set_binary_archives(
        &self,
        archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
    ) {
        let archives = archives.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setBinaryArchives: archives.as_deref()];
        }
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLFunctionDescriptor {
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
