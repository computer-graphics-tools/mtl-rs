use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::NSObjectProtocol;

use crate::MTLBlitPassSampleBufferAttachmentDescriptor;

extern_class!(
    /// An array of sample buffer attachment descriptors for a blit pass.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlblitpasssamplebufferattachmentdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLBlitPassSampleBufferAttachmentDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLBlitPassSampleBufferAttachmentDescriptorArray {}
);

impl MTLBlitPassSampleBufferAttachmentDescriptorArray {
    /// Returns the attachment descriptor at `attachment_index`.
    pub fn get(
        &self,
        attachment_index: usize,
    ) -> Retained<MTLBlitPassSampleBufferAttachmentDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: attachment_index] }
    }

    /// Sets the attachment descriptor at `attachment_index`, copying `attachment`.
    ///
    /// Passing `None` at any legal index resets that attachment descriptor to default values.
    pub fn set(
        &self,
        attachment_index: usize,
        attachment: Option<&MTLBlitPassSampleBufferAttachmentDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: attachment, atIndexedSubscript: attachment_index];
        }
    }
}

impl MTLBlitPassSampleBufferAttachmentDescriptorArray {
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
