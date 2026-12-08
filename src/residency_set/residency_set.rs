use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use crate::{MTLAllocation, MTLDevice, util::ref_slice_as_ptr};

extern_protocol!(
    /// A residency set is responsible for managing resource and heap residency and is referenced
    /// by a command buffer or command queue in order to ensure that resources and heaps are resident.
    ///
    /// Resources and heaps are added and removed uncommitted and a subsequent [`commit`](Self::commit) call applies
    /// all of the changes in bulk.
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
    /// These bindings declare `Send + Sync` so a residency set can be moved and
    /// shared between threads; callers must not call its methods from several
    /// threads at once.
    pub unsafe trait MTLResidencySet: NSObjectProtocol + Send + Sync {
        /// The device that created the residency set.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The memory footprint of the set in bytes at the last commit operation.
        ///
        /// This may include internal allocations as well.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(allocatedSize))]
        #[unsafe(method_family = none)]
        fn allocated_size(&self) -> u64;

        /// Requests that the set and all the committed resources and heaps are made resident.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(requestResidency))]
        #[unsafe(method_family = none)]
        fn request_residency(&self);

        /// Requests that the set and all the committed resources and heaps are made non-resident.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(endResidency))]
        #[unsafe(method_family = none)]
        fn end_residency(&self);

        /// Adds one allocation to the set, leaving it uncommitted until [`commit`](Self::commit) is called.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(addAllocation:))]
        #[unsafe(method_family = none)]
        fn add_allocation(
            &self,
            allocation: &ProtocolObject<dyn MTLAllocation>,
        );

        /// Marks an allocation to be removed from the set on the next [`commit`](Self::commit) call.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(removeAllocation:))]
        #[unsafe(method_family = none)]
        fn remove_allocation(
            &self,
            allocation: &ProtocolObject<dyn MTLAllocation>,
        );

        /// Marks all allocations to be removed from the set on the next [`commit`](Self::commit) call.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(removeAllAllocations))]
        #[unsafe(method_family = none)]
        fn remove_all_allocations(&self);

        /// Returns whether the allocation is present in the set or not.
        ///
        /// This check includes non-committed allocations in the set.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(containsAllocation:))]
        #[unsafe(method_family = none)]
        fn contains_allocation(
            &self,
            allocation: &ProtocolObject<dyn MTLAllocation>,
        ) -> bool;

        /// The current number of unique allocations present in the set.
        ///
        /// This property includes non-committed allocations in the set.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(allocationCount))]
        #[unsafe(method_family = none)]
        fn allocation_count(&self) -> usize;

        /// Commits any pending adds and removes.
        ///
        /// If the residency set is resident, this will try to make added resources and heaps resident instantly, and
        /// make removed resources and heaps non-resident.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(commit))]
        #[unsafe(method_family = none)]
        fn commit(&self);
    }
);

/// Rust-native wrappers for [`MTLResidencySet`] methods that use Foundation types or C arrays.
///
/// Availability: macOS 15.0+, iOS 18.0+
pub trait MTLResidencySetExt: MTLResidencySet + Message {
    /// The label specified at creation, if any.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// All allocations associated with the set.
    ///
    /// This includes non-committed allocations in the set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn all_allocations(&self) -> Box<[Retained<ProtocolObject<dyn MTLAllocation>>]>
    where
        Self: Sized,
    {
        let allocations: Retained<NSArray<ProtocolObject<dyn MTLAllocation>>> =
            unsafe { msg_send![self, allAllocations] };
        allocations.to_vec().into_boxed_slice()
    }

    /// Adds allocations to the set, leaving them uncommitted until [`commit`](MTLResidencySet::commit) is called.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn add_allocations(
        &self,
        allocations: &[&ProtocolObject<dyn MTLAllocation>],
    ) where
        Self: Sized,
    {
        let ptr = ref_slice_as_ptr(allocations);
        unsafe { msg_send![self, addAllocations: ptr, count: allocations.len()] }
    }

    /// Marks allocations to be removed from the set on the next [`commit`](MTLResidencySet::commit) call.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    fn remove_allocations(
        &self,
        allocations: &[&ProtocolObject<dyn MTLAllocation>],
    ) where
        Self: Sized,
    {
        let ptr = ref_slice_as_ptr(allocations);
        unsafe { msg_send![self, removeAllocations: ptr, count: allocations.len()] }
    }
}

impl<T: MTLResidencySet + Message> MTLResidencySetExt for T {}
