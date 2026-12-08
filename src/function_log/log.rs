use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MTLFunction, MTLFunctionLogDebugLocation, MTLFunctionLogType};

extern_protocol!(
    /// A log entry that a shader function generated during execution.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its interface is read-only, so these
    /// bindings declare `Send + Sync`.
    pub unsafe trait MTLFunctionLog: NSObjectProtocol + Send + Sync {
        /// The kind of log entry.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        fn r#type(&self) -> MTLFunctionLogType;

        /// The function that generated the log, or `None` if Metal does not report it.
        #[unsafe(method(function))]
        #[unsafe(method_family = none)]
        fn function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// The shader source location of the log, or `None` if Metal does not report it.
        #[unsafe(method(debugLocation))]
        #[unsafe(method_family = none)]
        fn debug_location(&self) -> Option<Retained<ProtocolObject<dyn MTLFunctionLogDebugLocation>>>;
    }
);

/// Rust-native string access for [`MTLFunctionLog`].
pub trait MTLFunctionLogExt: MTLFunctionLog + Message {
    /// The label of the encoder that produced this log, or `None` if it has no label.
    fn encoder_label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, encoderLabel] };
        label.map(|label| label.to_string())
    }
}

impl<T: MTLFunctionLog + Message> MTLFunctionLogExt for T {}
