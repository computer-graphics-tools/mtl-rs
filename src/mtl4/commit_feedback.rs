use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSError, NSObjectProtocol};

use crate::*;

/// A callback Metal invokes to provide your app feedback after completing a workload.
///
/// You register a commit feedback handler with Metal by adding it to an [`MTL4CommitOptions`] with
/// [`MTL4CommitOptions::add_feedback_handler`] and passing those options to the command queue's
/// [`MTL4CommandQueueExt::commit_with_options`]. Metal calls the handler with an [`MTL4CommitFeedback`]
/// containing information about the workload.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commitfeedbackhandler?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTL4CommitFeedbackHandler(RcBlock<dyn Fn(NonNull<ProtocolObject<dyn MTL4CommitFeedback>>)>);

unsafe impl Send for MTL4CommitFeedbackHandler {}
unsafe impl Sync for MTL4CommitFeedbackHandler {}

impl MTL4CommitFeedbackHandler {
    /// Creates a callback whose captures can safely be used from Metal's
    /// feedback queue.
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4commitfeedbackhandler):
    ///
    /// > `typealias MTL4CommitFeedbackHandler = @Sendable (any MTL4CommitFeedback) -> Void`
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(&ProtocolObject<dyn MTL4CommitFeedback>) + Send + Sync + 'static,
    {
        Self(RcBlock::new(move |feedback: NonNull<ProtocolObject<dyn MTL4CommitFeedback>>| {
            abort_on_panic(|| handler(unsafe { feedback.as_ref() }));
        }))
    }
}

impl CallbackBlock for MTL4CommitFeedbackHandler {
    type Signature = dyn Fn(NonNull<ProtocolObject<dyn MTL4CommitFeedback>>);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}

extern_protocol!(
    /// Describes an object containing debug information from Metal to your app after completing a workload.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commitfeedback?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4commitfeedback):
    ///
    /// > `protocol MTL4CommitFeedback : NSObjectProtocol`
    ///
    /// Apple does not declare this protocol `Sendable`, but its interface is read-only, so these
    /// bindings declare `Send + Sync`.
    pub unsafe trait MTL4CommitFeedback: NSObjectProtocol + Send + Sync {
        /// The host time, in seconds, when the GPU starts execution of the committed command buffers.
        #[unsafe(method(GPUStartTime))]
        #[unsafe(method_family = none)]
        fn gpu_start_time(&self) -> f64;

        /// The host time, in seconds, when the GPU finishes execution of the committed command buffers.
        #[unsafe(method(GPUEndTime))]
        #[unsafe(method_family = none)]
        fn gpu_end_time(&self) -> f64;
    }
);

/// Rust-native accessors for [`MTL4CommitFeedback`] properties that use Foundation types.
pub trait MTL4CommitFeedbackExt: MTL4CommitFeedback + Message {
    /// A description of an error when the GPU encounters an issue as it runs the committed command
    /// buffers, or `None` if no error occurred.
    fn error(&self) -> Option<MetalError> {
        let error: Option<Retained<NSError>> = unsafe { msg_send![self, error] };
        error.map(MetalError::from_nserror)
    }
}

impl<T: MTL4CommitFeedback + Message> MTL4CommitFeedbackExt for T {}
