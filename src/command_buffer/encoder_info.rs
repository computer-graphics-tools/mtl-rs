use objc2::{Message, extern_protocol, msg_send, rc::Retained};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use super::MTLCommandEncoderErrorState;

extern_protocol!(
    /// Provides execution status information for a Metal command encoder.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Safety
    ///
    /// Implementers must satisfy the Objective-C `MTLCommandBufferEncoderInfo`
    /// protocol contract.
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its interface is read-only, so these
    /// bindings declare `Send + Sync`.
    pub unsafe trait MTLCommandBufferEncoderInfo: NSObjectProtocol + Send + Sync {
        /// The error state of the associated Metal command encoder.
        #[unsafe(method(errorState))]
        #[unsafe(method_family = none)]
        fn error_state(&self) -> MTLCommandEncoderErrorState;
    }
);

/// Rust-native string accessors for [`MTLCommandBufferEncoderInfo`].
pub trait MTLCommandBufferEncoderInfoExt: MTLCommandBufferEncoderInfo + Message {
    /// The debug label given to the associated Metal command encoder at command buffer submission.
    fn label(&self) -> String
    where
        Self: Sized,
    {
        let label: Retained<NSString> = unsafe { msg_send![self, label] };
        label.to_string()
    }

    /// The debug signposts inserted into the associated Metal command encoder.
    fn debug_signposts(&self) -> Box<[String]>
    where
        Self: Sized,
    {
        let signposts: Retained<NSArray<NSString>> = unsafe { msg_send![self, debugSignposts] };
        signposts.iter().map(|signpost| signpost.to_string()).collect::<Vec<_>>().into_boxed_slice()
    }
}

impl<T: MTLCommandBufferEncoderInfo + Message> MTLCommandBufferEncoderInfoExt for T {}
