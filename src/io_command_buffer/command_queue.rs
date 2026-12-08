use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::MTLIOCommandBuffer;

extern_protocol!(
    /// A queue that schedules command buffers containing commands that read from
    /// handle objects and write to [`MTLResource`](crate::MTLResource) objects.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocommandqueue?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtliocommandqueue):
    ///
    /// > `protocol MTLIOCommandQueue : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLIOCommandQueue: NSObjectProtocol + Send + Sync {
        /// Inserts a barrier that ensures all command buffers committed before it
        /// complete before any command buffers after it start execution.
        ///
        /// A [`MTLIOCommandQueueType::SERIAL`](crate::MTLIOCommandQueueType::SERIAL)
        /// queue has implicit barriers between each command buffer.
        #[unsafe(method(enqueueBarrier))]
        #[unsafe(method_family = none)]
        fn enqueue_barrier(&self);

        /// Returns a command buffer for encoding commands that read from handle
        /// objects and write to [`MTLResource`](crate::MTLResource) objects.
        #[unsafe(method(commandBuffer))]
        #[unsafe(method_family = none)]
        fn command_buffer(&self) -> Retained<ProtocolObject<dyn MTLIOCommandBuffer>>;

        /// Returns a command buffer that, as an optimization, does not retain the
        /// objects its commands reference.
        ///
        /// For correct execution the application must keep the objects referenced
        /// by commands in the command buffer alive.
        #[unsafe(method(commandBufferWithUnretainedReferences))]
        #[unsafe(method_family = none)]
        fn command_buffer_with_unretained_references(&self) -> Retained<ProtocolObject<dyn MTLIOCommandBuffer>>;
    }
);

/// Rust-native wrappers for [`MTLIOCommandQueue`] string properties.
pub trait MTLIOCommandQueueExt: MTLIOCommandQueue + Message {
    /// An optional label for this queue.
    fn label(&self) -> Option<String>;

    /// Sets the [`label`][Self::label]; `None` clears it.
    fn set_label(
        &self,
        label: Option<&str>,
    );
}

impl MTLIOCommandQueueExt for ProtocolObject<dyn MTLIOCommandQueue> {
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
