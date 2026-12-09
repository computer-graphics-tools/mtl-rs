use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2::runtime::ProtocolObject;

use crate::{CallbackBlock, MTLIOCommandBuffer, abort_on_panic};

/// A handler called when an [`MTLIOCommandBuffer`] completes, wrapping Metal's
/// `MTLIOCommandBufferHandler` block.
///
/// Register it with [`MTLIOCommandBufferExt::add_completed_handler`](crate::MTLIOCommandBufferExt::add_completed_handler).
///
/// Metal may invoke this callback on an implementation-selected thread, so the
/// constructor requires captured state to be `Send + Sync`. The command-buffer
/// reference passed to the callback is borrowed and is valid only for the
/// duration of that invocation.
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLIOCommandBufferHandler(RcBlock<dyn Fn(NonNull<ProtocolObject<dyn MTLIOCommandBuffer>>)>);

unsafe impl Send for MTLIOCommandBufferHandler {}
unsafe impl Sync for MTLIOCommandBufferHandler {}

impl MTLIOCommandBufferHandler {
    /// Creates an I/O-command-buffer completion callback with thread-safe
    /// captured state.
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtliocommandbufferhandler):
    ///
    /// > `typealias MTLIOCommandBufferHandler = @Sendable (any MTLIOCommandBuffer) -> Void`
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(&ProtocolObject<dyn MTLIOCommandBuffer>) + Send + Sync + 'static,
    {
        Self(RcBlock::new(move |ptr: NonNull<ProtocolObject<dyn MTLIOCommandBuffer>>| {
            let cb = unsafe { ptr.as_ref() };
            abort_on_panic(|| handler(cb));
        }))
    }
}

impl CallbackBlock for MTLIOCommandBufferHandler {
    type Signature = dyn Fn(NonNull<ProtocolObject<dyn MTLIOCommandBuffer>>);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}
