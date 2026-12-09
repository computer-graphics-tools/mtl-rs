use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLResourceStatePassSampleBufferAttachmentDescriptor;
use crate::MTLResourceStatePassSampleBufferAttachmentDescriptorArray;

extern_class!(
    /// A collection of attachments used to create a concrete resource state command encoder.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourcestatepassdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLResourceStatePassDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLResourceStatePassDescriptor {}
);

unsafe impl CopyingHelper for MTLResourceStatePassDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLResourceStatePassDescriptor {}
);

impl MTLResourceStatePassDescriptor {
    extern_methods!(
        /// An array of sample buffers and associated sample indices.
        #[unsafe(method(sampleBufferAttachments))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer_attachments(&self) -> Retained<MTLResourceStatePassSampleBufferAttachmentDescriptorArray>;
    );
}

impl MTLResourceStatePassDescriptor {
    extern_methods!(
        /// Initializes a newly allocated resource state pass descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a default resource state pass descriptor.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLResourceStatePassDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        sample_buffer_attachments: Option<&[&MTLResourceStatePassSampleBufferAttachmentDescriptor]>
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
