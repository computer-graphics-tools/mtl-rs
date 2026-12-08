use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

extern_protocol!(
    /// A file (raw or compressed) that can be used as a source for load commands
    /// encoded in an [`MTLIOCommandBuffer`](crate::MTLIOCommandBuffer).
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliofilehandle?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtliofilehandle):
    ///
    /// > `protocol MTLIOFileHandle : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLIOFileHandle: NSObjectProtocol + Send + Sync {}
);

/// Rust-native wrappers for [`MTLIOFileHandle`] string properties.
pub trait MTLIOFileHandleExt: MTLIOFileHandle + Message {
    /// An optional label for this handle.
    fn label(&self) -> Option<String>;

    /// Sets the [`label`][Self::label]; `None` clears it.
    fn set_label(
        &self,
        label: Option<&str>,
    );
}

impl MTLIOFileHandleExt for ProtocolObject<dyn MTLIOFileHandle> {
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|s| s.to_string())
    }

    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}
