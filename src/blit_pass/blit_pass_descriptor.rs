use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLBlitPassSampleBufferAttachmentDescriptor;
use crate::MTLBlitPassSampleBufferAttachmentDescriptorArray;

extern_class!(
    /// A collection of attachments used to create a concrete blit command encoder.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlblitpassdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLBlitPassDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLBlitPassDescriptor {}
);

unsafe impl CopyingHelper for MTLBlitPassDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLBlitPassDescriptor {}
);

impl MTLBlitPassDescriptor {
    extern_methods!(
        /// An array of sample buffers and associated sample indices.
        #[unsafe(method(sampleBufferAttachments))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer_attachments(&self) -> Retained<MTLBlitPassSampleBufferAttachmentDescriptorArray>;
    );
}

impl MTLBlitPassDescriptor {
    extern_methods!(
        /// Initializes a newly allocated blit pass descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a default blit pass descriptor.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLBlitPassDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        sample_buffer_attachments: Option<&[&MTLBlitPassSampleBufferAttachmentDescriptor]>
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(sample_buffer_attachments) = sample_buffer_attachments {
            for (index, sample_buffer_attachment) in sample_buffer_attachments.iter().enumerate() {
                descriptor.sample_buffer_attachments().set(index, Some(sample_buffer_attachment));
            }
        }
        descriptor
    }
}
