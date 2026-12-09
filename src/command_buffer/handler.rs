use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2::runtime::ProtocolObject;

use super::MTLCommandBuffer;
use crate::{CallbackBlock, abort_on_panic};

/// A callback that Metal invokes with a command buffer when it is scheduled or completed.
///
/// Register it with [`MTLCommandBufferExt::add_scheduled_handler`](crate::MTLCommandBufferExt::add_scheduled_handler)
/// or [`MTLCommandBufferExt::add_completed_handler`](crate::MTLCommandBufferExt::add_completed_handler).
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLCommandBufferHandler(RcBlock<dyn Fn(NonNull<ProtocolObject<dyn MTLCommandBuffer>>)>);

unsafe impl Send for MTLCommandBufferHandler {}
unsafe impl Sync for MTLCommandBufferHandler {}

impl MTLCommandBufferHandler {
    /// Creates a command-buffer callback.
    ///
    /// Metal may invoke the callback on an implementation-defined thread, so
    /// captured state must be safe to transfer and share between threads.
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlcommandbufferhandler):
    ///
    /// > `typealias MTLCommandBufferHandler = @Sendable (any MTLCommandBuffer) -> Void`
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(&ProtocolObject<dyn MTLCommandBuffer>) + Send + Sync + 'static,
    {
        Self(RcBlock::new(move |cb_ptr: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
            let cb = unsafe { cb_ptr.as_ref() };
            abort_on_panic(|| handler(cb));
        }))
    }
}

impl CallbackBlock for MTLCommandBufferHandler {
    type Signature = dyn Fn(NonNull<ProtocolObject<dyn MTLCommandBuffer>>);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}
