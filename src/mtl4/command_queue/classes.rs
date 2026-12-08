use objc2::{extern_class, extern_conformance, extern_methods, msg_send, rc::Retained};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol, NSString};

use crate::*;

extern_class!(
    /// Represents options to configure a commit operation on a command queue.
    ///
    /// You pass these options to [`MTL4CommandQueueExt::commit_with_options`].
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commitoptions?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// Instances of this class are not thread-safe. If your app modifies a shared commit options
    /// instance from multiple threads simultaneously, you are responsible for providing external
    /// synchronization.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4CommitOptions;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4CommitOptions {}
);

impl MTL4CommitOptions {
    extern_methods!(
        /// Creates commit options with no feedback handlers.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );

    /// Registers a commit feedback handler that Metal calls with feedback data when available.
    pub fn add_feedback_handler(
        &self,
        handler: &MTL4CommitFeedbackHandler,
    ) {
        unsafe {
            let _: () = msg_send![self, addFeedbackHandler: handler.as_block()];
        }
    }
}

extern_class!(
    /// Groups together parameters for the creation of a new command queue.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandqueuedescriptor?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4CommandQueueDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4CommandQueueDescriptor {}
);

unsafe impl CopyingHelper for MTL4CommandQueueDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4CommandQueueDescriptor {}
);

impl MTL4CommandQueueDescriptor {
    extern_methods!(
        /// Creates a command queue descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;

        /// The dispatch queue to which Metal submits feedback notification blocks.
        ///
        /// When this is `None`, the default, Metal allocates an internal dispatch queue to service
        /// feedback notifications.
        #[unsafe(method(feedbackQueue))]
        #[unsafe(method_family = none)]
        pub fn feedback_queue(&self) -> Option<Retained<dispatch2::DispatchQueue>>;

        /// Sets the [`feedback_queue`][Self::feedback_queue].
        ///
        /// # Safety
        ///
        /// `feedback_queue` must be a serial queue. The descriptor does not retain it; the caller
        /// must keep it alive while this descriptor, any copy of it, or any command queue created
        /// from either is alive, or until the property is reset.
        #[unsafe(method(setFeedbackQueue:))]
        #[unsafe(method_family = none)]
        pub unsafe fn set_feedback_queue(
            &self,
            feedback_queue: Option<&dispatch2::DispatchQueue>,
        );
    );

    /// An optional label for the command queue, for debugging purposes.
    pub fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    /// Sets the [`label`][Self::label].
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}
