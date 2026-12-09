use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLCounterSampleBuffer;

extern_class!(
    /// A counter sample buffer and the sample indices a render pass writes to it.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpasssamplebufferattachmentdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPassSampleBufferAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPassSampleBufferAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPassSampleBufferAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPassSampleBufferAttachmentDescriptor {}
);

impl MTLRenderPassSampleBufferAttachmentDescriptor {
    extern_methods!(
        /// The sample buffer that stores the samples defined by the render pass.
        ///
        /// When set, the sample indices store samples into the sample buffer. When `None`, no samples are taken.
        /// No sample is taken for an index set to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE).
        #[unsafe(method(sampleBuffer))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>>;

        /// Setter for [`sample_buffer`][Self::sample_buffer].
        #[unsafe(method(setSampleBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_buffer(
            &self,
            sample_buffer: Option<&ProtocolObject<dyn MTLCounterSampleBuffer>>,
        );

        /// The sample index that stores the sample taken at the start of vertex processing.
        ///
        /// Set it to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) to omit the sample. On devices that
        /// do not support sampling at stage boundaries, it must be `MTL_COUNTER_DONT_SAMPLE` or render pass
        /// creation fails.
        #[unsafe(method(startOfVertexSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn start_of_vertex_sample_index(&self) -> usize;

        /// Setter for [`start_of_vertex_sample_index`][Self::start_of_vertex_sample_index].
        #[unsafe(method(setStartOfVertexSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_start_of_vertex_sample_index(
            &self,
            index: usize,
        );

        /// The sample index that stores the sample taken at the end of vertex processing.
        ///
        /// Set it to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) to omit the sample. On devices that
        /// do not support sampling at stage boundaries, it must be `MTL_COUNTER_DONT_SAMPLE` or render pass
        /// creation fails.
        #[unsafe(method(endOfVertexSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn end_of_vertex_sample_index(&self) -> usize;

        /// Setter for [`end_of_vertex_sample_index`][Self::end_of_vertex_sample_index].
        #[unsafe(method(setEndOfVertexSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_end_of_vertex_sample_index(
            &self,
            index: usize,
        );

        /// The sample index that stores the sample taken at the start of fragment processing.
        ///
        /// Set it to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) to omit the sample. On devices that
        /// do not support sampling at stage boundaries, it must be `MTL_COUNTER_DONT_SAMPLE` or render pass
        /// creation fails.
        #[unsafe(method(startOfFragmentSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn start_of_fragment_sample_index(&self) -> usize;

        /// Setter for [`start_of_fragment_sample_index`][Self::start_of_fragment_sample_index].
        #[unsafe(method(setStartOfFragmentSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_start_of_fragment_sample_index(
            &self,
            index: usize,
        );

        /// The sample index that stores the sample taken at the end of fragment processing.
        ///
        /// Set it to [`MTL_COUNTER_DONT_SAMPLE`](crate::MTL_COUNTER_DONT_SAMPLE) to omit the sample. On devices that
        /// do not support sampling at stage boundaries, it must be `MTL_COUNTER_DONT_SAMPLE` or render pass
        /// creation fails.
        #[unsafe(method(endOfFragmentSampleIndex))]
        #[unsafe(method_family = none)]
        pub fn end_of_fragment_sample_index(&self) -> usize;

        /// Setter for [`end_of_fragment_sample_index`][Self::end_of_fragment_sample_index].
        #[unsafe(method(setEndOfFragmentSampleIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_end_of_fragment_sample_index(
            &self,
            index: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPassSampleBufferAttachmentDescriptor {
    extern_methods!(
        /// Initializes a newly allocated sample buffer attachment descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a sample buffer attachment descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRenderPassSampleBufferAttachmentDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        sample_buffer: Option<&ProtocolObject<dyn MTLCounterSampleBuffer>>,
        start_of_vertex_sample_index: Option<usize>,
        end_of_vertex_sample_index: Option<usize>,
        start_of_fragment_sample_index: Option<usize>,
        end_of_fragment_sample_index: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(sample_buffer) = sample_buffer {
            descriptor.set_sample_buffer(Some(sample_buffer));
        }
        if let Some(start_of_vertex_sample_index) = start_of_vertex_sample_index {
            descriptor.set_start_of_vertex_sample_index(start_of_vertex_sample_index);
        }
        if let Some(end_of_vertex_sample_index) = end_of_vertex_sample_index {
            descriptor.set_end_of_vertex_sample_index(end_of_vertex_sample_index);
        }
        if let Some(start_of_fragment_sample_index) = start_of_fragment_sample_index {
            descriptor.set_start_of_fragment_sample_index(start_of_fragment_sample_index);
        }
        if let Some(end_of_fragment_sample_index) = end_of_fragment_sample_index {
            descriptor.set_end_of_fragment_sample_index(end_of_fragment_sample_index);
        }
        descriptor
    }
}
