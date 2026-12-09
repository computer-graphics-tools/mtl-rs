use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2::runtime::ProtocolObject;

use crate::{CallbackBlock, MTLDrawable, abort_on_panic};

type DrawablePresentedBlock = dyn Fn(NonNull<ProtocolObject<dyn MTLDrawable>>);

/// A callback that Metal invokes when a drawable is presented.
///
/// Be careful when you use the delta between this [`presented_time`](crate::MTLDrawable::presented_time)
/// and the previous frame's to animate the next frame. If the frame was presented using
/// [`present_after_minimum_duration`](crate::MTLDrawable::present_after_minimum_duration) or
/// [`present_at_time`](crate::MTLDrawable::present_at_time), the presented time might include delays
/// to meet your specified present time. To measure the frame rate you can achieve, use
/// [`gpu_start_time`](crate::MTLCommandBufferExt::gpu_start_time) of the first command buffer of your
/// frame rendering and [`gpu_end_time`](crate::MTLCommandBufferExt::gpu_end_time) of the last one to
/// calculate the frame interval.
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLDrawablePresentedHandler(RcBlock<DrawablePresentedBlock>);

unsafe impl Send for MTLDrawablePresentedHandler {}
unsafe impl Sync for MTLDrawablePresentedHandler {}

impl MTLDrawablePresentedHandler {
    /// Creates a presented callback whose captured state can safely be sent
    /// to and shared with Metal's callback thread.
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtldrawablepresentedhandler):
    ///
    /// > `typealias MTLDrawablePresentedHandler = @Sendable (any MTLDrawable) -> Void`
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(&ProtocolObject<dyn MTLDrawable>) + Send + Sync + 'static,
    {
        Self(RcBlock::new(move |drawable_nn: NonNull<ProtocolObject<dyn MTLDrawable>>| {
            let drawable = unsafe { drawable_nn.as_ref() };
            abort_on_panic(|| handler(drawable));
        }))
    }
}

impl CallbackBlock for MTLDrawablePresentedHandler {
    type Signature = DrawablePresentedBlock;

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}
