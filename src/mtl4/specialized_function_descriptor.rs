use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol, NSString};

use crate::{MTL4FunctionDescriptor, MTLFunctionConstantValues};

extern_class!(
    /// Groups together properties to configure and create a specialized function by passing it to a factory method.
    ///
    /// You can pass an instance of this class to any methods that accept an [`MTL4FunctionDescriptor`] parameter
    /// to provide extra configuration, such as function constants or a name.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4specializedfunctiondescriptor?language=objc)
    #[unsafe(super(MTL4FunctionDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4SpecializedFunctionDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4SpecializedFunctionDescriptor {}
);

unsafe impl CopyingHelper for MTL4SpecializedFunctionDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4SpecializedFunctionDescriptor {}
);

impl MTL4SpecializedFunctionDescriptor {
    extern_methods!(
        /// The descriptor of the base function that the specialization applies to.
        #[unsafe(method(functionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`function_descriptor`][Self::function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_function_descriptor(
            &self,
            function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Optional function constant values to associate with the function.
        #[unsafe(method(constantValues))]
        #[unsafe(method_family = none)]
        pub fn constant_values(&self) -> Option<Retained<MTLFunctionConstantValues>>;

        /// Setter for [`constant_values`][Self::constant_values].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setConstantValues:))]
        #[unsafe(method_family = none)]
        pub fn set_constant_values(
            &self,
            constant_values: Option<&MTLFunctionConstantValues>,
        );
    );

    /// An optional name for the specialized function.
    pub fn specialized_name(&self) -> Option<String> {
        let name: Option<Retained<NSString>> = unsafe { msg_send![self, specializedName] };
        name.map(|value| value.to_string())
    }

    /// Setter for [`specialized_name`][Self::specialized_name].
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
}

/// Methods declared on superclass `NSObject`.
impl MTL4SpecializedFunctionDescriptor {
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
impl MTL4SpecializedFunctionDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        function_descriptor: Option<&MTL4FunctionDescriptor>,
        constant_values: Option<&MTLFunctionConstantValues>,
        specialized_name: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(function_descriptor) = function_descriptor {
            descriptor.set_function_descriptor(Some(function_descriptor));
        }
        if let Some(constant_values) = constant_values {
            descriptor.set_constant_values(Some(constant_values));
        }
        if let Some(specialized_name) = specialized_name {
            descriptor.set_specialized_name(Some(specialized_name));
        }
        descriptor
    }
}
