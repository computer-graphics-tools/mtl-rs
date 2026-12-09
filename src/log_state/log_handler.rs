use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2_foundation::NSString;

use crate::{CallbackBlock, MTLLogLevel, abort_on_panic};

/// A callback that handles shader log messages.
///
/// Register it with [`MTLLogStateExt::add_log_handler`](crate::MTLLogStateExt::add_log_handler).
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLLogHandler(RcBlock<dyn Fn(*mut NSString, *mut NSString, MTLLogLevel, NonNull<NSString>)>);

unsafe impl Send for MTLLogHandler {}
unsafe impl Sync for MTLLogHandler {}

/// A shader log message with Rust-owned strings.
pub struct MTLLogMessage {
    /// The log subsystem, if the shader specified one.
    pub subsystem: Option<String>,
    /// The log category, if the shader specified one.
    pub category: Option<String>,
    /// The level of the log entry.
    pub log_level: MTLLogLevel,
    /// The message text.
    pub message: String,
}

impl MTLLogHandler {
    /// Creates a callback whose Foundation strings are copied into Rust-owned
    /// strings before invoking `handler`.
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtllogstate/addloghandler(_:)):
    ///
    /// > `func addLogHandler(_ block: @escaping @Sendable (String?, String?, MTLLogLevel, String) -> Void)`
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(MTLLogMessage) + Send + Sync + 'static,
    {
        Self(RcBlock::new(
            move |subsystem_ptr: *mut NSString,
                  category_ptr: *mut NSString,
                  level: MTLLogLevel,
                  message_nn: NonNull<NSString>| {
                let subsystem = unsafe { subsystem_ptr.as_ref().map(|s| s.to_string()) };
                let category = unsafe { category_ptr.as_ref().map(|s| s.to_string()) };
                let message = unsafe { message_nn.as_ref().to_string() };
                abort_on_panic(|| {
                    handler(MTLLogMessage {
                        subsystem,
                        category,
                        log_level: level,
                        message,
                    })
                });
            },
        ))
    }
}

impl CallbackBlock for MTLLogHandler {
    type Signature = dyn Fn(*mut NSString, *mut NSString, MTLLogLevel, NonNull<NSString>);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use core::ptr::NonNull;
    use std::sync::{Arc, Mutex};

    use objc2_foundation::NSString;

    use super::MTLLogHandler;
    use crate::{CallbackBlock, MTLLogLevel};

    #[test]
    fn preserves_subsystem_and_category_argument_order() {
        let received = Arc::new(Mutex::new(None));
        let received_by_handler = Arc::clone(&received);
        let handler = MTLLogHandler::new(move |message| {
            *received_by_handler.lock().unwrap() = Some(message);
        });
        let subsystem = NSString::from_str("rendering");
        let category = NSString::from_str("validation");
        let message = NSString::from_str("failed");

        handler.as_block().call((
            (&*subsystem as *const NSString).cast_mut(),
            (&*category as *const NSString).cast_mut(),
            MTLLogLevel::ERROR,
            NonNull::from(&*message),
        ));

        let received = received.lock().unwrap().take().unwrap();
        assert_eq!(received.subsystem.as_deref(), Some("rendering"));
        assert_eq!(received.category.as_deref(), Some("validation"));
        assert_eq!(received.log_level, MTLLogLevel::ERROR);
        assert_eq!(received.message, "failed");
    }
}
