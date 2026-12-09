use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLComputePassSampleBufferAttachmentDescriptor;
use crate::{MTLComputePassSampleBufferAttachmentDescriptorArray, compute_command_encoder::MTLDispatchType};

extern_class!(
    /// A collection of attachments used to create a concrete compute command encoder.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcomputepassdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLComputePassDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLComputePassDescriptor {}
);

unsafe impl CopyingHelper for MTLComputePassDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLComputePassDescriptor {}
);

impl MTLComputePassDescriptor {
    extern_methods!(
        /// The dispatch type of the compute command encoder.
        #[unsafe(method(dispatchType))]
        #[unsafe(method_family = none)]
        pub fn dispatch_type(&self) -> MTLDispatchType;

        /// Sets [`dispatch_type`](Self::dispatch_type).
        #[unsafe(method(setDispatchType:))]
        #[unsafe(method_family = none)]
        pub fn set_dispatch_type(
            &self,
            dispatch_type: MTLDispatchType,
        );

        /// An array of sample buffers and associated sample indices.
        #[unsafe(method(sampleBufferAttachments))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer_attachments(&self) -> Retained<MTLComputePassSampleBufferAttachmentDescriptorArray>;
    );
}

impl MTLComputePassDescriptor {
    extern_methods!(
        /// Initializes a newly allocated compute pass descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a default compute pass descriptor.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLComputePassDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        dispatch_type: Option<MTLDispatchType>,
        sample_buffer_attachments: Option<&[&MTLComputePassSampleBufferAttachmentDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(dispatch_type) = dispatch_type {
            descriptor.set_dispatch_type(dispatch_type);
        }
        if let Some(sample_buffer_attachments) = sample_buffer_attachments {
            for (index, sample_buffer_attachment) in sample_buffer_attachments.iter().enumerate() {
                descriptor.sample_buffer_attachments().set(index, Some(sample_buffer_attachment));
            }
        }
        descriptor
    }
}
