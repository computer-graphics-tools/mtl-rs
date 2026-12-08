use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSData, NSObjectProtocol, NSRange, NSString};

use crate::MTLDevice;

extern_protocol!(
    /// A buffer that contains opaque counter samples as well as the state needed to request a sample.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlcountersamplebuffer):
    ///
    /// > `protocol MTLCounterSampleBuffer : NSObjectProtocol`
    ///
    /// Apple does not declare this protocol `Sendable`. These bindings declare
    /// `Send + Sync` so sample buffers can be moved and shared between threads.
    pub unsafe trait MTLCounterSampleBuffer: NSObjectProtocol + Send + Sync {
        /// The device that created the sample buffer.
        ///
        /// It is only valid to use the sample buffer with this device.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The number of samples that may be stored in this sample buffer.
        #[unsafe(method(sampleCount))]
        #[unsafe(method_family = none)]
        fn sample_count(&self) -> usize;
    }
);

/// Rust-native string and data access for [`MTLCounterSampleBuffer`].
pub trait MTLCounterSampleBufferExt: MTLCounterSampleBuffer + Message {
    /// The label of the sample buffer.
    ///
    /// It is set by the [label](crate::MTLCounterSampleBufferDescriptor::label) of the descriptor
    /// that created the sample buffer.
    fn label(&self) -> String
    where
        Self: Sized,
    {
        let label: Retained<NSString> = unsafe { msg_send![self, label] };
        label.to_string()
    }

    /// Resolves the counters in the `range` of sample indices into counter values.
    ///
    /// This may only be used with sample buffers that have [`MTLStorageMode::SHARED`](crate::MTLStorageMode::SHARED).
    /// Samples that encountered an error during resolve are set to
    /// [`MTL_COUNTER_ERROR_VALUE`](crate::MTL_COUNTER_ERROR_VALUE). Returns `None` if Metal cannot
    /// resolve the samples.
    fn resolve_counter_range(
        &self,
        range: Range<usize>,
    ) -> Option<Box<[u8]>>
    where
        Self: Sized,
    {
        let data: Option<Retained<NSData>> = unsafe { msg_send![self, resolveCounterRange: NSRange::from(range)] };
        data.map(|data| data.to_vec().into_boxed_slice())
    }
}

impl<T: MTLCounterSampleBuffer + Message> MTLCounterSampleBufferExt for T {}
