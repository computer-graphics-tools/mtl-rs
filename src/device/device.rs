use std::{cell::Cell, ffi::c_void, path::Path};

use block2::{Block, RcBlock};
use dispatch2::DispatchData;
use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject, sel};
use objc2_foundation::{NSArray, NSBundle, NSCopying, NSError, NSObjectProtocol, NSPageSize, NSString};
use objc2_io_surface::IOSurfaceRef;

use super::{MTLArchitecture, MTLSizeAndAlign};
#[cfg(target_os = "macos")]
#[expect(deprecated, reason = "imports the deprecated MTLDeviceLocation")]
use crate::MTLDeviceLocation;
#[cfg(not(target_abi = "macabi"))]
#[expect(deprecated, reason = "imports the deprecated MTLFeatureSet")]
use crate::MTLFeatureSet;
use crate::{
    CallbackBlock, MTL4Archive, MTL4ArgumentTable, MTL4ArgumentTableDescriptor, MTL4BinaryFunction,
    MTL4CommandAllocatorDescriptor, MTL4CommandQueueDescriptor, MTL4CompilerDescriptor, MTL4CounterHeap,
    MTL4CounterHeapDescriptor, MTL4CounterHeapType, MTL4PipelineDataSetSerializer,
    MTL4PipelineDataSetSerializerDescriptor, MTLAccelerationStructure, MTLArgumentBuffersTier, MTLArgumentEncoder,
    MTLBinaryArchive, MTLBinaryArchiveDescriptor, MTLBuffer, MTLBufferBinding, MTLCommandQueue,
    MTLCommandQueueDescriptor, MTLCompileOptions, MTLComputePipelineDescriptor, MTLComputePipelineState,
    MTLCounterSampleBuffer, MTLCounterSampleBufferDescriptor, MTLCounterSamplingPoint, MTLCounterSet,
    MTLDepthStencilDescriptor, MTLDepthStencilState, MTLDynamicLibrary, MTLEvent, MTLFence, MTLFunction,
    MTLFunctionHandle, MTLGPUFamily, MTLHeap, MTLHeapDescriptor, MTLIOCommandQueue, MTLIOCommandQueueDescriptor,
    MTLIOCompressionMethod, MTLIOFileHandle, MTLIndirectCommandBuffer, MTLIndirectCommandBufferDescriptor, MTLLibrary,
    MTLLogState, MTLLogStateDescriptor, MTLMeshRenderPipelineDescriptor, MTLNewComputePipelineStateCompletionHandler,
    MTLNewComputePipelineStateWithReflectionCompletionHandler, MTLNewLibraryCompletionHandler,
    MTLNewRenderPipelineStateCompletionHandler, MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    MTLPipelineOption, MTLPixelFormat, MTLRasterizationRateMap, MTLRasterizationRateMapDescriptor,
    MTLReadWriteTextureTier, MTLRegion, MTLRenderPipelineDescriptor, MTLRenderPipelineReflection,
    MTLRenderPipelineState, MTLResidencySet, MTLResidencySetDescriptor, MTLResourceOptions,
    MTLResourceViewPoolDescriptor, MTLSamplePosition, MTLSamplerDescriptor, MTLSamplerState, MTLSharedEvent,
    MTLSharedEventHandle, MTLSharedTextureHandle, MTLSize, MTLSparsePageSize, MTLSparseTextureRegionAlignmentMode,
    MTLTensor, MTLTensorBufferAttachments, MTLTensorDescriptor, MTLTexture, MTLTextureDescriptor, MTLTextureType,
    MTLTextureViewPool, MetalError, MetalErrorBridge,
    acceleration_structure::{MTLAccelerationStructureDescriptor, MTLAccelerationStructureSizes},
    argument::MTLArgumentDescriptor,
    compute_pipeline::MTLComputePipelineReflection,
    function_stitching::MTLStitchedLibraryDescriptor,
    render_pipeline::MTLTileRenderPipelineDescriptor,
    util::{ARGUMENT_TABLE_DESCRIPTOR_KEY, file_url, retain_associated, weak_symbol},
};

/// A CPU or GPU timestamp sampled by [`MTLDeviceExt::sample_timestamps`].
pub type MTLTimestamp = u64;

/// Why [`MTLDeviceExt::new_buffer_with_bytes_no_copy`] did not create a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoCopyBufferError {
    /// The storage does not start on a page boundary.
    Misaligned {
        /// The storage's start address.
        address: usize,
        /// The virtual memory page size.
        page_size: usize,
    },
    /// The storage length is zero or not a multiple of the page size.
    InvalidLength {
        /// The storage length in bytes.
        length: usize,
        /// The virtual memory page size.
        page_size: usize,
    },
    /// Metal returned no buffer.
    CreationFailed,
}

impl std::fmt::Display for NoCopyBufferError {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Misaligned {
                address,
                page_size,
            } => {
                write!(formatter, "storage address {address:#x} is not aligned to the {page_size}-byte page size")
            },
            Self::InvalidLength {
                length,
                page_size,
            } => {
                write!(formatter, "storage length {length} is not a nonzero multiple of the {page_size}-byte page size")
            },
            Self::CreationFailed => formatter.write_str("Metal failed to create the buffer"),
        }
    }
}

impl std::error::Error for NoCopyBufferError {}

extern_protocol!(
    /// A processor capable of data-parallel computations.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldevice?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be genuine Objective-C objects conforming to
    /// `MTLDevice`, including Metal's thread-safety contract.
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtldevice):
    ///
    /// > `protocol MTLDevice : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLDevice: NSObjectProtocol + Send + Sync {
        /// The IORegistry ID for the Metal device.
        ///
        /// The value is global to all tasks and may be used to identify the GPU across task boundaries.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(registryID))]
        #[unsafe(method_family = none)]
        fn registry_id(&self) -> u64;

        /// The device's architecture information.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(architecture))]
        #[unsafe(method_family = none)]
        fn architecture(&self) -> Retained<MTLArchitecture>;

        /// The maximum number of threads along each dimension.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(maxThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        fn max_threads_per_threadgroup(&self) -> MTLSize;

        /// Whether this is the low-power device on systems that support automatic graphics switching.
        ///
        /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(isLowPower))]
        #[unsafe(method_family = none)]
        fn is_low_power(&self) -> bool;

        /// Whether this GPU supports no displays, on systems that include more than one GPU.
        ///
        /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(isHeadless))]
        #[unsafe(method_family = none)]
        fn is_headless(&self) -> bool;

        /// Whether this GPU is removable.
        ///
        /// If a GPU is removed without warning, APIs may fail even with good input, even before a
        /// notification can inform the application that the device has been removed.
        ///
        /// Availability: macOS 10.13+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(isRemovable))]
        #[unsafe(method_family = none)]
        fn is_removable(&self) -> bool;

        /// Whether this GPU shares its memory with the rest of the machine (CPU, etc.).
        ///
        /// Some GPU architectures have no dedicated local memory and only use memory shared with the
        /// rest of the machine; this is `true` for those GPUs.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(hasUnifiedMemory))]
        #[unsafe(method_family = none)]
        fn has_unified_memory(&self) -> bool;

        /// An approximation of how much memory, in bytes, this device can use with good performance.
        ///
        /// Keeping the total size of all resources (textures and buffers) and heaps below this
        /// threshold may improve performance; beyond it the device is likely to be overcommitted and
        /// incur a performance penalty.
        ///
        /// Availability: macOS 10.12+, Mac Catalyst 13.0+, iOS 16.0+
        #[unsafe(method(recommendedMaxWorkingSetSize))]
        #[unsafe(method_family = none)]
        fn recommended_max_working_set_size(&self) -> u64;

        /// Where the GPU is located relative to the host computer.
        ///
        /// Indicates whether the GPU is built into the computer, inserted into a slot internal to the
        /// computer, or external to the computer; otherwise [`MTLDeviceLocation::Unspecified`].
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[expect(deprecated, reason = "returns the deprecated MTLDeviceLocation")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(location))]
        #[unsafe(method_family = none)]
        fn location(&self) -> MTLDeviceLocation;

        /// Further specifies the GPU's location: the slot or Thunderbolt port it is attached to.
        ///
        /// For built-in GPUs this is 0 for the low-power device and 1 otherwise. Several GPUs can
        /// share the same location and location number, such as a PCI card with multiple GPUs or an
        /// eGPU daisy-chained off another eGPU.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(locationNumber))]
        #[unsafe(method_family = none)]
        fn location_number(&self) -> usize;

        /// Upper bound of the system RAM to VRAM transfer rate, in bytes per second.
        ///
        /// This is the theoretical maximum derived from the raw data clock rate and may not be
        /// reachable in practice. For built-in GPUs it is 0.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(maxTransferRate))]
        #[unsafe(method_family = none)]
        fn max_transfer_rate(&self) -> u64;

        /// Whether the device supports [`MTLPixelFormat::DEPTH24_UNORM_STENCIL8`].
        ///
        /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
        #[cfg(any(target_os = "macos", target_abi = "macabi"))]
        #[deprecated(note = "never supported on Apple Silicon")]
        #[unsafe(method(isDepth24Stencil8PixelFormatSupported))]
        #[unsafe(method_family = none)]
        fn is_depth24_stencil8_pixel_format_supported(&self) -> bool;

        /// The support tier for read-write texture formats.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(readWriteTextureSupport))]
        #[unsafe(method_family = none)]
        fn read_write_texture_support(&self) -> MTLReadWriteTextureTier;

        /// The support tier for argument buffers.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(argumentBuffersSupport))]
        #[unsafe(method_family = none)]
        fn argument_buffers_support(&self) -> MTLArgumentBuffersTier;

        /// Whether the device supports raster order groups.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(areRasterOrderGroupsSupported))]
        #[unsafe(method_family = none)]
        fn are_raster_order_groups_supported(&self) -> bool;

        /// Whether the device supports filtering 32-bit float textures (R32Float, RG32Float, and
        /// RGBA32Float).
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supports32BitFloatFiltering))]
        #[unsafe(method_family = none)]
        fn supports_32bit_float_filtering(&self) -> bool;

        /// Whether the device supports the additional 32-bit MSAA texture capabilities.
        ///
        /// These are allocating 32-bit integer format textures (R32Uint, R32Sint, RG32Uint, RG32Sint,
        /// RGBA32Uint, and RGBA32Sint) and resolving 32-bit float format textures (R32Float,
        /// RG32Float, and RGBA32Float).
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supports32BitMSAA))]
        #[unsafe(method_family = none)]
        fn supports_32bit_msaa(&self) -> bool;

        /// Whether the device supports the `calculate_clamped_lod` and `calculate_unclamped_lod`
        /// Metal shading language functions.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supportsQueryTextureLOD))]
        #[unsafe(method_family = none)]
        fn supports_query_texture_lod(&self) -> bool;

        /// Whether the device supports compressed BC texture formats.
        ///
        /// Availability: macOS 11.0+, iOS 16.4+
        #[unsafe(method(supportsBCTextureCompression))]
        #[unsafe(method_family = none)]
        fn supports_bc_texture_compression(&self) -> bool;

        /// Whether the device supports pull-model interpolation.
        ///
        /// Pull-model interpolation lets a fragment shader compute multiple interpolations (at
        /// center, at centroid, at offset, at sample) of a fragment input.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(supportsPullModelInterpolation))]
        #[unsafe(method_family = none)]
        fn supports_pull_model_interpolation(&self) -> bool;

        /// Whether the device supports barycentric coordinates.
        ///
        /// Availability: macOS 10.15+, iOS 14.0+; deprecated in macOS 13.0, iOS 16.0; unavailable on tvOS
        #[cfg(not(target_os = "tvos"))]
        #[deprecated(note = "use supports_shader_barycentric_coordinates")]
        #[unsafe(method(areBarycentricCoordsSupported))]
        #[unsafe(method_family = none)]
        fn are_barycentric_coords_supported(&self) -> bool;

        /// Whether the device supports shader barycentric coordinates.
        ///
        /// Availability: macOS 10.15+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supportsShaderBarycentricCoordinates))]
        #[unsafe(method_family = none)]
        fn supports_shader_barycentric_coordinates(&self) -> bool;

        /// The current size, in bytes, of all resources allocated by this device.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(currentAllocatedSize))]
        #[unsafe(method_family = none)]
        fn current_allocated_size(&self) -> usize;

        /// The byte size and alignment of a texture sub-allocated from a heap.
        ///
        /// Use it to help determine the required heap size.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(heapTextureSizeAndAlignWithDescriptor:))]
        #[unsafe(method_family = none)]
        fn heap_texture_size_and_align(
            &self,
            descriptor: &MTLTextureDescriptor,
        ) -> MTLSizeAndAlign;

        /// The byte size and alignment of a buffer sub-allocated from a heap.
        ///
        /// Use it to help determine the required heap size.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(heapBufferSizeAndAlignWithLength:options:))]
        #[unsafe(method_family = none)]
        fn heap_buffer_size_and_align(
            &self,
            length: usize,
            options: MTLResourceOptions,
        ) -> MTLSizeAndAlign;

        /// Creates a depth/stencil test state object, or returns `None` on failure.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(newDepthStencilStateWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_depth_stencil_state_with_descriptor(
            &self,
            descriptor: &MTLDepthStencilDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLDepthStencilState>>>;

        /// Creates a texture that can be shared across process boundaries, or returns `None` on
        /// failure.
        ///
        /// The texture can be shared between processes, but not between different GPUs, by passing
        /// its [`MTLSharedTextureHandle`].
        ///
        /// Availability: macOS 10.14+, iOS 13.0+
        #[unsafe(method(newSharedTextureWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_shared_texture_with_descriptor(
            &self,
            descriptor: &MTLTextureDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// Recreates a shared texture from a texture handle received from another process, or
        /// returns `None` on failure.
        ///
        /// The current process then shares the texture with the other processes and can interact
        /// with it, still within the scope of the same GPUs.
        ///
        /// Availability: macOS 10.14+, iOS 13.0+
        #[unsafe(method(newSharedTextureWithHandle:))]
        #[unsafe(method_family = new)]
        fn new_shared_texture_with_handle(
            &self,
            shared_handle: &MTLSharedTextureHandle,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// Whether the device supports the given GPU family.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(supportsFamily:))]
        #[unsafe(method_family = none)]
        fn supports_family(
            &self,
            family: MTLGPUFamily,
        ) -> bool;

        /// Whether the device supports textures with the given sample count.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(supportsTextureSampleCount:))]
        #[unsafe(method_family = none)]
        fn supports_texture_sample_count(
            &self,
            sample_count: usize,
        ) -> bool;

        /// The minimum alignment required for the offset and bytes per row of a linear texture.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        ///
        /// # Panics
        ///
        /// Metal throws an Objective-C exception for depth, stencil, or compressed pixel formats.
        #[unsafe(method(minimumLinearTextureAlignmentForPixelFormat:))]
        #[unsafe(method_family = none)]
        fn minimum_linear_texture_alignment_for_pixel_format(
            &self,
            format: MTLPixelFormat,
        ) -> usize;

        /// The minimum alignment required for the offset and bytes per row when creating a texture
        /// buffer from a buffer.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(minimumTextureBufferAlignmentForPixelFormat:))]
        #[unsafe(method_family = none)]
        fn minimum_texture_buffer_alignment_for_pixel_format(
            &self,
            format: MTLPixelFormat,
        ) -> usize;

        /// The maximum threadgroup memory available, in bytes.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(maxThreadgroupMemoryLength))]
        #[unsafe(method_family = none)]
        fn max_threadgroup_memory_length(&self) -> usize;

        /// The maximum number of unique argument buffer samplers per app.
        ///
        /// The limit only applies to samplers whose descriptor enables
        /// [`MTLSamplerDescriptor::support_argument_buffers`]. A sampler state is unique if the
        /// configuration of its originating descriptor is unique; for example, two samplers with
        /// equal min filters but different mag filters are unique.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(maxArgumentBufferSamplerCount))]
        #[unsafe(method_family = none)]
        fn max_argument_buffer_sampler_count(&self) -> usize;

        /// Whether the device supports programmable sample positions.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(areProgrammableSamplePositionsSupported))]
        #[unsafe(method_family = none)]
        fn are_programmable_sample_positions_supported(&self) -> bool;

        /// Whether the device supports variable rasterization rates with the given number of layers.
        ///
        /// Returns `true` if the device supports rendering with an [`MTLRasterizationRateMap`] that
        /// has `layer_count` layers.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(supportsRasterizationRateMapWithLayerCount:))]
        #[unsafe(method_family = none)]
        fn supports_rasterization_rate_map_with_layer_count(
            &self,
            layer_count: usize,
        ) -> bool;

        /// Creates a variable rasterization rate map with the given descriptor.
        ///
        /// Returns `None` if the device does not support the combination of parameters in
        /// `descriptor`; this is always the case when
        /// [`supports_rasterization_rate_map_with_layer_count`](MTLDevice::supports_rasterization_rate_map_with_layer_count)
        /// returns `false` for the descriptor's layer count, or when its screen size describes an
        /// empty region.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(newRasterizationRateMapWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_rasterization_rate_map_with_descriptor(
            &self,
            descriptor: &MTLRasterizationRateMapDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLRasterizationRateMap>>>;

        /// Creates an indirect command buffer with the given descriptor and command count, or returns
        /// `None` on failure.
        ///
        /// The descriptor encodes the maximum logical stride of each command, and `max_count` is the
        /// maximum number of commands the buffer can contain. The returned buffer can be safely
        /// executed without first encoding into it, though that is wasteful.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(newIndirectCommandBufferWithDescriptor:maxCommandCount:options:))]
        #[unsafe(method_family = new)]
        fn new_indirect_command_buffer_with_descriptor(
            &self,
            descriptor: &MTLIndirectCommandBufferDescriptor,
            max_count: usize,
            options: MTLResourceOptions,
        ) -> Option<Retained<ProtocolObject<dyn MTLIndirectCommandBuffer>>>;

        /// A unique identifier shared by all devices in the same peer group, for devices that
        /// support peer-to-peer transfers.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(peerGroupID))]
        #[unsafe(method_family = none)]
        fn peer_group_id(&self) -> u64;

        /// The unique index of this device within its peer group, in the range `0..peer_count`.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(peerIndex))]
        #[unsafe(method_family = none)]
        fn peer_index(&self) -> u32;

        /// The total number of devices in the peer group this device belongs to.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(peerCount))]
        #[unsafe(method_family = none)]
        fn peer_count(&self) -> u32;

        /// The tile size of a sparse texture with the given type, pixel format, and sample count.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(sparseTileSizeWithTextureType:pixelFormat:sampleCount:))]
        #[unsafe(method_family = none)]
        fn sparse_tile_size(
            &self,
            texture_type: MTLTextureType,
            pixel_format: MTLPixelFormat,
            sample_count: usize,
        ) -> MTLSize;

        /// The number of bytes required to map one sparse texture tile.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(sparseTileSizeInBytes))]
        #[unsafe(method_family = none)]
        fn sparse_tile_size_in_bytes(&self) -> usize;

        /// The number of bytes required to map one sparse texture tile for the given sparse page size.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(sparseTileSizeInBytesForSparsePageSize:))]
        #[unsafe(method_family = none)]
        fn sparse_tile_size_in_bytes_with_page_size(
            &self,
            sparse_page_size: MTLSparsePageSize,
        ) -> usize;

        /// The tile size of a sparse texture with the given type, pixel format, sample count, and
        /// sparse page size.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(sparseTileSizeWithTextureType:pixelFormat:sampleCount:sparsePageSize:))]
        #[unsafe(method_family = none)]
        fn sparse_tile_size_with_page_size(
            &self,
            texture_type: MTLTextureType,
            pixel_format: MTLPixelFormat,
            sample_count: usize,
            sparse_page_size: MTLSparsePageSize,
        ) -> MTLSize;

        /// The maximum length of a buffer, in bytes.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(maxBufferLength))]
        #[unsafe(method_family = none)]
        fn max_buffer_length(&self) -> usize;

        /// Creates an argument encoder for a buffer binding from shader reflection.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(newArgumentEncoderWithBufferBinding:))]
        #[unsafe(method_family = new)]
        fn new_argument_encoder_with_buffer_binding(
            &self,
            buffer_binding: &ProtocolObject<dyn MTLBufferBinding>,
        ) -> Retained<ProtocolObject<dyn MTLArgumentEncoder>>;

        /// Whether the device supports counter sampling at the given sampling point.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(supportsCounterSampling:))]
        #[unsafe(method_family = none)]
        fn supports_counter_sampling(
            &self,
            sampling_point: MTLCounterSamplingPoint,
        ) -> bool;

        /// Whether the device supports vertex amplification with the given amplification count.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(supportsVertexAmplificationCount:))]
        #[unsafe(method_family = none)]
        fn supports_vertex_amplification_count(
            &self,
            count: usize,
        ) -> bool;

        /// Whether the device supports creating and using dynamic libraries in a compute pipeline.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(supportsDynamicLibraries))]
        #[unsafe(method_family = none)]
        fn supports_dynamic_libraries(&self) -> bool;

        /// Whether the device supports creating and using dynamic libraries in render pipeline stages.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(supportsRenderDynamicLibraries))]
        #[unsafe(method_family = none)]
        fn supports_render_dynamic_libraries(&self) -> bool;

        /// Whether the device supports placement sparse resources.
        ///
        /// Availability: macOS 26.4+, iOS 26.4+
        #[unsafe(method(supportsPlacementSparse))]
        #[unsafe(method_family = none)]
        fn supports_placement_sparse(&self) -> bool;

        /// Whether the device supports ray tracing from compute pipelines.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supportsRaytracing))]
        #[unsafe(method_family = none)]
        fn supports_raytracing(&self) -> bool;

        /// The memory sizes required to build an acceleration structure from the given descriptor.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(accelerationStructureSizesWithDescriptor:))]
        #[unsafe(method_family = none)]
        fn acceleration_structure_sizes_with_descriptor(
            &self,
            descriptor: &MTLAccelerationStructureDescriptor,
        ) -> MTLAccelerationStructureSizes;

        /// Creates an acceleration structure with `size` bytes of storage, or returns `None` on
        /// failure.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(newAccelerationStructureWithSize:))]
        #[unsafe(method_family = new)]
        fn new_acceleration_structure_with_size(
            &self,
            size: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLAccelerationStructure>>>;

        /// Creates an acceleration structure sized for the given descriptor, or returns `None` on
        /// failure.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(newAccelerationStructureWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_acceleration_structure_with_descriptor(
            &self,
            descriptor: &MTLAccelerationStructureDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLAccelerationStructure>>>;

        /// The byte size and alignment of an acceleration structure sub-allocated from a heap.
        ///
        /// Use it to help determine the required heap size.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(heapAccelerationStructureSizeAndAlignWithSize:))]
        #[unsafe(method_family = none)]
        fn heap_acceleration_structure_size_and_align(
            &self,
            size: usize,
        ) -> MTLSizeAndAlign;

        /// The byte size and alignment of an acceleration structure sub-allocated from a heap,
        /// computed from the descriptor.
        ///
        /// Use it to help determine the required heap size.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(heapAccelerationStructureSizeAndAlignWithDescriptor:))]
        #[unsafe(method_family = none)]
        fn heap_acceleration_structure_size_and_align_with_descriptor(
            &self,
            descriptor: &MTLAccelerationStructureDescriptor,
        ) -> MTLSizeAndAlign;

        /// Whether the device supports function pointers from compute pipelines.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supportsFunctionPointers))]
        #[unsafe(method_family = none)]
        fn supports_function_pointers(&self) -> bool;

        /// Whether the device supports function pointers from render pipeline stages.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(supportsFunctionPointersFromRender))]
        #[unsafe(method_family = none)]
        fn supports_function_pointers_from_render(&self) -> bool;

        /// Whether the device supports ray tracing from render pipeline stages.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(supportsRaytracingFromRender))]
        #[unsafe(method_family = none)]
        fn supports_raytracing_from_render(&self) -> bool;

        /// Whether the device supports ray tracing primitive motion blur.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(supportsPrimitiveMotionBlur))]
        #[unsafe(method_family = none)]
        fn supports_primitive_motion_blur(&self) -> bool;

        /// Whether this device may use additional CPU threads, scaled to the host machine, for
        /// compilation tasks. Defaults to `false`.
        ///
        /// [`maximum_concurrent_compilation_task_count`](MTLDevice::maximum_concurrent_compilation_task_count)
        /// reports how many concurrent CPU threads the device currently uses.
        ///
        /// Availability: macOS 13.3+; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[unsafe(method(shouldMaximizeConcurrentCompilation))]
        #[unsafe(method_family = none)]
        fn should_maximize_concurrent_compilation(&self) -> bool;

        /// Sets [`should_maximize_concurrent_compilation`](MTLDevice::should_maximize_concurrent_compilation).
        ///
        /// Availability: macOS 13.3+; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[unsafe(method(setShouldMaximizeConcurrentCompilation:))]
        #[unsafe(method_family = none)]
        fn set_should_maximize_concurrent_compilation(
            &self,
            value: bool,
        );

        /// The maximum number of concurrently executing compilation tasks.
        ///
        /// The value depends on
        /// [`should_maximize_concurrent_compilation`](MTLDevice::should_maximize_concurrent_compilation).
        ///
        /// Availability: macOS 13.3+, iOS 26.0+
        #[unsafe(method(maximumConcurrentCompilationTaskCount))]
        #[unsafe(method_family = none)]
        fn maximum_concurrent_compilation_task_count(&self) -> usize;

        /// Creates a command queue configured by a descriptor, or returns `None` on failure.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(newCommandQueueWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_command_queue_with_descriptor(
            &self,
            descriptor: &MTLCommandQueueDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLCommandQueue>>>;
    }
);

/// [`MTLDevice`] methods implemented with hand-written message sends.
///
/// It holds the methods that convert Foundation types, report errors as [`MetalError`], take
/// closures, or return out-parameters, plus plain message sends for many creation and query
/// methods.
pub trait MTLDeviceExt: MTLDevice + Message {
    /// The full name of the vendor device.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn name(&self) -> String;

    /// The counter sets the device exposes, or `None` if it exposes none.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    fn counter_sets(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLCounterSet>>]>>;

    /// Creates a log state.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the log state.
    fn new_log_state_with_descriptor(
        &self,
        descriptor: &MTLLogStateDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLLogState>>, MetalError>;

    /// Creates a command queue, or returns `None` on failure.
    ///
    /// The queue allows up to 64 non-completed command buffers.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_command_queue(&self) -> Option<Retained<ProtocolObject<dyn MTLCommandQueue>>>;

    /// Creates a command queue with an upper bound on non-completed command buffers, or returns
    /// `None` on failure.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_command_queue_with_max_command_buffer_count(
        &self,
        max_count: usize,
    ) -> Option<Retained<ProtocolObject<dyn MTLCommandQueue>>>;

    /// Creates a heap with the given descriptor, or returns `None` on failure.
    ///
    /// Availability: macOS 10.13+, iOS 10.0+
    fn new_heap_with_descriptor(
        &self,
        descriptor: &MTLHeapDescriptor,
    ) -> Option<Retained<ProtocolObject<dyn MTLHeap>>>;

    /// Creates a buffer by allocating new memory, or returns `None` on failure.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_buffer(
        &self,
        length: usize,
        options: MTLResourceOptions,
    ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

    /// Creates a buffer by allocating new memory and copying `data` into it, or returns `None` on
    /// failure.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_buffer_with_data(
        &self,
        data: &[u8],
        options: MTLResourceOptions,
    ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

    /// Creates a buffer that uses `storage` as its memory without copying it, and frees `storage`
    /// when Metal releases that memory.
    ///
    /// Metal requires the storage to start on a page boundary and its length to be a nonzero
    /// multiple of the page size. The global allocator does not promise page alignment, so allocate
    /// accordingly; on Apple platforms `malloc` page-aligns large allocations.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns [`NoCopyBufferError`] when `storage` is not page-aligned, its length is not a nonzero
    /// multiple of the page size, or Metal fails to create the buffer.
    fn new_buffer_with_bytes_no_copy(
        &self,
        storage: Vec<u8>,
        options: MTLResourceOptions,
    ) -> Result<Retained<ProtocolObject<dyn MTLBuffer>>, NoCopyBufferError>;

    /// Allocates a texture with privately owned storage, or returns `None` on failure.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_texture_with_descriptor(
        &self,
        descriptor: &MTLTextureDescriptor,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

    /// Creates a texture that uses `plane` of `iosurface` as its storage, or returns `None` on
    /// failure.
    ///
    /// Availability: macOS 10.11+, iOS 11.0+
    fn new_texture_with_descriptor_iosurface(
        &self,
        descriptor: &MTLTextureDescriptor,
        iosurface: &IOSurfaceRef,
        plane: usize,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

    /// Creates a sampler, or returns `None` on failure.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_sampler_state_with_descriptor(
        &self,
        descriptor: &MTLSamplerDescriptor,
    ) -> Option<Retained<ProtocolObject<dyn MTLSamplerState>>>;

    /// Returns the default library for the main bundle, or `None` on failure.
    ///
    /// Use [`new_default_library_with_bundle_path`](MTLDeviceExt::new_default_library_with_bundle_path)
    /// to get the error on failure.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_default_library(&self) -> Option<Retained<ProtocolObject<dyn MTLLibrary>>>;

    /// Returns the default library for the bundle at `path`.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// # Errors
    ///
    /// Returns an error if `path` does not identify a bundle, or the error Metal reports when it
    /// cannot load the library.
    fn new_default_library_with_bundle_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>;

    /// Loads a library from a metallib file.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
    ///
    /// # Errors
    ///
    /// Returns an error if `path` is not valid UTF-8, or the error Metal reports when it cannot
    /// load the library.
    #[deprecated(note = "use new_library_with_path")]
    fn new_library_with_file(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>;

    /// Loads a library from the metallib file at `path`.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when it cannot load the library.
    fn new_library_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>;

    /// Loads a library from the contents of a metallib file already loaded into memory.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot open the metallib data.
    fn new_library_with_data(
        &self,
        data: &[u8],
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>;

    /// Compiles a library from source.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_library_with_source(
        &self,
        source: &str,
        options: Option<&MTLCompileOptions>,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>;

    /// Generates a library from the graphs in the descriptor.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot generate the library.
    fn new_library_with_stitched_descriptor(
        &self,
        descriptor: &MTLStitchedLibraryDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError>;

    /// Creates and compiles a render pipeline state synchronously.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_render_pipeline_state_with_descriptor(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError>;

    /// Creates and compiles a compute pipeline state for `function` synchronously.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_compute_pipeline_state_with_function(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError>;

    /// Creates and compiles a compute pipeline state synchronously and returns reflection
    /// information, which is `None` when Metal provides none.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_compute_pipeline_state_with_descriptor_options(
        &self,
        descriptor: &MTLComputePipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLComputePipelineState>>, Option<Retained<MTLComputePipelineReflection>>),
        MetalError,
    >;

    /// Creates a fence, or returns `None` on failure.
    ///
    /// Availability: macOS 10.13+, iOS 10.0+
    fn new_fence(&self) -> Option<Retained<ProtocolObject<dyn MTLFence>>>;

    /// Whether the device supports the given feature set.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+, tvOS 9.0+; deprecated in macOS 13.0, iOS 16.0, tvOS 16.0
    #[cfg(not(target_abi = "macabi"))]
    #[expect(deprecated, reason = "takes the deprecated MTLFeatureSet")]
    #[deprecated(note = "use supports_family")]
    fn supports_feature_set(
        &self,
        feature_set: MTLFeatureSet,
    ) -> bool;

    /// Creates an argument encoder for argument descriptors that it encodes sequentially, or returns
    /// `None` on failure.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    fn new_argument_encoder_with_arguments(
        &self,
        arguments: &[&MTLArgumentDescriptor],
    ) -> Option<Retained<ProtocolObject<dyn MTLArgumentEncoder>>>;

    /// Creates a single-device, non-shareable event, or returns `None` on failure.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    fn new_event(&self) -> Option<Retained<ProtocolObject<dyn MTLEvent>>>;

    /// Creates a shareable multi-device event, or returns `None` on failure.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    fn new_shared_event(&self) -> Option<Retained<ProtocolObject<dyn MTLSharedEvent>>>;

    /// Creates a shareable multi-device event from an existing shared event handle, or returns
    /// `None` on failure.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    fn new_shared_event_with_handle(
        &self,
        handle: &MTLSharedEventHandle,
    ) -> Option<Retained<ProtocolObject<dyn MTLSharedEvent>>>;

    /// Creates a binary archive configured by the descriptor.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the archive.
    fn new_binary_archive_with_descriptor(
        &self,
        descriptor: &MTLBinaryArchiveDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLBinaryArchive>>, MetalError>;

    /// Creates an I/O command queue.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the queue.
    fn new_io_command_queue_with_descriptor(
        &self,
        descriptor: &MTLIOCommandQueueDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOCommandQueue>>, MetalError>;

    /// Creates a dynamic library by compiling the code in `library`.
    ///
    /// `library` must have the [`MTLLibraryType::DYNAMIC`](crate::MTLLibraryType::DYNAMIC) type.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_dynamic_library(
        &self,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<Retained<ProtocolObject<dyn MTLDynamicLibrary>>, MetalError>;

    /// Creates a dynamic library by loading compiled code from the file at `path`.
    ///
    /// If the file contains no compiled code for this device, Metal attempts to compile it as
    /// [`new_dynamic_library`](MTLDeviceExt::new_dynamic_library) does.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when creation fails.
    fn new_dynamic_library_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLDynamicLibrary>>, MetalError>;

    /// Creates a residency set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the residency set.
    fn new_residency_set_with_descriptor(
        &self,
        descriptor: &MTLResidencySetDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLResidencySet>>, MetalError>;

    /// The size and alignment required to hold the data plane of a tensor created with
    /// `descriptor` in a buffer.
    ///
    /// `descriptor` must not configure any auxiliary planes.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn tensor_size_and_align(
        &self,
        descriptor: &MTLTensorDescriptor,
    ) -> MTLSizeAndAlign;

    /// Creates a tensor with the given descriptor.
    ///
    /// Metal validates the constraints documented on [`MTLTensorDescriptor`].
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error describing the validation failure.
    fn new_tensor_with_descriptor(
        &self,
        descriptor: &MTLTensorDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLTensor>>, MetalError>;

    /// Creates a tensor with the given descriptor and per-plane buffer backing storage.
    ///
    /// Metal validates the constraints documented on [`MTLTensorDescriptor`] and
    /// [`MTLTensorBufferAttachments`], and additionally requires every plane that `descriptor`
    /// configures (the data plane and all auxiliary planes) to have an entry in `attachments`.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    ///
    /// # Errors
    ///
    /// Returns the error describing the validation failure.
    fn new_tensor_with_descriptor_attachments(
        &self,
        descriptor: &MTLTensorDescriptor,
        attachments: &MTLTensorBufferAttachments,
    ) -> Result<Retained<ProtocolObject<dyn MTLTensor>>, MetalError>;

    /// Returns the handle for a function that you can add to a function table, or `None` on
    /// failure.
    ///
    /// The Metal compiler must have created `function` with both
    /// [`MTLFunctionOptions::CompileToBinary`](crate::MTLFunctionOptions::CompileToBinary) and
    /// [`MTLFunctionOptions::PipelineIndependent`](crate::MTLFunctionOptions::PipelineIndependent).
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn function_handle_with_function(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

    /// Creates a command allocator, or returns `None` on failure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn new_command_allocator(&self) -> Option<Retained<ProtocolObject<dyn crate::MTL4CommandAllocator>>>;

    /// Creates a command allocator configured by the descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_command_allocator_with_descriptor(
        &self,
        descriptor: &MTL4CommandAllocatorDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn crate::MTL4CommandAllocator>>, MetalError>;

    /// Creates an [`MTL4CommandQueue`](crate::MTL4CommandQueue), or returns `None` on failure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn new_mtl4_command_queue(&self) -> Option<Retained<ProtocolObject<dyn crate::MTL4CommandQueue>>>;

    /// Creates an [`MTL4CommandQueue`](crate::MTL4CommandQueue) configured by the descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_mtl4_command_queue_with_descriptor(
        &self,
        descriptor: &MTL4CommandQueueDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn crate::MTL4CommandQueue>>, MetalError>;

    /// Creates an [`MTL4CommandBuffer`](crate::MTL4CommandBuffer), or returns `None` on failure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn new_mtl4_command_buffer(&self) -> Option<Retained<ProtocolObject<dyn crate::MTL4CommandBuffer>>>;

    /// Creates an argument table configured by the descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_argument_table_with_descriptor(
        &self,
        descriptor: &MTL4ArgumentTableDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTL4ArgumentTable>>, MetalError>;

    /// Creates a texture view pool configured by the resource view pool descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_texture_view_pool_with_descriptor(
        &self,
        descriptor: &MTLResourceViewPoolDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLTextureViewPool>>, MetalError>;

    /// Creates a compiler configured by the descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_compiler_with_descriptor(
        &self,
        descriptor: &MTL4CompilerDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn crate::MTL4Compiler>>, MetalError>;

    /// Creates an archive from the data at `path`.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when creation fails.
    fn new_archive_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTL4Archive>>, MetalError>;

    /// Creates a pipeline data set serializer configured by the descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn new_pipeline_data_set_serializer_with_descriptor(
        &self,
        descriptor: &MTL4PipelineDataSetSerializerDescriptor,
    ) -> Retained<ProtocolObject<dyn MTL4PipelineDataSetSerializer>>;

    /// Creates a placement sparse buffer of `length` bytes, or returns `None` on failure.
    ///
    /// You assign memory to placement sparse buffers with a heap of type
    /// [`MTLHeapType::PLACEMENT`](crate::MTLHeapType::PLACEMENT).
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn new_buffer_with_placement_sparse_page_size(
        &self,
        length: usize,
        options: MTLResourceOptions,
        placement_sparse_page_size: MTLSparsePageSize,
    ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

    /// Creates a counter heap configured by the descriptor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when creation fails.
    fn new_counter_heap_with_descriptor(
        &self,
        descriptor: &MTL4CounterHeapDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTL4CounterHeap>>, MetalError>;

    /// The size, in bytes, of each entry of a counter heap of `counter_heap_type` once resolved
    /// into a usable format.
    ///
    /// To use a counter heap's data, you resolve it on the CPU or GPU timeline. Resolving on the
    /// GPU timeline writes entries of this size into a buffer.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn size_of_counter_heap_entry(
        &self,
        counter_heap_type: MTL4CounterHeapType,
    ) -> usize;

    /// The frequency of the GPU timestamp, in ticks per second.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn query_timestamp_frequency(&self) -> u64;

    /// Returns the handle for a binary function from a pipeline state, or `None` on failure.
    ///
    /// The Metal compiler must have created `function` with
    /// [`MTL4BinaryFunctionOptions::PipelineIndependent`](crate::MTL4BinaryFunctionOptions::PipelineIndependent).
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn function_handle_with_binary_function(
        &self,
        function: &ProtocolObject<dyn MTL4BinaryFunction>,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

    /// Allocates a counter sample buffer.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports on failure, such as when the counters cannot all be
    /// collected simultaneously.
    fn new_counter_sample_buffer_with_descriptor(
        &self,
        descriptor: &MTLCounterSampleBufferDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>, MetalError>;

    /// Samples the CPU and GPU timestamps as closely together as possible and returns them as
    /// `(cpu_timestamp, gpu_timestamp)`.
    ///
    /// Availability: macOS 10.15+, iOS 14.0+
    fn sample_timestamps(&self) -> (MTLTimestamp, MTLTimestamp);

    /// The default sample positions for `sample_count`.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Panics
    ///
    /// Panics if the device does not support `sample_count`, as reported by
    /// [`MTLDevice::supports_texture_sample_count`].
    fn default_sample_positions(
        &self,
        sample_count: usize,
    ) -> Box<[MTLSamplePosition]>;

    /// Converts regions in pixels to regions in sparse tiles using the given alignment mode.
    ///
    /// Get `tile_size` from [`MTLDevice::sparse_tile_size`]. Returns one tile region per pixel
    /// region, or `None` if the device does not implement this optional method.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    fn convert_sparse_pixel_regions_to_tile_regions(
        &self,
        pixel_regions: &[MTLRegion],
        tile_size: MTLSize,
        alignment_mode: MTLSparseTextureRegionAlignmentMode,
    ) -> Option<Box<[MTLRegion]>>;

    /// Converts regions in sparse tiles to regions in pixels.
    ///
    /// Get `tile_size` from [`MTLDevice::sparse_tile_size`]. Returns one pixel region per tile
    /// region, or `None` if the device does not implement this optional method.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    fn convert_sparse_tile_regions_to_pixel_regions(
        &self,
        tile_regions: &[MTLRegion],
        tile_size: MTLSize,
    ) -> Option<Box<[MTLRegion]>>;

    /// Creates a handle to the raw file at `path`.
    ///
    /// I/O command buffer load commands can use the handle to source data for resources.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+; deprecated in macOS 14.0, iOS 17.0
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when creation fails.
    #[deprecated(note = "use new_io_file_handle_with_path")]
    fn new_io_handle_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError>;

    /// Creates a handle to the compressed file at `path`, which was created with an I/O compression
    /// context.
    ///
    /// I/O command buffer load commands can use the handle to source data for resources.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+; deprecated in macOS 14.0, iOS 17.0
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when creation fails.
    #[deprecated(note = "use new_io_file_handle_with_path_compression_method")]
    fn new_io_handle_with_path_compression_method(
        &self,
        path: &Path,
        compression_method: MTLIOCompressionMethod,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError>;

    /// Creates a handle to the raw file at `path`.
    ///
    /// I/O command buffer load commands can use the handle to source data for resources.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when creation fails.
    fn new_io_file_handle_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError>;

    /// Creates a handle to the compressed file at `path`, which was created with an I/O compression
    /// context.
    ///
    /// I/O command buffer load commands can use the handle to source data for resources.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports
    /// when creation fails.
    fn new_io_file_handle_with_path_compression_method(
        &self,
        path: &Path,
        compression_method: MTLIOCompressionMethod,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError>;

    /// Creates and compiles a render pipeline state synchronously and returns reflection
    /// information, which is `None` when Metal provides none.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_render_pipeline_state_with_descriptor_options(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Option<Retained<MTLRenderPipelineReflection>>),
        MetalError,
    >;

    /// Creates and compiles a render pipeline state from a mesh render pipeline descriptor
    /// synchronously and returns reflection information, which is `None` when Metal provides none.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_render_pipeline_state_with_mesh_descriptor_options(
        &self,
        descriptor: &MTLMeshRenderPipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Option<Retained<MTLRenderPipelineReflection>>),
        MetalError,
    >;

    /// Creates and compiles a compute pipeline state for `function` synchronously and returns
    /// reflection information, which is `None` when Metal provides none.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_compute_pipeline_state_with_function_options(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLComputePipelineState>>, Option<Retained<MTLComputePipelineReflection>>),
        MetalError,
    >;

    /// Creates and compiles a render pipeline state from a tile render pipeline descriptor
    /// synchronously and returns reflection information, which is `None` when Metal provides none.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when compilation fails.
    fn new_render_pipeline_state_with_tile_descriptor_options(
        &self,
        descriptor: &MTLTileRenderPipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Option<Retained<MTLRenderPipelineReflection>>),
        MetalError,
    >;

    /// Creates and compiles a render pipeline state asynchronously.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_render_pipeline_state_with_descriptor_completion_handler(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        completion_handler: MTLNewRenderPipelineStateCompletionHandler,
    );

    /// Creates and compiles a render pipeline state asynchronously and delivers reflection
    /// information.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_render_pipeline_state_with_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    );

    /// Creates and compiles a render pipeline state from a tile render pipeline descriptor
    /// asynchronously.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    fn new_render_pipeline_state_with_tile_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLTileRenderPipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    );

    /// Creates and compiles a render pipeline state from a mesh render pipeline descriptor
    /// asynchronously.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    fn new_render_pipeline_state_with_mesh_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLMeshRenderPipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    );

    /// Compiles a library from source asynchronously.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_library_with_source_completion_handler(
        &self,
        source: &str,
        options: Option<&MTLCompileOptions>,
        completion_handler: MTLNewLibraryCompletionHandler,
    );

    /// Generates a library from the graphs in the descriptor asynchronously.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    fn new_library_with_stitched_descriptor_completion_handler(
        &self,
        descriptor: &MTLStitchedLibraryDescriptor,
        completion_handler: MTLNewLibraryCompletionHandler,
    );

    /// Creates and compiles a compute pipeline state for `function` asynchronously.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_compute_pipeline_state_with_function_completion_handler(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
        completion_handler: MTLNewComputePipelineStateCompletionHandler,
    );

    /// Creates and compiles a compute pipeline state for `function` asynchronously and delivers
    /// reflection information.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn new_compute_pipeline_state_with_function_options_completion_handler(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
        options: MTLPipelineOption,
        completion_handler: MTLNewComputePipelineStateWithReflectionCompletionHandler,
    );

    /// Creates and compiles a compute pipeline state asynchronously and delivers reflection
    /// information.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    fn new_compute_pipeline_state_with_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLComputePipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewComputePipelineStateWithReflectionCompletionHandler,
    );
}

impl MTLDeviceExt for ProtocolObject<dyn MTLDevice> {
    fn name(&self) -> String {
        let ns: Retained<NSString> = unsafe { msg_send![self, name] };
        ns.to_string()
    }

    fn counter_sets(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLCounterSet>>]>> {
        let array: Option<Retained<NSArray<ProtocolObject<dyn MTLCounterSet>>>> =
            unsafe { msg_send![self, counterSets] };
        array.map(|a| a.to_vec().into_boxed_slice())
    }

    fn new_log_state_with_descriptor(
        &self,
        descriptor: &MTLLogStateDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLLogState>>, MetalError> {
        unsafe { msg_send![self, newLogStateWithDescriptor: descriptor, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_command_queue(&self) -> Option<Retained<ProtocolObject<dyn MTLCommandQueue>>> {
        unsafe { msg_send![self, newCommandQueue] }
    }

    fn new_command_queue_with_max_command_buffer_count(
        &self,
        max_count: usize,
    ) -> Option<Retained<ProtocolObject<dyn MTLCommandQueue>>> {
        unsafe { msg_send![self, newCommandQueueWithMaxCommandBufferCount: max_count] }
    }

    fn new_heap_with_descriptor(
        &self,
        descriptor: &MTLHeapDescriptor,
    ) -> Option<Retained<ProtocolObject<dyn MTLHeap>>> {
        unsafe { msg_send![self, newHeapWithDescriptor: descriptor] }
    }

    fn new_buffer(
        &self,
        length: usize,
        options: MTLResourceOptions,
    ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>> {
        unsafe { msg_send![self, newBufferWithLength: length, options: options] }
    }

    fn new_buffer_with_data(
        &self,
        data: &[u8],
        options: MTLResourceOptions,
    ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>> {
        unsafe {
            msg_send![
                self,
                newBufferWithBytes: data.as_ptr() as *const c_void,
                length: data.len(),
                options: options
            ]
        }
    }

    fn new_buffer_with_bytes_no_copy(
        &self,
        mut storage: Vec<u8>,
        options: MTLResourceOptions,
    ) -> Result<Retained<ProtocolObject<dyn MTLBuffer>>, NoCopyBufferError> {
        let page_size = NSPageSize();
        let address = storage.as_mut_ptr();
        let length = storage.len();
        if !address.addr().is_multiple_of(page_size) {
            return Err(NoCopyBufferError::Misaligned {
                address: address.addr(),
                page_size,
            });
        }
        if length == 0 || !length.is_multiple_of(page_size) {
            return Err(NoCopyBufferError::InvalidLength {
                length,
                page_size,
            });
        }
        // Moving the `Vec` leaves its heap allocation in place. Metal holds the block until it no
        // longer uses the memory, and dropping the block frees `storage` even if it never runs.
        let storage = Cell::new(Some(storage));
        let deallocator = RcBlock::new(move |_: *mut c_void, _: usize| drop(storage.take()));
        let deallocator: &Block<dyn Fn(*mut c_void, usize)> = &deallocator;
        let buffer: Option<Retained<ProtocolObject<dyn MTLBuffer>>> = unsafe {
            msg_send![
                self,
                newBufferWithBytesNoCopy: address.cast::<c_void>(),
                length: length,
                options: options,
                deallocator: deallocator
            ]
        };
        buffer.ok_or(NoCopyBufferError::CreationFailed)
    }

    fn new_texture_with_descriptor(
        &self,
        descriptor: &MTLTextureDescriptor,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
        unsafe { msg_send![self, newTextureWithDescriptor: descriptor] }
    }

    fn new_texture_with_descriptor_iosurface(
        &self,
        descriptor: &MTLTextureDescriptor,
        iosurface: &IOSurfaceRef,
        plane: usize,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
        unsafe { msg_send![self, newTextureWithDescriptor: descriptor, iosurface: iosurface, plane: plane] }
    }

    fn new_sampler_state_with_descriptor(
        &self,
        descriptor: &MTLSamplerDescriptor,
    ) -> Option<Retained<ProtocolObject<dyn MTLSamplerState>>> {
        unsafe { msg_send![self, newSamplerStateWithDescriptor: descriptor] }
    }

    fn new_default_library(&self) -> Option<Retained<ProtocolObject<dyn MTLLibrary>>> {
        unsafe { msg_send![self, newDefaultLibrary] }
    }

    fn new_default_library_with_bundle_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError> {
        let url = file_url(path, "newDefaultLibraryWithBundle:error:")?;
        let bundle = NSBundle::bundleWithURL(&url).ok_or_else(|| {
            MetalError::invalid_input("newDefaultLibraryWithBundle:error:", "path does not identify a bundle")
        })?;
        unsafe { msg_send![self, newDefaultLibraryWithBundle: &*bundle, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_library_with_file(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError> {
        let path = path
            .to_str()
            .ok_or_else(|| MetalError::invalid_input("newLibraryWithFile:error:", "path is not valid UTF-8"))?;
        let path = NSString::from_str(path);
        unsafe { msg_send![self, newLibraryWithFile: &*path, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_library_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError> {
        let url = file_url(path, "newLibraryWithURL:error:")?;
        unsafe { msg_send![self, newLibraryWithURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_library_with_data(
        &self,
        data: &[u8],
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError> {
        let dispatch_data = DispatchData::from_bytes(data);
        unsafe { msg_send![self, newLibraryWithData: &*dispatch_data, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_library_with_source(
        &self,
        source: &str,
        options: Option<&MTLCompileOptions>,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError> {
        let source = NSString::from_str(source);
        unsafe { msg_send![self, newLibraryWithSource: &*source, options: options, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_library_with_stitched_descriptor(
        &self,
        descriptor: &MTLStitchedLibraryDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, MetalError> {
        unsafe { msg_send![self, newLibraryWithStitchedDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_render_pipeline_state_with_descriptor(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError> {
        unsafe { msg_send![self, newRenderPipelineStateWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_compute_pipeline_state_with_function(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError> {
        unsafe { msg_send![self, newComputePipelineStateWithFunction: function, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_compute_pipeline_state_with_descriptor_options(
        &self,
        descriptor: &MTLComputePipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLComputePipelineState>>, Option<Retained<MTLComputePipelineReflection>>),
        MetalError,
    > {
        let mut reflection: *mut MTLComputePipelineReflection = std::ptr::null_mut();
        let mut error: *mut NSError = std::ptr::null_mut();
        let result: Option<Retained<ProtocolObject<dyn MTLComputePipelineState>>> = unsafe {
            msg_send![
                self,
                newComputePipelineStateWithDescriptor: descriptor,
                options: options,
                reflection: &mut reflection,
                error: &mut error
            ]
        };
        let pipeline = unsafe {
            MetalError::result_from_nullable(
                result,
                error,
                "newComputePipelineStateWithDescriptor:options:reflection:error:",
            )?
        };
        Ok((pipeline, unsafe { Retained::retain(reflection) }))
    }

    fn new_fence(&self) -> Option<Retained<ProtocolObject<dyn MTLFence>>> {
        unsafe { msg_send![self, newFence] }
    }

    #[cfg(not(target_abi = "macabi"))]
    #[expect(deprecated, reason = "takes the deprecated MTLFeatureSet")]
    fn supports_feature_set(
        &self,
        feature_set: MTLFeatureSet,
    ) -> bool {
        unsafe { msg_send![self, supportsFeatureSet: feature_set] }
    }

    fn new_argument_encoder_with_arguments(
        &self,
        arguments: &[&MTLArgumentDescriptor],
    ) -> Option<Retained<ProtocolObject<dyn MTLArgumentEncoder>>> {
        let arguments = NSArray::from_slice(arguments);
        unsafe { msg_send![self, newArgumentEncoderWithArguments: &*arguments] }
    }

    fn new_event(&self) -> Option<Retained<ProtocolObject<dyn MTLEvent>>> {
        unsafe { msg_send![self, newEvent] }
    }

    fn new_shared_event(&self) -> Option<Retained<ProtocolObject<dyn MTLSharedEvent>>> {
        unsafe { msg_send![self, newSharedEvent] }
    }

    fn new_shared_event_with_handle(
        &self,
        handle: &MTLSharedEventHandle,
    ) -> Option<Retained<ProtocolObject<dyn MTLSharedEvent>>> {
        unsafe { msg_send![self, newSharedEventWithHandle: handle] }
    }

    fn new_binary_archive_with_descriptor(
        &self,
        descriptor: &MTLBinaryArchiveDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLBinaryArchive>>, MetalError> {
        unsafe { msg_send![self, newBinaryArchiveWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_io_command_queue_with_descriptor(
        &self,
        descriptor: &MTLIOCommandQueueDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOCommandQueue>>, MetalError> {
        unsafe { msg_send![self, newIOCommandQueueWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_dynamic_library(
        &self,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<Retained<ProtocolObject<dyn MTLDynamicLibrary>>, MetalError> {
        unsafe { msg_send![self, newDynamicLibrary: library, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_dynamic_library_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLDynamicLibrary>>, MetalError> {
        let url = file_url(path, "newDynamicLibraryWithURL:error:")?;
        unsafe { msg_send![self, newDynamicLibraryWithURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_residency_set_with_descriptor(
        &self,
        descriptor: &MTLResidencySetDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLResidencySet>>, MetalError> {
        unsafe { msg_send![self, newResidencySetWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn tensor_size_and_align(
        &self,
        descriptor: &MTLTensorDescriptor,
    ) -> MTLSizeAndAlign {
        unsafe { msg_send![self, tensorSizeAndAlignWithDescriptor: descriptor] }
    }

    fn new_tensor_with_descriptor(
        &self,
        descriptor: &MTLTensorDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLTensor>>, MetalError> {
        unsafe { msg_send![self, newTensorWithDescriptor: descriptor, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_tensor_with_descriptor_attachments(
        &self,
        descriptor: &MTLTensorDescriptor,
        attachments: &MTLTensorBufferAttachments,
    ) -> Result<Retained<ProtocolObject<dyn MTLTensor>>, MetalError> {
        unsafe { msg_send![self, newTensorWithDescriptor: descriptor, attachments: attachments, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn function_handle_with_function(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>> {
        unsafe { msg_send![self, functionHandleWithFunction: function] }
    }

    fn new_command_allocator(&self) -> Option<Retained<ProtocolObject<dyn crate::MTL4CommandAllocator>>> {
        unsafe { msg_send![self, newCommandAllocator] }
    }

    fn new_command_allocator_with_descriptor(
        &self,
        descriptor: &MTL4CommandAllocatorDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn crate::MTL4CommandAllocator>>, MetalError> {
        unsafe { msg_send![self, newCommandAllocatorWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_mtl4_command_queue(&self) -> Option<Retained<ProtocolObject<dyn crate::MTL4CommandQueue>>> {
        unsafe { msg_send![self, newMTL4CommandQueue] }
    }

    fn new_mtl4_command_queue_with_descriptor(
        &self,
        descriptor: &MTL4CommandQueueDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn crate::MTL4CommandQueue>>, MetalError> {
        unsafe { msg_send![self, newMTL4CommandQueueWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_mtl4_command_buffer(&self) -> Option<Retained<ProtocolObject<dyn crate::MTL4CommandBuffer>>> {
        unsafe { msg_send![self, newCommandBuffer] }
    }

    fn new_argument_table_with_descriptor(
        &self,
        descriptor: &MTL4ArgumentTableDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTL4ArgumentTable>>, MetalError> {
        let table: Retained<ProtocolObject<dyn MTL4ArgumentTable>> =
            unsafe { msg_send![self, newArgumentTableWithDescriptor: descriptor, error: _] }
                .map_err(MetalError::from_nserror)?;
        retain_associated(&*table, &ARGUMENT_TABLE_DESCRIPTOR_KEY, Some(&*descriptor.copy()));
        Ok(table)
    }

    fn new_texture_view_pool_with_descriptor(
        &self,
        descriptor: &MTLResourceViewPoolDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLTextureViewPool>>, MetalError> {
        unsafe { msg_send![self, newTextureViewPoolWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_compiler_with_descriptor(
        &self,
        descriptor: &MTL4CompilerDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn crate::MTL4Compiler>>, MetalError> {
        unsafe { msg_send![self, newCompilerWithDescriptor: descriptor, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_archive_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTL4Archive>>, MetalError> {
        let url = file_url(path, "newArchiveWithURL:error:")?;
        unsafe { msg_send![self, newArchiveWithURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_pipeline_data_set_serializer_with_descriptor(
        &self,
        descriptor: &MTL4PipelineDataSetSerializerDescriptor,
    ) -> Retained<ProtocolObject<dyn MTL4PipelineDataSetSerializer>> {
        unsafe { msg_send![self, newPipelineDataSetSerializerWithDescriptor: descriptor] }
    }

    fn new_buffer_with_placement_sparse_page_size(
        &self,
        length: usize,
        options: MTLResourceOptions,
        placement_sparse_page_size: MTLSparsePageSize,
    ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>> {
        unsafe {
            msg_send![
                self,
                newBufferWithLength: length,
                options: options,
                placementSparsePageSize: placement_sparse_page_size
            ]
        }
    }

    fn new_counter_heap_with_descriptor(
        &self,
        descriptor: &MTL4CounterHeapDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTL4CounterHeap>>, MetalError> {
        unsafe { msg_send![self, newCounterHeapWithDescriptor: descriptor, error: _] }.map_err(MetalError::from_nserror)
    }

    fn size_of_counter_heap_entry(
        &self,
        counter_heap_type: MTL4CounterHeapType,
    ) -> usize {
        unsafe { msg_send![self, sizeOfCounterHeapEntry: counter_heap_type] }
    }

    fn query_timestamp_frequency(&self) -> u64 {
        unsafe { msg_send![self, queryTimestampFrequency] }
    }

    fn function_handle_with_binary_function(
        &self,
        function: &ProtocolObject<dyn MTL4BinaryFunction>,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>> {
        unsafe { msg_send![self, functionHandleWithBinaryFunction: function] }
    }

    fn new_counter_sample_buffer_with_descriptor(
        &self,
        descriptor: &MTLCounterSampleBufferDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>, MetalError> {
        unsafe { msg_send![self, newCounterSampleBufferWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn sample_timestamps(&self) -> (MTLTimestamp, MTLTimestamp) {
        let mut cpu_timestamp: MTLTimestamp = 0;
        let mut gpu_timestamp: MTLTimestamp = 0;
        unsafe {
            let _: () = msg_send![
                self,
                sampleTimestamps: &mut cpu_timestamp,
                gpuTimestamp: &mut gpu_timestamp
            ];
        }
        (cpu_timestamp, gpu_timestamp)
    }

    fn default_sample_positions(
        &self,
        sample_count: usize,
    ) -> Box<[MTLSamplePosition]> {
        assert!(self.supports_texture_sample_count(sample_count), "unsupported sample count {sample_count}");
        let mut positions = vec![MTLSamplePosition::new(0.0, 0.0); sample_count].into_boxed_slice();
        unsafe {
            let _: () = msg_send![
                self,
                getDefaultSamplePositions: positions.as_mut_ptr(),
                count: sample_count
            ];
        }
        positions
    }

    fn convert_sparse_pixel_regions_to_tile_regions(
        &self,
        pixel_regions: &[MTLRegion],
        tile_size: MTLSize,
        alignment_mode: MTLSparseTextureRegionAlignmentMode,
    ) -> Option<Box<[MTLRegion]>> {
        if !self
            .respondsToSelector(sel!(convertSparsePixelRegions:toTileRegions:withTileSize:alignmentMode:numRegions:))
        {
            return None;
        }
        let mut tile_regions = vec![MTLRegion::new_1d(0, 0); pixel_regions.len()].into_boxed_slice();
        unsafe {
            let _: () = msg_send![
                self,
                convertSparsePixelRegions: pixel_regions.as_ptr(),
                toTileRegions: tile_regions.as_mut_ptr(),
                withTileSize: tile_size,
                alignmentMode: alignment_mode,
                numRegions: pixel_regions.len()
            ];
        }
        Some(tile_regions)
    }

    fn convert_sparse_tile_regions_to_pixel_regions(
        &self,
        tile_regions: &[MTLRegion],
        tile_size: MTLSize,
    ) -> Option<Box<[MTLRegion]>> {
        if !self.respondsToSelector(sel!(convertSparseTileRegions:toPixelRegions:withTileSize:numRegions:)) {
            return None;
        }
        let mut pixel_regions = vec![MTLRegion::new_1d(0, 0); tile_regions.len()].into_boxed_slice();
        unsafe {
            let _: () = msg_send![
                self,
                convertSparseTileRegions: tile_regions.as_ptr(),
                toPixelRegions: pixel_regions.as_mut_ptr(),
                withTileSize: tile_size,
                numRegions: tile_regions.len()
            ];
        }
        Some(pixel_regions)
    }

    fn new_io_handle_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError> {
        let url = file_url(path, "newIOHandleWithURL:error:")?;
        unsafe { msg_send![self, newIOHandleWithURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_io_handle_with_path_compression_method(
        &self,
        path: &Path,
        compression_method: MTLIOCompressionMethod,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError> {
        let url = file_url(path, "newIOHandleWithURL:compressionMethod:error:")?;
        unsafe { msg_send![self, newIOHandleWithURL: &*url, compressionMethod: compression_method, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_io_file_handle_with_path(
        &self,
        path: &Path,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError> {
        let url = file_url(path, "newIOFileHandleWithURL:error:")?;
        unsafe { msg_send![self, newIOFileHandleWithURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    fn new_io_file_handle_with_path_compression_method(
        &self,
        path: &Path,
        compression_method: MTLIOCompressionMethod,
    ) -> Result<Retained<ProtocolObject<dyn MTLIOFileHandle>>, MetalError> {
        let url = file_url(path, "newIOFileHandleWithURL:compressionMethod:error:")?;
        unsafe {
            msg_send![
                self,
                newIOFileHandleWithURL: &*url,
                compressionMethod: compression_method,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }

    fn new_render_pipeline_state_with_descriptor_options(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Option<Retained<MTLRenderPipelineReflection>>),
        MetalError,
    > {
        let mut reflection: *mut MTLRenderPipelineReflection = std::ptr::null_mut();
        let mut error: *mut NSError = std::ptr::null_mut();
        let result: Option<Retained<ProtocolObject<dyn MTLRenderPipelineState>>> = unsafe {
            msg_send![
                self,
                newRenderPipelineStateWithDescriptor: descriptor,
                options: options,
                reflection: &mut reflection,
                error: &mut error
            ]
        };
        let pipeline = unsafe {
            MetalError::result_from_nullable(
                result,
                error,
                "newRenderPipelineStateWithDescriptor:options:reflection:error:",
            )?
        };
        Ok((pipeline, unsafe { Retained::retain(reflection) }))
    }

    fn new_render_pipeline_state_with_mesh_descriptor_options(
        &self,
        descriptor: &MTLMeshRenderPipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Option<Retained<MTLRenderPipelineReflection>>),
        MetalError,
    > {
        let mut reflection: *mut MTLRenderPipelineReflection = std::ptr::null_mut();
        let mut error: *mut NSError = std::ptr::null_mut();
        let result: Option<Retained<ProtocolObject<dyn MTLRenderPipelineState>>> = unsafe {
            msg_send![
                self,
                newRenderPipelineStateWithMeshDescriptor: descriptor,
                options: options,
                reflection: &mut reflection,
                error: &mut error
            ]
        };
        let pipeline = unsafe {
            MetalError::result_from_nullable(
                result,
                error,
                "newRenderPipelineStateWithMeshDescriptor:options:reflection:error:",
            )?
        };
        Ok((pipeline, unsafe { Retained::retain(reflection) }))
    }

    fn new_compute_pipeline_state_with_function_options(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLComputePipelineState>>, Option<Retained<MTLComputePipelineReflection>>),
        MetalError,
    > {
        let mut reflection: *mut MTLComputePipelineReflection = std::ptr::null_mut();
        let mut error: *mut NSError = std::ptr::null_mut();
        let result: Option<Retained<ProtocolObject<dyn MTLComputePipelineState>>> = unsafe {
            msg_send![
                self,
                newComputePipelineStateWithFunction: function,
                options: options,
                reflection: &mut reflection,
                error: &mut error
            ]
        };
        let pipeline = unsafe {
            MetalError::result_from_nullable(
                result,
                error,
                "newComputePipelineStateWithFunction:options:reflection:error:",
            )?
        };
        Ok((pipeline, unsafe { Retained::retain(reflection) }))
    }

    fn new_render_pipeline_state_with_tile_descriptor_options(
        &self,
        descriptor: &MTLTileRenderPipelineDescriptor,
        options: MTLPipelineOption,
    ) -> Result<
        (Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Option<Retained<MTLRenderPipelineReflection>>),
        MetalError,
    > {
        let mut reflection: *mut MTLRenderPipelineReflection = std::ptr::null_mut();
        let mut error: *mut NSError = std::ptr::null_mut();
        let result: Option<Retained<ProtocolObject<dyn MTLRenderPipelineState>>> = unsafe {
            msg_send![
                self,
                newRenderPipelineStateWithTileDescriptor: descriptor,
                options: options,
                reflection: &mut reflection,
                error: &mut error
            ]
        };
        let pipeline = unsafe {
            MetalError::result_from_nullable(
                result,
                error,
                "newRenderPipelineStateWithTileDescriptor:options:reflection:error:",
            )?
        };
        Ok((pipeline, unsafe { Retained::retain(reflection) }))
    }

    fn new_render_pipeline_state_with_descriptor_completion_handler(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        completion_handler: MTLNewRenderPipelineStateCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newRenderPipelineStateWithDescriptor: descriptor,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_render_pipeline_state_with_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newRenderPipelineStateWithDescriptor: descriptor,
                options: options,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_render_pipeline_state_with_tile_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLTileRenderPipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newRenderPipelineStateWithTileDescriptor: descriptor,
                options: options,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_render_pipeline_state_with_mesh_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLMeshRenderPipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewRenderPipelineStateWithReflectionCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newRenderPipelineStateWithMeshDescriptor: descriptor,
                options: options,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_library_with_source_completion_handler(
        &self,
        source: &str,
        options: Option<&MTLCompileOptions>,
        completion_handler: MTLNewLibraryCompletionHandler,
    ) {
        let source = NSString::from_str(source);
        unsafe {
            let _: () = msg_send![
                self,
                newLibraryWithSource: &*source,
                options: options,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_library_with_stitched_descriptor_completion_handler(
        &self,
        descriptor: &MTLStitchedLibraryDescriptor,
        completion_handler: MTLNewLibraryCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newLibraryWithStitchedDescriptor: descriptor,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_compute_pipeline_state_with_function_completion_handler(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
        completion_handler: MTLNewComputePipelineStateCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newComputePipelineStateWithFunction: function,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_compute_pipeline_state_with_function_options_completion_handler(
        &self,
        function: &ProtocolObject<dyn MTLFunction>,
        options: MTLPipelineOption,
        completion_handler: MTLNewComputePipelineStateWithReflectionCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newComputePipelineStateWithFunction: function,
                options: options,
                completionHandler: completion_handler.as_block()
            ];
        }
    }

    fn new_compute_pipeline_state_with_descriptor_options_completion_handler(
        &self,
        descriptor: &MTLComputePipelineDescriptor,
        options: MTLPipelineOption,
        completion_handler: MTLNewComputePipelineStateWithReflectionCompletionHandler,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                newComputePipelineStateWithDescriptor: descriptor,
                options: options,
                completionHandler: completion_handler.as_block()
            ];
        }
    }
}

impl dyn MTLDevice {
    /// Returns all Metal devices in the system, or `None` when the running OS predates
    /// `MTLCopyAllDevices`.
    ///
    /// On macOS and Mac Catalyst this does not make the system switch devices, leaving the choice
    /// of GPU to the application. On iOS, tvOS, and visionOS the result contains the device that
    /// `system_default` would return, or is empty if that would fail.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 18.0+
    ///
    /// # Panics
    ///
    /// Panics if Metal violates its documented non-null return contract.
    pub fn all() -> Option<Box<[Retained<ProtocolObject<dyn MTLDevice>>]>> {
        let copy_all_devices = unsafe {
            weak_symbol::<unsafe extern "C" fn() -> *mut NSArray<ProtocolObject<dyn MTLDevice>>>(c"MTLCopyAllDevices")
        }?;
        let devices =
            unsafe { Retained::from_raw(copy_all_devices()).expect("MTLCopyAllDevices returned a null array") };
        Some(devices.to_vec().into_boxed_slice())
    }

    /// Returns the preferred system default Metal device, or `None` if there is none.
    ///
    /// On Macs that support automatic graphics switching, this makes the system switch to the
    /// high-power GPU. On other systems with more than one GPU, it returns the GPU associated with
    /// the main display.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    #[inline]
    pub fn system_default() -> Option<Retained<ProtocolObject<dyn MTLDevice>>> {
        unsafe extern "C" {
            fn MTLCreateSystemDefaultDevice() -> *mut ProtocolObject<dyn MTLDevice>;
        }
        let ret = unsafe { MTLCreateSystemDefaultDevice() };
        unsafe { Retained::from_raw(ret) }
    }
}
