use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

use super::MTLCounterSet;
use crate::resource::MTLStorageMode;

extern_class!(
    /// The counter state used to create an [`MTLCounterSampleBuffer`](crate::MTLCounterSampleBuffer).
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLCounterSampleBufferDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLCounterSampleBufferDescriptor {}
);

unsafe impl CopyingHelper for MTLCounterSampleBufferDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLCounterSampleBufferDescriptor {}
);

impl MTLCounterSampleBufferDescriptor {
    extern_methods!(
        /// The counter set to be sampled for this counter sample buffer.
        #[unsafe(method(counterSet))]
        #[unsafe(method_family = none)]
        pub fn counter_set(&self) -> Option<Retained<ProtocolObject<dyn MTLCounterSet>>>;

        /// Sets the counter set to be sampled for this counter sample buffer.
        #[unsafe(method(setCounterSet:))]
        #[unsafe(method_family = none)]
        pub fn set_counter_set(
            &self,
            counter_set: Option<&ProtocolObject<dyn MTLCounterSet>>,
        );

        /// The storage mode for the sample buffer.
        ///
        /// Only [`MTLStorageMode::SHARED`] and [`MTLStorageMode::PRIVATE`] may be used.
        #[unsafe(method(storageMode))]
        #[unsafe(method_family = none)]
        pub fn storage_mode(&self) -> MTLStorageMode;

        /// Sets the storage mode for the sample buffer.
        ///
        /// Only [`MTLStorageMode::SHARED`] and [`MTLStorageMode::PRIVATE`] may be used.
        #[unsafe(method(setStorageMode:))]
        #[unsafe(method_family = none)]
        pub fn set_storage_mode(
            &self,
            mode: MTLStorageMode,
        );

        /// The number of samples that may be stored in the counter sample buffer.
        #[unsafe(method(sampleCount))]
        #[unsafe(method_family = none)]
        pub fn sample_count(&self) -> usize;

        /// Sets the number of samples that may be stored in the counter sample buffer.
        #[unsafe(method(setSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_count(
            &self,
            sample_count: usize,
        );
    );

    /// A label to identify the sample buffer in debugging tools.
    pub fn label(&self) -> String {
        let label: Retained<NSString> = unsafe { msg_send![self, label] };
        label.to_string()
    }

    /// Sets the label that identifies the sample buffer in debugging tools.
    pub fn set_label(
        &self,
        label: &str,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: &*NSString::from_str(label)];
        }
    }
}

impl MTLCounterSampleBufferDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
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
impl MTLCounterSampleBufferDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        counter_set: Option<&ProtocolObject<dyn MTLCounterSet>>,
        storage_mode: Option<MTLStorageMode>,
        sample_count: Option<usize>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(counter_set) = counter_set {
            descriptor.set_counter_set(Some(counter_set));
        }
        if let Some(storage_mode) = storage_mode {
            descriptor.set_storage_mode(storage_mode);
        }
        if let Some(sample_count) = sample_count {
            descriptor.set_sample_count(sample_count);
        }
        if let Some(label) = label {
            descriptor.set_label(label);
        }
        descriptor
    }
}
