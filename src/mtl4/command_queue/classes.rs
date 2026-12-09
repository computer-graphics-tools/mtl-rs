use core::ptr;

use dispatch2::{DispatchObject, DispatchRetained};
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
    );

    /// Sets the [`feedback_queue`][Self::feedback_queue]; pass a serial queue.
    ///
    /// Replacing a queue leaks one reference to the old one.
    pub fn set_feedback_queue(
        &self,
        feedback_queue: Option<&dispatch2::DispatchQueue>,
    ) {
        if self.feedback_queue().as_deref().map(ptr::from_ref) == feedback_queue.map(ptr::from_ref) {
            return;
        }
        // The setter neither retains the new queue nor releases the old one, but the descriptor
        // releases the queue it holds when freed, so it gets a reference it owns.
        let owned = feedback_queue.map_or(ptr::null_mut(), |queue| DispatchRetained::into_raw(queue.retain()).as_ptr());
        unsafe {
            let _: () = msg_send![self, setFeedbackQueue: owned];
        }
    }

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

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4CommandQueueDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        feedback_queue: Option<&dispatch2::DispatchQueue>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(feedback_queue) = feedback_queue {
            descriptor.set_feedback_queue(Some(feedback_queue));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        descriptor
    }
}

#[cfg(test)]
mod tests {
    use dispatch2::{DispatchQueue, DispatchQueueAttr};
    use objc2_foundation::NSCopying;

    use crate::MTL4CommandQueueDescriptor;

    #[test]
    fn descriptors_and_copies_release_only_the_feedback_queue_reference_they_own() {
        let queue = DispatchQueue::new("feedback", DispatchQueueAttr::SERIAL);
        let descriptor = MTL4CommandQueueDescriptor::new();
        descriptor.set_feedback_queue(Some(&queue));
        descriptor.set_feedback_queue(Some(&queue));
        drop(descriptor.copy());
        drop(descriptor);
        let mut ran = false;
        queue.exec_sync(|| ran = true);
        assert!(ran);
    }
}
