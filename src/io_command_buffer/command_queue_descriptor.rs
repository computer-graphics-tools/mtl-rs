use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLIOCommandQueueType, MTLIOPriority, MTLIOScratchBufferAllocator};

extern_class!(
    /// A descriptor to create an [`MTLIOCommandQueue`](crate::MTLIOCommandQueue).
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocommandqueuedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLIOCommandQueueDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLIOCommandQueueDescriptor {}
);

unsafe impl CopyingHelper for MTLIOCommandQueueDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLIOCommandQueueDescriptor {}
);

impl MTLIOCommandQueueDescriptor {
    extern_methods!(
        /// The maximum number of command buffers that can be in flight at a given time for the queue.
        #[unsafe(method(maxCommandBufferCount))]
        #[unsafe(method_family = none)]
        pub fn max_command_buffer_count(&self) -> usize;

        /// Setter for [`max_command_buffer_count`][Self::max_command_buffer_count].
        #[unsafe(method(setMaxCommandBufferCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_command_buffer_count(
            &self,
            count: usize,
        );

        /// The priority of the commands executed by this queue.
        #[unsafe(method(priority))]
        #[unsafe(method_family = none)]
        pub fn priority(&self) -> MTLIOPriority;

        /// Setter for [`priority`][Self::priority].
        #[unsafe(method(setPriority:))]
        #[unsafe(method_family = none)]
        pub fn set_priority(
            &self,
            priority: MTLIOPriority,
        );

        /// The type (serial or concurrent) of the queue.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        pub fn queue_type(&self) -> MTLIOCommandQueueType;

        /// Setter for [`queue_type`][Self::queue_type].
        #[unsafe(method(setType:))]
        #[unsafe(method_family = none)]
        pub fn set_queue_type(
            &self,
            queue_type: MTLIOCommandQueueType,
        );

        /// The maximum number of IO commands that can be in flight at a given time for the queue.
        ///
        /// Zero uses the system-dependent maximum; a smaller number bounds the
        /// utilization of the storage device.
        #[unsafe(method(maxCommandsInFlight))]
        #[unsafe(method_family = none)]
        pub fn max_commands_in_flight(&self) -> usize;

        /// Setter for [`max_commands_in_flight`][Self::max_commands_in_flight].
        #[unsafe(method(setMaxCommandsInFlight:))]
        #[unsafe(method_family = none)]
        pub fn set_max_commands_in_flight(
            &self,
            count: usize,
        );

        /// An optional custom allocator for the scratch buffers the queue uses.
        ///
        /// An application can manage scratch buffers manually by implementing
        /// [`MTLIOScratchBufferAllocator`] and passing an instance here.
        #[unsafe(method(scratchBufferAllocator))]
        #[unsafe(method_family = none)]
        pub fn scratch_buffer_allocator(&self) -> Option<Retained<ProtocolObject<dyn MTLIOScratchBufferAllocator>>>;

        /// Setter for [`scratch_buffer_allocator`][Self::scratch_buffer_allocator].
        #[unsafe(method(setScratchBufferAllocator:))]
        #[unsafe(method_family = none)]
        pub fn set_scratch_buffer_allocator(
            &self,
            allocator: Option<&ProtocolObject<dyn MTLIOScratchBufferAllocator>>,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLIOCommandQueueDescriptor {
    extern_methods!(
        /// Initializes a descriptor with default values.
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
impl MTLIOCommandQueueDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        max_command_buffer_count: Option<usize>,
        priority: Option<MTLIOPriority>,
        queue_type: Option<MTLIOCommandQueueType>,
        max_commands_in_flight: Option<usize>,
        scratch_buffer_allocator: Option<&ProtocolObject<dyn MTLIOScratchBufferAllocator>>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(max_command_buffer_count) = max_command_buffer_count {
            descriptor.set_max_command_buffer_count(max_command_buffer_count);
        }
        if let Some(priority) = priority {
            descriptor.set_priority(priority);
        }
        if let Some(queue_type) = queue_type {
            descriptor.set_queue_type(queue_type);
        }
        if let Some(max_commands_in_flight) = max_commands_in_flight {
            descriptor.set_max_commands_in_flight(max_commands_in_flight);
        }
        if let Some(scratch_buffer_allocator) = scratch_buffer_allocator {
            descriptor.set_scratch_buffer_allocator(Some(scratch_buffer_allocator));
        }
        descriptor
    }
}
