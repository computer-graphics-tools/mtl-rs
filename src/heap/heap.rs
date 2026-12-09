use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;

use crate::{
    MTLAccelerationStructure, MTLAccelerationStructureDescriptor, MTLAllocation, MTLBuffer, MTLCPUCacheMode, MTLDevice,
    MTLHazardTrackingMode, MTLHeapType, MTLPurgeableState, MTLResourceOptions, MTLStorageMode, MTLTexture,
    MTLTextureDescriptor,
};

extern_protocol!(
    /// A memory pool from which you can sub-allocate buffers, textures, and acceleration structures.
    ///
    /// Availability: macOS 10.13+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlheap?language=objc)
    ///
    /// # Thread safety
    ///
    /// `Send + Sync` through [`MTLAllocation`]. Apple documents no thread-safety rule for allocating from a heap
    /// or setting its purgeable state, and does not call them unsafe to use concurrently, so these methods stay safe.
    pub unsafe trait MTLHeap: MTLAllocation {
        /// The device this heap was created against. This heap can only be used with this device.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Current heap storage mode, default is [`MTLStorageMode::PRIVATE`].
        ///
        /// All resources created from this heap share the same storage mode.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(storageMode))]
        #[unsafe(method_family = none)]
        fn storage_mode(&self) -> MTLStorageMode;

        /// CPU cache mode for the heap. Default is [`MTLCPUCacheMode::DEFAULT_CACHE`].
        ///
        /// All resources created from this heap share the same cache mode.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(cpuCacheMode))]
        #[unsafe(method_family = none)]
        fn cpu_cache_mode(&self) -> MTLCPUCacheMode;

        /// Whether or not the heap is hazard tracked.
        ///
        /// When a resource on a hazard tracked heap is modified, reads and writes from any other resource on that heap
        /// will be delayed until the modification is complete. Similarly, modifying heap resources will be delayed
        /// until all in-flight reads and writes from resources suballocated on that heap have completed. For optimal
        /// performance, perform hazard tracking manually through [`MTLFence`](crate::MTLFence) or
        /// [`MTLEvent`](crate::MTLEvent) instead. Resources on the heap may opt-out of hazard tracking individually
        /// when the heap is hazard tracked, however resources cannot opt-in to hazard tracking when the heap is not
        /// hazard tracked.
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

        /// Heap size in bytes, specified at creation time and rounded up to device specific alignment.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(size))]
        #[unsafe(method_family = none)]
        fn size(&self) -> usize;

        /// The size in bytes, of all resources allocated from the heap.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(usedSize))]
        #[unsafe(method_family = none)]
        fn used_size(&self) -> usize;

        /// The size in bytes of the current heap allocation.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(currentAllocatedSize))]
        #[unsafe(method_family = none)]
        fn current_allocated_size(&self) -> usize;

        /// The maximum size that can be successfully allocated from the heap in bytes, taking into notice the given
        /// alignment.
        ///
        /// `alignment` needs to be zero, or a power of two. Provides a measure of fragmentation within the heap.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(maxAvailableSizeWithAlignment:))]
        #[unsafe(method_family = none)]
        fn max_available_size(
            &self,
            alignment: usize,
        ) -> usize;

        /// Creates a new buffer backed by heap memory.
        ///
        /// The requested storage and CPU cache modes must match the storage and CPU cache modes of the heap.
        /// Returns `None` if the heap is full.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(newBufferWithLength:options:))]
        #[unsafe(method_family = new)]
        fn new_buffer(
            &self,
            length: usize,
            options: MTLResourceOptions,
        ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Creates a new texture backed by heap memory.
        ///
        /// The requested storage and CPU cache modes must match the storage and CPU cache modes of the heap, with the
        /// exception that the requested storage mode can be [`MTLStorageMode::MEMORYLESS`]. Returns `None` if the
        /// heap is full.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(newTextureWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_texture(
            &self,
            descriptor: &MTLTextureDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// Sets or queries the purgeability state of the heap, returning the prior (or current) state.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(setPurgeableState:))]
        #[unsafe(method_family = none)]
        fn set_purgeable_state(
            &self,
            state: MTLPurgeableState,
        ) -> MTLPurgeableState;

        /// The type of the heap. The default value is [`MTLHeapType::AUTOMATIC`].
        ///
        /// This constrains the resource creation functions that are available on the heap.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        fn r#type(&self) -> MTLHeapType;

        /// Creates a new buffer backed by heap memory at the specified placement offset.
        ///
        /// This method can only be used when the heap type is [`MTLHeapType::PLACEMENT`]. Use
        /// [`MTLDevice::heap_buffer_size_and_align`] to determine `required_size` and `required_alignment`. Any
        /// resources that exist in this heap at the overlapping half-open range `offset..offset + required_size` are
        /// implicitly aliased with the new resource.
        ///
        /// # Arguments
        ///
        /// * `length` - The requested size of the buffer, in bytes.
        /// * `options` - The requested options of the buffer, of which the storage and CPU cache mode must match
        ///   those of the heap.
        /// * `offset` - The requested offset of the buffer inside the heap, in bytes. Behavior is undefined if
        ///   `offset + required_size > heap.size()` or `offset % required_alignment != 0`.
        ///
        /// Returns `None` if the heap is not a placement heap.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(newBufferWithLength:options:offset:))]
        #[unsafe(method_family = new)]
        fn new_buffer_with_offset(
            &self,
            length: usize,
            options: MTLResourceOptions,
            offset: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Creates a new texture backed by heap memory at the specified placement offset.
        ///
        /// This method can only be used when the heap type is [`MTLHeapType::PLACEMENT`]. Use
        /// [`MTLDevice::heap_texture_size_and_align`] to determine `required_size` and `required_alignment`. Any
        /// resources that exist in this heap at the overlapping half-open range `offset..offset + required_size` are
        /// implicitly aliased with the new resource.
        ///
        /// # Arguments
        ///
        /// * `descriptor` - The requested properties of the texture, of which the storage and CPU cache mode must
        ///   match those of the heap.
        /// * `offset` - The requested offset of the texture inside the heap, in bytes. Behavior is undefined if
        ///   `offset + required_size > heap.size()` and `offset % required_alignment != 0`.
        ///
        /// Returns `None` if the heap is not a placement heap.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(newTextureWithDescriptor:offset:))]
        #[unsafe(method_family = new)]
        fn new_texture_with_offset(
            &self,
            descriptor: &MTLTextureDescriptor,
            offset: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// Creates a new acceleration structure backed by heap memory.
        ///
        /// Returns `None` if the heap is full. The acceleration structure merely represents storage for an
        /// acceleration structure; it still needs to be populated via a build, copy, refit, etc.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(newAccelerationStructureWithSize:))]
        #[unsafe(method_family = new)]
        fn new_acceleration_structure_with_size(
            &self,
            size: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLAccelerationStructure>>>;

        /// Creates a new acceleration structure backed by heap memory, inferring its size from the descriptor.
        ///
        /// Returns `None` if the heap is full. The acceleration structure merely represents storage for an
        /// acceleration structure; it still needs to be populated via a build, copy, refit, etc.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(newAccelerationStructureWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_acceleration_structure_with_descriptor(
            &self,
            descriptor: &MTLAccelerationStructureDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLAccelerationStructure>>>;

        /// Creates a new acceleration structure backed by heap memory at the specified placement offset.
        ///
        /// This method can only be used when the heap type is [`MTLHeapType::PLACEMENT`]. Use
        /// [`MTLDevice::heap_acceleration_structure_size_and_align`] to determine `required_size` and
        /// `required_alignment`. Any resources that exist in this heap at the overlapping half-open range
        /// `offset..offset + required_size` are implicitly aliased with the new resource.
        ///
        /// # Arguments
        ///
        /// * `size` - The requested size of the acceleration structure, in bytes.
        /// * `offset` - The requested offset of the acceleration structure inside the heap, in bytes. Behavior is
        ///   undefined if `offset + required_size > heap.size()` or `offset % required_alignment != 0`.
        ///
        /// Returns `None` if the heap is not a placement heap.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(newAccelerationStructureWithSize:offset:))]
        #[unsafe(method_family = new)]
        fn new_acceleration_structure_with_size_and_offset(
            &self,
            size: usize,
            offset: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLAccelerationStructure>>>;

        /// Creates a new acceleration structure backed by heap memory at the specified placement offset, computing
        /// its size from the descriptor.
        ///
        /// This method can only be used when the heap type is [`MTLHeapType::PLACEMENT`]. Use
        /// [`MTLDevice::heap_acceleration_structure_size_and_align_with_descriptor`] to determine `required_size` and
        /// `required_alignment`. Any resources that exist in this heap at the overlapping half-open range
        /// `offset..offset + required_size` are implicitly aliased with the new resource.
        ///
        /// # Arguments
        ///
        /// * `descriptor` - The acceleration structure descriptor.
        /// * `offset` - The requested offset of the acceleration structure inside the heap, in bytes. Behavior is
        ///   undefined if `offset + required_size > heap.size()` or `offset % required_alignment != 0`.
        ///
        /// Returns `None` if the heap is not a placement heap.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(newAccelerationStructureWithDescriptor:offset:))]
        #[unsafe(method_family = new)]
        fn new_acceleration_structure_with_descriptor_and_offset(
            &self,
            descriptor: &MTLAccelerationStructureDescriptor,
            offset: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLAccelerationStructure>>>;
    }
);

/// Rust-native accessors for [`MTLHeap`] properties that use Foundation types.
///
/// Availability: macOS 10.13+, iOS 10.0+
pub trait MTLHeapExt: MTLHeap + Message {
    /// A string to help identify this heap.
    ///
    /// Availability: macOS 10.13+, iOS 10.0+
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Sets the string that helps identify this heap; `None` clears it.
    ///
    /// Availability: macOS 10.13+, iOS 10.0+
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
}

impl<T: MTLHeap + Message> MTLHeapExt for T {}
