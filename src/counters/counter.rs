use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

extern_protocol!(
    /// A descriptor for a single counter.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlcounter):
    ///
    /// > `protocol MTLCounter : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLCounter: NSObjectProtocol + Send + Sync {}
);

/// Rust-native string access for [`MTLCounter`].
pub trait MTLCounterExt: MTLCounter + Message {
    /// The name of the counter.
    fn name(&self) -> String;
}

impl MTLCounterExt for ProtocolObject<dyn MTLCounter> {
    fn name(&self) -> String {
        let ns: Retained<NSString> = unsafe { msg_send![self, name] };
        ns.to_string()
    }
}
