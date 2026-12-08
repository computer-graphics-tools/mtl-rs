use std::path::PathBuf;

use objc2::{Message, extern_protocol, msg_send, rc::Retained};
use objc2_foundation::{NSObjectProtocol, NSString, NSURL};

extern_protocol!(
    /// The shader source location of a function log.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its interface is read-only, so these
    /// bindings declare `Send + Sync`.
    pub unsafe trait MTLFunctionLogDebugLocation: NSObjectProtocol + Send + Sync {
        /// The line number.
        #[unsafe(method(line))]
        #[unsafe(method_family = none)]
        fn line(&self) -> usize;

        /// The column in the line.
        #[unsafe(method(column))]
        #[unsafe(method_family = none)]
        fn column(&self) -> usize;
    }
);

/// Rust-native string and path access for [`MTLFunctionLogDebugLocation`].
pub trait MTLFunctionLogDebugLocationExt: MTLFunctionLogDebugLocation + Message {
    /// The source file of the location.
    ///
    /// Returns `None` if Metal reports no source location or the URL is not a file URL.
    fn path(&self) -> Option<PathBuf>
    where
        Self: Sized,
    {
        let url: Option<Retained<NSURL>> = unsafe { msg_send![self, URL] };
        url.and_then(|url| url.to_file_path())
    }

    /// The name of the faulting function.
    fn function_name(&self) -> Option<String>
    where
        Self: Sized,
    {
        let function_name: Option<Retained<NSString>> = unsafe { msg_send![self, functionName] };
        function_name.map(|function_name| function_name.to_string())
    }
}

impl<T: MTLFunctionLogDebugLocation + Message> MTLFunctionLogDebugLocationExt for T {}
