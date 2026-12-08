use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MTLCommandBuffer, MTLCommandBufferDescriptor, MTLDevice, MTLResidencySet, util::ref_slice_as_ptr};

extern_protocol!(
    /// A serial queue of command buffers to be executed by the device.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcommandqueue):
    ///
    /// > Each command queue is thread-safe and allows you to encode commands in multiple command buffers simultaneously.
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLCommandQueue: NSObjectProtocol + Send + Sync {
        /// The device this queue submits to.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Returns a new command buffer used to encode work into this queue that
        /// maintains strong references to resources used within the command buffer.
        ///
        /// Returns `None` if Metal cannot create the command buffer.
        #[unsafe(method(commandBuffer))]
        #[unsafe(method_family = none)]
        fn command_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLCommandBuffer>>>;

        /// Returns a new command buffer, configured by `descriptor`, used to encode work
        /// into this queue.
        ///
        /// Returns `None` if Metal cannot create the command buffer.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(commandBufferWithDescriptor:))]
        #[unsafe(method_family = none)]
        fn command_buffer_with_descriptor(
            &self,
            descriptor: &MTLCommandBufferDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLCommandBuffer>>>;

        /// Returns a new command buffer used to encode work into this queue that does not
        /// maintain strong references to resources used within the command buffer.
        ///
        /// Returns `None` if Metal cannot create the command buffer.
        #[unsafe(method(commandBufferWithUnretainedReferences))]
        #[unsafe(method_family = none)]
        fn command_buffer_with_unretained_references(&self) -> Option<Retained<ProtocolObject<dyn MTLCommandBuffer>>>;

        /// Informs Xcode about when debug capture should start and stop.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 10.13, iOS 11.0
        #[deprecated(note = "use MTLCaptureScope instead")]
        #[unsafe(method(insertDebugCaptureBoundary))]
        #[unsafe(method_family = none)]
        fn insert_debug_capture_boundary(&self);

        /// Marks the residency set as part of the command queue execution.
        ///
        /// This ensures that the residency set is resident during execution of all the command buffers
        /// within the queue.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(addResidencySet:))]
        #[unsafe(method_family = none)]
        fn add_residency_set(
            &self,
            residency_set: &ProtocolObject<dyn MTLResidencySet>,
        );

        /// Removes the residency set from the command queue execution.
        ///
        /// This ensures that only the remaining residency sets are resident during execution of all the
        /// command buffers within the queue.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(removeResidencySet:))]
        #[unsafe(method_family = none)]
        fn remove_residency_set(
            &self,
            residency_set: &ProtocolObject<dyn MTLResidencySet>,
        );
    }
);

/// Rust-native wrappers for [`MTLCommandQueue`] string properties and residency-set arrays.
pub trait MTLCommandQueueExt: MTLCommandQueue + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Sets the string that helps identify this object.
    fn set_label(
        &self,
        label: Option<&str>,
    ) where
        Self: Sized,
    {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    /// Marks the residency sets as part of the command queue execution.
    ///
    /// This ensures that the residency sets are resident during execution of all the command buffers
    /// within the queue.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn add_residency_sets(
        &self,
        residency_sets: &[&ProtocolObject<dyn MTLResidencySet>],
    ) where
        Self: Sized,
    {
        let count = residency_sets.len();
        let residency_sets = ref_slice_as_ptr(residency_sets);
        unsafe {
            let _: () = msg_send![self, addResidencySets: residency_sets, count: count];
        }
    }

    /// Removes the residency sets from the command queue execution.
    ///
    /// This ensures that only the remaining residency sets are resident during execution of all the
    /// command buffers within the queue.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn remove_residency_sets(
        &self,
        residency_sets: &[&ProtocolObject<dyn MTLResidencySet>],
    ) where
        Self: Sized,
    {
        let count = residency_sets.len();
        let residency_sets = ref_slice_as_ptr(residency_sets);
        unsafe {
            let _: () = msg_send![self, removeResidencySets: residency_sets, count: count];
        }
    }
}

impl<T: MTLCommandQueue + Message> MTLCommandQueueExt for T {}
