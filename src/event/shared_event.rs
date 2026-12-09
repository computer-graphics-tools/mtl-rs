use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};

use super::{MTLEvent, MTLSharedEventHandle, MTLSharedEventListener};
use crate::{CallbackBlock, abort_on_panic};

/// A callback that Metal invokes with a shared event and its signaled value.
///
/// Register it with [`MTLSharedEventExt::notify_listener`].
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLSharedEventNotificationBlock(RcBlock<dyn Fn(NonNull<ProtocolObject<dyn MTLSharedEvent>>, u64)>);

unsafe impl Send for MTLSharedEventNotificationBlock {}
unsafe impl Sync for MTLSharedEventNotificationBlock {}

impl MTLSharedEventNotificationBlock {
    /// Creates a shared-event callback.
    ///
    /// Metal invokes this block on the listener's dispatch queue, so captured
    /// state must be safe to transfer and share between threads.
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlsharedeventnotificationblock):
    ///
    /// > `typealias MTLSharedEventNotificationBlock = @Sendable (any MTLSharedEvent, UInt64) -> Void`
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(&ProtocolObject<dyn MTLSharedEvent>, u64) + Send + Sync + 'static,
    {
        Self(RcBlock::new(move |event: NonNull<ProtocolObject<dyn MTLSharedEvent>>, value| {
            abort_on_panic(|| handler(unsafe { event.as_ref() }, value));
        }))
    }
}

impl CallbackBlock for MTLSharedEventNotificationBlock {
    type Signature = dyn Fn(NonNull<ProtocolObject<dyn MTLSharedEvent>>, u64);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}

extern_protocol!(
    /// An event that can be signaled and waited on across devices and processes.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    pub unsafe trait MTLSharedEvent: MTLEvent {
        /// Creates a shared event handle that may be passed to other processes via XPC.
        #[unsafe(method(newSharedEventHandle))]
        #[unsafe(method_family = new)]
        fn new_shared_event_handle(&self) -> Retained<MTLSharedEventHandle>;

        /// Synchronously waits for the signaled value to be greater than or equal to `value`, with a
        /// timeout in milliseconds.
        ///
        /// Returns `true` if the value was signaled before the timeout, otherwise `false`.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(waitUntilSignaledValue:timeoutMS:))]
        #[unsafe(method_family = none)]
        fn wait_until_signaled_value(
            &self,
            value: u64,
            timeout_ms: u64,
        ) -> bool;

        /// The current signaled value.
        #[unsafe(method(signaledValue))]
        #[unsafe(method_family = none)]
        fn signaled_value(&self) -> u64;

        /// Sets the signaled value.
        #[unsafe(method(setSignaledValue:))]
        #[unsafe(method_family = none)]
        fn set_signaled_value(
            &self,
            signaled_value: u64,
        );
    }
);

/// Rust-native block registration for [`MTLSharedEvent`].
pub trait MTLSharedEventExt: MTLSharedEvent + Message {
    /// Invokes `block` on the dispatch queue owned by `listener` when the event's signaled value
    /// reaches `value` or higher.
    fn notify_listener(
        &self,
        listener: &MTLSharedEventListener,
        value: u64,
        block: &MTLSharedEventNotificationBlock,
    ) where
        Self: Sized,
    {
        unsafe {
            let _: () = msg_send![
                self,
                notifyListener: listener,
                atValue: value,
                block: block.as_block()
            ];
        }
    }
}

impl<T: MTLSharedEvent + Message> MTLSharedEventExt for T {}
