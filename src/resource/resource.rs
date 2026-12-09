use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSError, NSMachErrorDomain, NSString};

use crate::{
    MTLAllocation, MTLCPUCacheMode, MTLDevice, MTLHazardTrackingMode, MTLHeap, MTLPurgeableState, MTLResourceOptions,
    MTLStorageMode, MetalError, MetalErrorBridge,
};

extern_protocol!(
    /// Common APIs available for [`MTLBuffer`](crate::MTLBuffer) and [`MTLTexture`](crate::MTLTexture) instances.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresource?language=objc)
    ///
    /// # Thread safety
    ///
    /// `Send + Sync` through [`MTLAllocation`]. The label is atomic. Apple documents no thread-safety rule for
    /// [`set_purgeable_state`](Self::set_purgeable_state), [`make_aliasable`](Self::make_aliasable) or
    /// [`set_owner_with_identity`](MTLResourceExt::set_owner_with_identity), and does not call them unsafe to use
    /// concurrently, so they stay safe.
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLResource` protocol.
    pub unsafe trait MTLResource: MTLAllocation {
        /// The device this resource was created against. This resource can only be used with this device.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The cache mode used for the CPU mapping for this resource.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(cpuCacheMode))]
        #[unsafe(method_family = none)]
        fn cpu_cache_mode(&self) -> MTLCPUCacheMode;

        /// The resource storage mode used for the CPU mapping for this resource.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(storageMode))]
        #[unsafe(method_family = none)]
        fn storage_mode(&self) -> MTLStorageMode;

        /// Whether or not the resource is hazard tracked.
        ///
        /// This value can be either [`MTLHazardTrackingMode::UNTRACKED`] or [`MTLHazardTrackingMode::TRACKED`].
        /// Resources created from heaps are by default untracked, whereas resources created from the device are by
        /// default tracked.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(hazardTrackingMode))]
        #[unsafe(method_family = none)]
        fn hazard_tracking_mode(&self) -> MTLHazardTrackingMode;

        /// A packed tuple of the [`storage_mode`](Self::storage_mode), [`cpu_cache_mode`](Self::cpu_cache_mode) and
        /// [`hazard_tracking_mode`](Self::hazard_tracking_mode) properties.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(resourceOptions))]
        #[unsafe(method_family = none)]
        fn resource_options(&self) -> MTLResourceOptions;

        /// Sets (or queries) the purgeability state of a resource.
        ///
        /// Synchronously sets the purgeability state of a resource and returns what the prior (or current) state is.
        /// If the device is keeping a cached copy of the resource, both the shared copy and cached copy are made
        /// purgeable. Any access to the resource by either the CPU or device will be undefined.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(setPurgeableState:))]
        #[unsafe(method_family = none)]
        fn set_purgeable_state(
            &self,
            state: MTLPurgeableState,
        ) -> MTLPurgeableState;

        /// The heap from which this resource was created, or `None` when the resource is not backed by a heap.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(heap))]
        #[unsafe(method_family = none)]
        fn heap(&self) -> Option<Retained<ProtocolObject<dyn MTLHeap>>>;

        /// The offset inside the heap at which this resource was created.
        ///
        /// Zero when this resource was not created on a heap with [`MTLHeapType::PLACEMENT`](crate::MTLHeapType::PLACEMENT).
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(heapOffset))]
        #[unsafe(method_family = none)]
        fn heap_offset(&self) -> usize;

        /// Allows future heap sub-allocations to alias against this resource's memory.
        ///
        /// It is illegal to call this method on a non heap-based resource.
        /// It is also illegal to call this method on texture views created from heap-based textures.
        /// The debug layer will raise an exception. Calling this method on textures sub-allocated
        /// from buffers backed by heap memory has no effect.
        /// Once a resource is made aliasable, the decision cannot be reverted.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(makeAliasable))]
        #[unsafe(method_family = none)]
        fn make_aliasable(&self);

        /// Returns whether future heap sub-allocations may alias against this resource's memory.
        ///
        /// Returns `true` if [`make_aliasable`](Self::make_aliasable) was previously successfully called on this
        /// resource, `false` otherwise. If the resource is sub-allocated from another resource created on the heap,
        /// this returns the aliasing state of that base resource. Also returns `false` when the storage mode is
        /// memoryless.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(isAliasable))]
        #[unsafe(method_family = none)]
        fn is_aliasable(&self) -> bool;
    }
);

/// Rust-native wrappers for [`MTLResource`] members that use Foundation types or Mach status codes.
///
/// Availability: macOS 10.11+, iOS 8.0+
pub trait MTLResourceExt: MTLResource + Message {
    /// A string to help identify this object.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Sets the string that helps identify this object; `None` clears it.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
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

    /// Assigns ownership of the resource's underlying memory to another task for the purposes of VM accounting.
    ///
    /// `task_id_token` is a Mach `task_id_token_t`.
    ///
    /// # Errors
    ///
    /// Returns an error in `NSMachErrorDomain` carrying the Mach `kern_return_t` status when it is not
    /// `KERN_SUCCESS`.
    ///
    /// Availability: macOS 14.4+, iOS 17.4+, tvOS 17.4+
    fn set_owner_with_identity(
        &self,
        task_id_token: u32,
    ) -> Result<(), MetalError>
    where
        Self: Sized,
    {
        let status: i32 = unsafe { msg_send![self, setOwnerWithIdentity: task_id_token] };
        if status == 0 {
            return Ok(());
        }
        let error = unsafe { NSError::errorWithDomain_code_userInfo(NSMachErrorDomain, status as isize, None) };
        Err(MetalError::from_nserror(error))
    }
}

impl<T: MTLResource + Message> MTLResourceExt for T {}
