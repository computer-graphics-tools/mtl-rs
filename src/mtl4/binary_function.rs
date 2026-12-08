use objc2::{Message, extern_protocol, msg_send, rc::Retained};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::MTLFunctionType;

extern_protocol!(
    /// Represents a binary function.
    ///
    /// A binary function is a shader that you precompile from Metal IR to GPU machine code.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4binaryfunction?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4binaryfunction):
    ///
    /// > `protocol MTL4BinaryFunction : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTL4BinaryFunction: NSObjectProtocol + Send + Sync {
        /// The type of this binary function.
        #[unsafe(method(functionType))]
        #[unsafe(method_family = none)]
        fn function_type(&self) -> MTLFunctionType;
    }
);

/// Rust-native methods of [`MTL4BinaryFunction`].
pub trait MTL4BinaryFunctionExt: MTL4BinaryFunction + Message {
    /// The optional name of this binary function.
    fn name(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, name] };
        s.map(|v| v.to_string())
    }
}

impl<T: MTL4BinaryFunction + Message> MTL4BinaryFunctionExt for T {}
