use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLCounterSampleBuffer;

extern_class!(
    /// Describes a counter sample buffer and the sample indices an acceleration structure pass writes to.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructurepasssamplebufferattachmentdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructurePassSampleBufferAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructurePassSampleBufferAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructurePassSampleBufferAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructurePassSampleBufferAttachmentDescriptor {}
);

impl MTLAccelerationStructurePassSampleBufferAttachmentDescriptor {
    extern_methods!(
        /// The sample buffer to store samples for the acceleration structure pass defined samples.
        ///
        /// If the sample buffer is `Some`, the sample indices will be used to store samples into the sample
        /// buffer. If no sample buffer is provided, no samples will be taken. If any of the sample indices
        /// are specified as [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE), no sample will be
        /// taken for that action.
        #[unsafe(method(sampleBuffer))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>>;

        /// Sets [`sample_buffer`][Self::sample_buffer].
        #[unsafe(method(setSampleBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_buffer(
            &self,
            sample_buffer: Option<&ProtocolObject<dyn MTLCounterSampleBuffer>>,
        );

        /// The sample index to use to store the sample taken at the start of command encoder processing.
        ///
        /// Setting the value to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) will cause this
        /// sample to be omitted.
        ///
        /// On devices where
        /// [`MTLCounterSamplingPoint::AtStageBoundary`](crate::MTLCounterSamplingPoint::AtStageBoundary) is
        /// unsupported, this sample index is invalid and must be set to
        /// [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) or creation of an acceleration
        /// structure pass will fail.
        #[unsafe(method(startOfEncoderSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn start_of_encoder_sample_index(&self) -> usize;

        /// Sets [`start_of_encoder_sample_index`][Self::start_of_encoder_sample_index].
        #[unsafe(method(setStartOfEncoderSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_start_of_encoder_sample_index(
            &self,
            start_of_encoder_sample_index: usize,
        );

        /// The sample index to use to store the sample taken at the end of command encoder processing.
        ///
        /// Setting the value to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) will cause this
        /// sample to be omitted.
        ///
        /// On devices where
        /// [`MTLCounterSamplingPoint::AtStageBoundary`](crate::MTLCounterSamplingPoint::AtStageBoundary) is
        /// unsupported, this sample index is invalid and must be set to
        /// [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) or creation of an acceleration
        /// structure pass will fail.
        #[unsafe(method(endOfEncoderSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn end_of_encoder_sample_index(&self) -> usize;

        /// Sets [`end_of_encoder_sample_index`][Self::end_of_encoder_sample_index].
        #[unsafe(method(setEndOfEncoderSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_end_of_encoder_sample_index(
            &self,
            end_of_encoder_sample_index: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructurePassSampleBufferAttachmentDescriptor {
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
impl MTLAccelerationStructurePassSampleBufferAttachmentDescriptor {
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
