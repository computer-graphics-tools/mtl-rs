use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use super::MTLHeapType;
use crate::{MTLCPUCacheMode, MTLHazardTrackingMode, MTLResourceOptions, MTLSparsePageSize, MTLStorageMode};

extern_class!(
    /// Describes the properties of an [`MTLHeap`](crate::MTLHeap) to create.
    ///
    /// Availability: macOS 10.13+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlheapdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLHeapDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLHeapDescriptor {}
);

unsafe impl CopyingHelper for MTLHeapDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLHeapDescriptor {}
);

impl MTLHeapDescriptor {
    extern_methods!(
        /// Requested size of the heap's backing memory.
        ///
        /// The size may be rounded up to GPU page granularity.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(size))]
        #[unsafe(method_family = none)]
        pub fn size(&self) -> usize;

        /// Setter for [`size`](Self::size).
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(setSize:))]
        #[unsafe(method_family = none)]
        pub fn set_size(
            &self,
            size: usize,
        );

        /// Storage mode for the heap. Default is [`MTLStorageMode::PRIVATE`].
        ///
        /// All resources created from this heap share the same storage mode.
        /// [`MTLStorageMode::MANAGED`] and [`MTLStorageMode::MEMORYLESS`] are disallowed.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(storageMode))]
        #[unsafe(method_family = none)]
        pub fn storage_mode(&self) -> MTLStorageMode;

        /// Setter for [`storage_mode`](Self::storage_mode).
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(setStorageMode:))]
        #[unsafe(method_family = none)]
        pub fn set_storage_mode(
            &self,
            storage_mode: MTLStorageMode,
        );

        /// CPU cache mode for the heap. Default is [`MTLCPUCacheMode::DEFAULT_CACHE`].
        ///
        /// All resources created from this heap share the same cache mode.
        /// CPU cache mode is ignored for [`MTLStorageMode::PRIVATE`].
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(cpuCacheMode))]
        #[unsafe(method_family = none)]
        pub fn cpu_cache_mode(&self) -> MTLCPUCacheMode;

        /// Setter for [`cpu_cache_mode`](Self::cpu_cache_mode).
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(setCpuCacheMode:))]
        #[unsafe(method_family = none)]
        pub fn set_cpu_cache_mode(
            &self,
            cpu_cache_mode: MTLCPUCacheMode,
        );

        /// Hazard tracking mode for the heap. The default value is [`MTLHazardTrackingMode::DEFAULT`].
        ///
        /// For heaps, [`MTLHazardTrackingMode::DEFAULT`] is treated as [`MTLHazardTrackingMode::UNTRACKED`].
        /// Setting the hazard tracking mode to [`MTLHazardTrackingMode::TRACKED`] causes hazard tracking to be enabled
        /// for the heap.
        /// When a resource on a hazard tracked heap is modified, reads and writes from all resources suballocated on that heap will be delayed until the modification is complete.
        /// Similarly, modifying heap resources will be delayed until all in-flight reads and writes from all resources suballocated on that heap have completed.
        /// For optimal performance, perform hazard tracking manually through [`MTLFence`](crate::MTLFence) or
        /// [`MTLEvent`](crate::MTLEvent) instead.
        /// All resources created from this heap share the same hazard tracking mode.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(hazardTrackingMode))]
        #[unsafe(method_family = none)]
        pub fn hazard_tracking_mode(&self) -> MTLHazardTrackingMode;

        /// Setter for [`hazard_tracking_mode`](Self::hazard_tracking_mode).
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(setHazardTrackingMode:))]
        #[unsafe(method_family = none)]
        pub fn set_hazard_tracking_mode(
            &self,
            hazard_tracking_mode: MTLHazardTrackingMode,
        );

        /// A packed tuple of the [`storage_mode`](Self::storage_mode), [`cpu_cache_mode`](Self::cpu_cache_mode) and
        /// [`hazard_tracking_mode`](Self::hazard_tracking_mode) properties.
        ///
        /// Modifications to this property are reflected in the other properties and vice versa.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(resourceOptions))]
        #[unsafe(method_family = none)]
        pub fn resource_options(&self) -> MTLResourceOptions;

        /// Setter for [`resource_options`](Self::resource_options).
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(setResourceOptions:))]
        #[unsafe(method_family = none)]
        pub fn set_resource_options(
            &self,
            resource_options: MTLResourceOptions,
        );

        /// The type of the heap. The default value is [`MTLHeapType::AUTOMATIC`].
        ///
        /// This constrains the resource creation functions that are available.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        pub fn r#type(&self) -> MTLHeapType;

        /// Setter for [`r#type`](Self::type).
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(setType:))]
        #[unsafe(method_family = none)]
        pub fn set_type(
            &self,
            r#type: MTLHeapType,
        );

        /// The sparse page size to use for resources created from the heap.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(sparsePageSize))]
        #[unsafe(method_family = none)]
        pub fn sparse_page_size(&self) -> MTLSparsePageSize;

        /// Setter for [`sparse_page_size`](Self::sparse_page_size).
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setSparsePageSize:))]
        #[unsafe(method_family = none)]
        pub fn set_sparse_page_size(
            &self,
            sparse_page_size: MTLSparsePageSize,
        );
    );

    /// Specifies the largest sparse page size that the Metal heap supports.
    ///
    /// This parameter only affects the heap if you set the [`r#type`](Self::type) property of this descriptor
    /// to [`MTLHeapType::PLACEMENT`].
    ///
    /// The value you assign to this property determines the compatibility of the Metal heap with placement sparse
    /// resources, because placement sparse resources require that their sparse page size be less than or equal to the
    /// placement sparse page of the Metal heap that this property controls.
    ///
    /// This value is 0 by default, which maps to `None`.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn max_compatible_placement_sparse_page_size(&self) -> Option<MTLSparsePageSize> {
        let page_size: MTLSparsePageSize = unsafe { msg_send![self, maxCompatiblePlacementSparsePageSize] };
        (page_size.0 != 0).then_some(page_size)
    }

    /// Setter for [`max_compatible_placement_sparse_page_size`](Self::max_compatible_placement_sparse_page_size);
    /// `None` stores 0.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn set_max_compatible_placement_sparse_page_size(
        &self,
        page_size: Option<MTLSparsePageSize>,
    ) {
        let raw = page_size.map_or(0, |page_size| page_size.0);
        unsafe {
            let _: () = msg_send![self, setMaxCompatiblePlacementSparsePageSize: raw];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLHeapDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLHeapDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        size: Option<usize>,
        storage_mode: Option<MTLStorageMode>,
        cpu_cache_mode: Option<MTLCPUCacheMode>,
        sparse_page_size: Option<MTLSparsePageSize>,
        hazard_tracking_mode: Option<MTLHazardTrackingMode>,
        resource_options: Option<MTLResourceOptions>,
        r#type: Option<MTLHeapType>,
        max_compatible_placement_sparse_page_size: Option<MTLSparsePageSize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(size) = size {
            descriptor.set_size(size);
        }
        if let Some(storage_mode) = storage_mode {
            descriptor.set_storage_mode(storage_mode);
        }
        if let Some(cpu_cache_mode) = cpu_cache_mode {
            descriptor.set_cpu_cache_mode(cpu_cache_mode);
        }
        if let Some(sparse_page_size) = sparse_page_size {
            descriptor.set_sparse_page_size(sparse_page_size);
        }
        if let Some(hazard_tracking_mode) = hazard_tracking_mode {
            descriptor.set_hazard_tracking_mode(hazard_tracking_mode);
        }
        if let Some(resource_options) = resource_options {
            descriptor.set_resource_options(resource_options);
        }
        if let Some(r#type) = r#type {
            descriptor.set_type(r#type);
        }
        if let Some(max_compatible_placement_sparse_page_size) = max_compatible_placement_sparse_page_size {
            descriptor.set_max_compatible_placement_sparse_page_size(Some(max_compatible_placement_sparse_page_size));
        }
        descriptor
    }
}
