use objc2::extern_protocol;
use objc2_foundation::NSObjectProtocol;

extern_protocol!(
    /// Base protocol for Metal allocations.
    ///
    /// This protocol provides a common interface for adding Metal resources to [`MTLResidencySet`](crate::MTLResidencySet)
    /// instances. Call [`MTLResidencySetExt::add_allocation`](crate::MTLResidencySetExt::add_allocation) to add a Metal
    /// resource allocation to a residency set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlallocation?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlallocation):
    ///
    /// > `protocol MTLAllocation : NSObjectProtocol`
    ///
    /// Apple does not declare this protocol `Sendable`. These bindings still
    /// declare `Send + Sync`, so every subprotocol (resources, heaps, pipeline
    /// states) can be moved and shared between threads. Apple's synchronization
    /// rules for modifying resource contents still apply.
    pub unsafe trait MTLAllocation: NSObjectProtocol + Send + Sync {
        /// The size, in bytes, occupied by this allocation.
        ///
        /// [`MTLResource`](crate::MTLResource) has provided it since macOS 10.13, iOS 11.0.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(allocatedSize))]
        #[unsafe(method_family = none)]
        fn allocated_size(&self) -> usize;
    }
);
