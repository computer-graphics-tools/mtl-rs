use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::log_state::MTLLogState;

extern_class!(
    /// Configures a new [`MTLCommandQueue`](crate::MTLCommandQueue).
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLCommandQueueDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLCommandQueueDescriptor {}
);

unsafe impl CopyingHelper for MTLCommandQueueDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLCommandQueueDescriptor {}
);

impl MTLCommandQueueDescriptor {
    extern_methods!(
        /// The upper bound on uncompleted command buffers that may be enqueued on the queue.
        #[unsafe(method(maxCommandBufferCount))]
        #[unsafe(method_family = none)]
        pub fn max_command_buffer_count(&self) -> usize;

        /// Sets the upper bound on uncompleted command buffers that may be enqueued on the queue.
        #[unsafe(method(setMaxCommandBufferCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_command_buffer_count(
            &self,
            count: usize,
        );

        /// The log state that enables shader logging.
        #[unsafe(method(logState))]
        #[unsafe(method_family = none)]
        pub fn log_state(&self) -> Option<Retained<ProtocolObject<dyn MTLLogState>>>;

        /// Sets the log state that enables shader logging.
        #[unsafe(method(setLogState:))]
        #[unsafe(method_family = none)]
        pub fn set_log_state(
            &self,
            log_state: Option<&ProtocolObject<dyn MTLLogState>>,
        );
    );
}

impl MTLCommandQueueDescriptor {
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
impl MTLCommandQueueDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        max_command_buffer_count: Option<usize>,
        log_state: Option<&ProtocolObject<dyn MTLLogState>>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(max_command_buffer_count) = max_command_buffer_count {
            descriptor.set_max_command_buffer_count(max_command_buffer_count);
        }
        if let Some(log_state) = log_state {
            descriptor.set_log_state(Some(log_state));
        }
        descriptor
    }
}
