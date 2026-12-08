use objc2::{Message, extern_protocol, msg_send};
use objc2_foundation::NSObjectProtocol;

use crate::{CallbackBlock, MTLLogHandler};

extern_protocol!(
    /// The shader logging state of a command queue or command buffer.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtllogstate):
    ///
    /// > `protocol MTLLogState : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLLogState: NSObjectProtocol + Send + Sync {}
);

/// Rust-native handler registration for [`MTLLogState`].
pub trait MTLLogStateExt: MTLLogState + Message {
    /// Adds a handler for log message output.
    ///
    /// In the absence of any handlers, log messages go through the default handler.
    fn add_log_handler(
        &self,
        handler: &MTLLogHandler,
    );
}

impl<T> MTLLogStateExt for T
where
    T: MTLLogState + Message,
{
    fn add_log_handler(
        &self,
        handler: &MTLLogHandler,
    ) {
        unsafe {
            let _: () = msg_send![self, addLogHandler: handler.as_block()];
        }
    }
}
