use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::counters::MTLCounterSampleBuffer;

extern_class!(
    /// A counter sample buffer and the sample indices a resource state pass writes to it.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourcestatepasssamplebufferattachmentdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLResourceStatePassSampleBufferAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLResourceStatePassSampleBufferAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLResourceStatePassSampleBufferAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLResourceStatePassSampleBufferAttachmentDescriptor {}
);

impl MTLResourceStatePassSampleBufferAttachmentDescriptor {
    extern_methods!(
        /// The sample buffer that stores the samples defined by the resource state pass.
        ///
        /// When set, the sample indices select where samples are stored in it; when `None`, no
        /// samples are taken. No sample is taken for any index set to
        /// [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE).
        #[unsafe(method(sampleBuffer))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>>;

        /// Sets [`sample_buffer`](Self::sample_buffer).
        #[unsafe(method(setSampleBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_buffer(
            &self,
            sample_buffer: Option<&ProtocolObject<dyn MTLCounterSampleBuffer>>,
        );

        /// The sample index for the sample taken at the start of command encoder processing.
        ///
        /// [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) omits this sample. On devices
        /// that don't support
        /// [`MTLCounterSamplingPoint::AtStageBoundary`](crate::MTLCounterSamplingPoint::AtStageBoundary),
        /// this index is invalid and must be `MTL_COUNTER_DONT_SAMPLE`, or creating the resource state pass
        /// fails.
        #[unsafe(method(startOfEncoderSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn start_of_encoder_sample_index(&self) -> usize;

        /// Sets [`start_of_encoder_sample_index`](Self::start_of_encoder_sample_index).
        #[unsafe(method(setStartOfEncoderSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_start_of_encoder_sample_index(
            &self,
            value: usize,
        );

        /// The sample index for the sample taken at the end of command encoder processing.
        ///
        /// [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) omits this sample. On devices
        /// that don't support
        /// [`MTLCounterSamplingPoint::AtStageBoundary`](crate::MTLCounterSamplingPoint::AtStageBoundary),
        /// this index is invalid and must be `MTL_COUNTER_DONT_SAMPLE`, or creating the resource state pass
        /// fails.
        #[unsafe(method(endOfEncoderSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn end_of_encoder_sample_index(&self) -> usize;

        /// Sets [`end_of_encoder_sample_index`](Self::end_of_encoder_sample_index).
        #[unsafe(method(setEndOfEncoderSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_end_of_encoder_sample_index(
            &self,
            value: usize,
        );
    );
}

impl MTLResourceStatePassSampleBufferAttachmentDescriptor {
    extern_methods!(
        /// Initializes a newly allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLResourceStatePassSampleBufferAttachmentDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        sample_buffer: Option<&ProtocolObject<dyn MTLCounterSampleBuffer>>,
        start_of_encoder_sample_index: Option<usize>,
        end_of_encoder_sample_index: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(sample_buffer) = sample_buffer {
            descriptor.set_sample_buffer(Some(sample_buffer));
        }
        if let Some(start_of_encoder_sample_index) = start_of_encoder_sample_index {
            descriptor.set_start_of_encoder_sample_index(start_of_encoder_sample_index);
        }
        if let Some(end_of_encoder_sample_index) = end_of_encoder_sample_index {
            descriptor.set_end_of_encoder_sample_index(end_of_encoder_sample_index);
        }
        descriptor
    }
}
