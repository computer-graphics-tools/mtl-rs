use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLAccelerationStructurePassSampleBufferAttachmentDescriptor;
use crate::MTLAccelerationStructurePassSampleBufferAttachmentDescriptorArray;

extern_class!(
    /// A collection of attachments to be used to create a concrete acceleration structure encoder.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructurepassdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructurePassDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructurePassDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructurePassDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructurePassDescriptor {}
);

impl MTLAccelerationStructurePassDescriptor {
    extern_methods!(
        /// An array of sample buffers and associated sample indices.
        #[unsafe(method(sampleBufferAttachments))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer_attachments(
            &self
        ) -> Retained<MTLAccelerationStructurePassSampleBufferAttachmentDescriptorArray>;
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructurePassDescriptor {
    extern_methods!(
        /// Initializes an allocated instance with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an instance with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLAccelerationStructurePassDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        sample_buffer_attachments: Option<&[&MTLAccelerationStructurePassSampleBufferAttachmentDescriptor]>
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
