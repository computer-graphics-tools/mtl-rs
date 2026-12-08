use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::NSObjectProtocol;

use crate::MTLComputePassSampleBufferAttachmentDescriptor;

extern_class!(
    /// An array of sample buffer attachment descriptors for a compute pass.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcomputepasssamplebufferattachmentdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLComputePassSampleBufferAttachmentDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLComputePassSampleBufferAttachmentDescriptorArray {}
);

impl MTLComputePassSampleBufferAttachmentDescriptorArray {
    /// Returns the attachment descriptor at `attachment_index`.
    pub fn get(
        &self,
        attachment_index: usize,
    ) -> Retained<MTLComputePassSampleBufferAttachmentDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: attachment_index] }
    }

    /// Sets the attachment descriptor at `attachment_index`, copying `attachment`.
    ///
    /// Passing `None` at any legal index resets that attachment descriptor to default values.
    pub fn set(
        &self,
        attachment_index: usize,
        attachment: Option<&MTLComputePassSampleBufferAttachmentDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: attachment, atIndexedSubscript: attachment_index];
        }
    }
}

impl MTLComputePassSampleBufferAttachmentDescriptorArray {
    extern_methods!(
        /// Initializes a newly allocated array with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an array with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
