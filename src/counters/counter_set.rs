use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use super::MTLCounter;

extern_protocol!(
    /// A collection of counters that the device can capture in a single pass.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlcounterset):
    ///
    /// > `protocol MTLCounterSet : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLCounterSet: NSObjectProtocol + Send + Sync {}
);

/// Rust-native string and array access for [`MTLCounterSet`].
pub trait MTLCounterSetExt: MTLCounterSet + Message {
    /// The name of the counter set.
    fn name(&self) -> String;

    /// The counters captured by the counter set.
    ///
    /// These are all the counters written when a counter sample is collected. Counters that do not
    /// appear here are not written to the resolved buffer when the samples are resolved, even if they
    /// appear in the corresponding result structure; [`MTL_COUNTER_ERROR_VALUE`](crate::MTL_COUNTER_ERROR_VALUE)
    /// is written instead.
    fn counters(&self) -> Box<[Retained<ProtocolObject<dyn MTLCounter>>]>;
}

impl MTLCounterSetExt for ProtocolObject<dyn MTLCounterSet> {
    fn name(&self) -> String {
        let ns: Retained<NSString> = unsafe { msg_send![self, name] };
        ns.to_string()
    }

    fn counters(&self) -> Box<[Retained<ProtocolObject<dyn MTLCounter>>]> {
        let arr: Retained<NSArray<ProtocolObject<dyn MTLCounter>>> = unsafe { msg_send![self, counters] };
        arr.to_vec().into_boxed_slice()
    }
}
