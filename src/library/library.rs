use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use crate::{
    CallbackBlock, MTLDevice, MTLFunction, MTLFunctionConstantValues, MTLFunctionDescriptor, MTLFunctionReflection,
    MTLIntersectionFunctionDescriptor, MTLLibraryType, MTLNewObjectCompletionHandler, MetalError, MetalErrorBridge,
};

extern_protocol!(
    /// A collection of Metal shader functions.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllibrary?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtllibrary):
    ///
    /// > `protocol MTLLibrary : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLLibrary: NSObjectProtocol + Send + Sync {
        /// The device this resource was created against. This resource can only be used with this device.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The library type provided when this library was created.
        ///
        /// Libraries with [`MTLLibraryType::EXECUTABLE`] can be used to obtain [`MTLFunction`]s from.
        /// Libraries with [`MTLLibraryType::DYNAMIC`] can be used to resolve external references in other
        /// libraries. See [`MTLCompileOptions`](crate::MTLCompileOptions).
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        fn library_type(&self) -> MTLLibraryType;
    }
);

/// Methods of [`MTLLibrary`] that convert Foundation types to Rust types.
pub trait MTLLibraryExt: MTLLibrary + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>;

    /// Sets the string that helps identify this object.
    fn set_label(
        &self,
        label: Option<&str>,
    );

    /// Returns a function object for `function_name`, or `None` if the library contains no such function.
    fn new_function(
        &self,
        function_name: &str,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

    /// Creates a new function object synchronously.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the function.
    fn new_function_with_descriptor(
        &self,
        descriptor: &MTLFunctionDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, MetalError>;

    /// Returns a function object obtained by applying `constant_values` to the function named `name`.
    ///
    /// This method calls the compiler. Use
    /// [`new_function_with_constant_values_completion_handler`][Self::new_function_with_constant_values_completion_handler]
    /// to avoid waiting on the compiler.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the function is missing or fails to compile.
    fn new_function_with_constant_values(
        &self,
        name: &str,
        constant_values: &MTLFunctionConstantValues,
    ) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, MetalError>;

    /// Asynchronously creates a function object by applying `constant_values` to the function named `name`.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn new_function_with_constant_values_completion_handler(
        &self,
        name: &str,
        constant_values: &MTLFunctionConstantValues,
        completion_handler: MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLFunction>>,
    );

    /// Retrieves reflection information for the function named `function_name`.
    ///
    /// The name needs to match one of the names in [`function_names`][Self::function_names]. The reflection
    /// can include the function's parameters, return types, bindings and developer annotations. The Metal
    /// compiler generates it when the library is built.
    ///
    /// Returns `None` unless the library has a function named `function_name` and the library's deployment
    /// target is macOS 13.0, iOS 16.0, visionOS 2.0 or later.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn reflection_for_function(
        &self,
        function_name: &str,
    ) -> Option<Retained<MTLFunctionReflection>>;

    /// The names of all functions in the library.
    fn function_names(&self) -> Box<[String]>;

    /// The install name provided when this library was created.
    ///
    /// Always `None` unless the library type is [`MTLLibraryType::DYNAMIC`].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    fn install_name(&self) -> Option<String>;

    /// Creates a new function object asynchronously.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    fn new_function_with_descriptor_completion_handler(
        &self,
        descriptor: &MTLFunctionDescriptor,
        completion_handler: MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLFunction>>,
    );

    /// Creates a new intersection function object asynchronously.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    fn new_intersection_function_with_descriptor_completion_handler(
        &self,
        descriptor: &MTLIntersectionFunctionDescriptor,
        completion_handler: MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLFunction>>,
    );

    /// Creates a new intersection function object synchronously.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the function.
    fn new_intersection_function_with_descriptor(
        &self,
        descriptor: &MTLIntersectionFunctionDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, MetalError>;
}

impl MTLLibraryExt for ProtocolObject<dyn MTLLibrary> {
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    fn new_function(
        &self,
        function_name: &str,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunction>>> {
        let ns_name = NSString::from_str(function_name);
        unsafe { msg_send![self, newFunctionWithName: &*ns_name] }
    }

    fn new_function_with_descriptor(
        &self,
        descriptor: &MTLFunctionDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, MetalError> {
        let mut error = std::ptr::null_mut();
        let function = unsafe { msg_send![self, newFunctionWithDescriptor: descriptor, error: &mut error] };
        unsafe { MetalError::result_from_nullable(function, error, "newFunctionWithDescriptor:error:") }
    }

    fn new_function_with_constant_values(
        &self,
        name: &str,
        constant_values: &MTLFunctionConstantValues,
    ) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, MetalError> {
        let ns_name = NSString::from_str(name);
        let mut error = std::ptr::null_mut();
        let function = unsafe {
            msg_send![
                self,
                newFunctionWithName: &*ns_name,
                constantValues: constant_values,
                error: &mut error
            ]
        };
        unsafe { MetalError::result_from_nullable(function, error, "newFunctionWithName:constantValues:error:") }
    }

    fn new_function_with_constant_values_completion_handler(
        &self,
        name: &str,
        constant_values: &MTLFunctionConstantValues,
        completion_handler: MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLFunction>>,
    ) {
        let ns_name = NSString::from_str(name);
        unsafe {
            let _: () = msg_send![
                self,
                newFunctionWithName: &*ns_name,
                constantValues: constant_values,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn reflection_for_function(
        &self,
        function_name: &str,
    ) -> Option<Retained<MTLFunctionReflection>> {
        let ns_name = NSString::from_str(function_name);
        unsafe { msg_send![self, reflectionForFunctionWithName: &*ns_name] }
    }

    fn function_names(&self) -> Box<[String]> {
        let names: Retained<NSArray<NSString>> = unsafe { msg_send![self, functionNames] };
        names.iter().map(|name| name.to_string()).collect()
    }

    fn install_name(&self) -> Option<String> {
        let name: Option<Retained<NSString>> = unsafe { msg_send![self, installName] };
        name.map(|s| s.to_string())
    }

    fn new_function_with_descriptor_completion_handler(
        &self,
        descriptor: &MTLFunctionDescriptor,
        completion_handler: MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLFunction>>,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newFunctionWithDescriptor: descriptor,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_intersection_function_with_descriptor_completion_handler(
        &self,
        descriptor: &MTLIntersectionFunctionDescriptor,
        completion_handler: MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLFunction>>,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newIntersectionFunctionWithDescriptor: descriptor,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_intersection_function_with_descriptor(
        &self,
        descriptor: &MTLIntersectionFunctionDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, MetalError> {
        let mut error = std::ptr::null_mut();
        let function = unsafe { msg_send![self, newIntersectionFunctionWithDescriptor: descriptor, error: &mut error] };
        unsafe { MetalError::result_from_nullable(function, error, "newIntersectionFunctionWithDescriptor:error:") }
    }
}
