use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MTLDevice, MTLFunctionType, MTLResourceID};

extern_protocol!(
    /// A handle to a function linked into a pipeline state, for use with function tables.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionhandle?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlfunctionhandle):
    ///
    /// > `protocol MTLFunctionHandle : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLFunctionHandle: NSObjectProtocol + Send + Sync {
        /// The type of the function this handle represents.
        #[unsafe(method(functionType))]
        #[unsafe(method_family = none)]
        fn function_type(&self) -> MTLFunctionType;

        /// The device the function handle was created against.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Handle of the GPU resource suitable for storing in an intersection function buffer.
        ///
        /// The handle must have been created from an intersection function annotated with the
        /// `intersection_function_buffer` tag.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;
    }
);

/// Methods of [`MTLFunctionHandle`] that convert Foundation types to Rust types.
pub trait MTLFunctionHandleExt: MTLFunctionHandle + Message {
    /// The name of the function this handle represents.
    fn name(&self) -> String;
}

impl<T: MTLFunctionHandle + Message + ?Sized> MTLFunctionHandleExt for T {
    fn name(&self) -> String {
        let name: Retained<NSString> = unsafe { msg_send![self, name] };
        name.to_string()
    }
}
