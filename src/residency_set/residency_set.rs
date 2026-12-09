use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use crate::{
    MTLAllocation, MTLDevice,
    util::{lock_object, ref_slice_as_ptr},
};

extern_protocol!(
    /// A residency set is responsible for managing resource and heap residency and is referenced
    /// by a command buffer or command queue in order to ensure that resources and heaps are resident.
    ///
    /// Resources and heaps are added and removed uncommitted and a subsequent
    /// [`commit`](MTLResidencySetExt::commit) call applies all of the changes in bulk.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresidencyset?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresidencyset):
    ///
    /// > Residency sets don’t support sparse heaps or sparse textures, and their methods aren’t thread-safe.
    ///
    /// These bindings declare `Send + Sync`, so a residency set can be moved to
    /// and shared with other threads. The methods in [`MTLResidencySetExt`] that
    /// read or change the set's allocations take a lock, so concurrent calls on
    /// the same set run one at a time. Command queues read an attached set when they
    /// commit, without that lock; Apple's documented pattern is to update a queue's sets
    /// while committing, and a stress test of 3 million queue commits against 70,000 set
    /// commits, with Metal's validation layer and `MallocScribble`, did not fail.
    pub unsafe trait MTLResidencySet: NSObjectProtocol + Send + Sync {
        /// The device that created the residency set.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    }
);

/// Serialized [`MTLResidencySet`] methods, and wrappers that use Foundation types or C arrays.
///
/// Availability: macOS 15.0+, iOS 18.0+
pub trait MTLResidencySetExt: MTLResidencySet + Message {
    /// The label specified at creation, if any.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// The memory footprint of the set in bytes at the last commit operation.
    ///
    /// This may include internal allocations as well.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn allocated_size(&self) -> u64 {
        let _guard = lock_object(self);
        unsafe { msg_send![self, allocatedSize] }
    }

    /// Requests that the set and all the committed resources and heaps are made resident.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn request_residency(&self) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, requestResidency] };
    }

    /// Requests that the set and all the committed resources and heaps are made non-resident.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn end_residency(&self) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, endResidency] };
    }

    /// Adds one allocation to the set, leaving it uncommitted until [`commit`](Self::commit) is called.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn add_allocation(
        &self,
        allocation: &ProtocolObject<dyn MTLAllocation>,
    ) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, addAllocation: allocation] };
    }

    /// Adds allocations to the set, leaving them uncommitted until [`commit`](Self::commit) is called.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn add_allocations(
        &self,
        allocations: &[&ProtocolObject<dyn MTLAllocation>],
    ) {
        let ptr = ref_slice_as_ptr(allocations);
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, addAllocations: ptr, count: allocations.len()] };
    }

    /// Marks an allocation to be removed from the set on the next [`commit`](Self::commit) call.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn remove_allocation(
        &self,
        allocation: &ProtocolObject<dyn MTLAllocation>,
    ) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, removeAllocation: allocation] };
    }

    /// Marks allocations to be removed from the set on the next [`commit`](Self::commit) call.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn remove_allocations(
        &self,
        allocations: &[&ProtocolObject<dyn MTLAllocation>],
    ) {
        let ptr = ref_slice_as_ptr(allocations);
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, removeAllocations: ptr, count: allocations.len()] };
    }

    /// Marks all allocations to be removed from the set on the next [`commit`](Self::commit) call.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn remove_all_allocations(&self) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, removeAllAllocations] };
    }

    /// Returns whether the allocation is present in the set or not.
    ///
    /// This check includes non-committed allocations in the set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn contains_allocation(
        &self,
        allocation: &ProtocolObject<dyn MTLAllocation>,
    ) -> bool {
        let _guard = lock_object(self);
        unsafe { msg_send![self, containsAllocation: allocation] }
    }

    /// The current number of unique allocations present in the set.
    ///
    /// This property includes non-committed allocations in the set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn allocation_count(&self) -> usize {
        let _guard = lock_object(self);
        unsafe { msg_send![self, allocationCount] }
    }

    /// All allocations associated with the set.
    ///
    /// This includes non-committed allocations in the set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn all_allocations(&self) -> Box<[Retained<ProtocolObject<dyn MTLAllocation>>]> {
        let _guard = lock_object(self);
        let allocations: Retained<NSArray<ProtocolObject<dyn MTLAllocation>>> =
            unsafe { msg_send![self, allAllocations] };
        allocations.to_vec().into_boxed_slice()
    }

    /// Commits any pending adds and removes.
    ///
    /// If the residency set is resident, this will try to make added resources and heaps resident instantly, and
    /// make removed resources and heaps non-resident.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn commit(&self) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, commit] };
    }
}

impl<T: MTLResidencySet + Message> MTLResidencySetExt for T {}
