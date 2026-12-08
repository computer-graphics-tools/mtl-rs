//! Every `Ext` trait plus commonly used protocols and types, for `use metal::prelude::*`.

pub use objc2::{rc::Retained, runtime::ProtocolObject};

#[cfg(not(target_abi = "macabi"))]
#[expect(deprecated, reason = "re-exports the deprecated MTLFeatureSet")]
pub use crate::MTLFeatureSet;
pub use crate::{
    MTL4ArchiveExt, MTL4ArgumentTableExt, MTL4BinaryFunctionExt, MTL4CommandAllocatorExt, MTL4CommandBufferExt,
    MTL4CommandEncoderExt, MTL4CommandQueue, MTL4CommandQueueExt, MTL4CommitFeedbackExt, MTL4CompilerExt,
    MTL4ComputeCommandEncoderExt, MTL4CopySparseBufferMappingOperation, MTL4CopySparseTextureMappingOperation,
    MTL4CounterHeapExt, MTL4MachineLearningPipelineStateExt, MTL4PipelineDataSetSerializerExt,
    MTL4RenderCommandEncoderExt, MTL4UpdateSparseBufferMappingOperation, MTL4UpdateSparseTextureMappingOperation,
    MTLAccelerationStructureCommandEncoderExt, MTLArgumentEncoderExt, MTLBinaryArchiveExt, MTLBindingExt,
    MTLBlitCommandEncoder, MTLBlitCommandEncoderExt, MTLBuffer, MTLBufferExt, MTLCaptureDescriptor,
    MTLCaptureDestination, MTLCaptureManager, MTLCaptureScopeExt, MTLCommandBuffer, MTLCommandBufferEncoderInfoExt,
    MTLCommandBufferExt, MTLCommandBufferHandler, MTLCommandBufferStatus, MTLCommandEncoder, MTLCommandEncoderExt,
    MTLCommandQueue, MTLCommandQueueExt, MTLCompareFunction, MTLComputeCommandEncoder, MTLComputeCommandEncoderExt,
    MTLComputePipelineDescriptor, MTLComputePipelineState, MTLComputePipelineStateExt, MTLCounterExt,
    MTLCounterSampleBufferExt, MTLCounterSetExt, MTLDataType, MTLDepthStencilDescriptor, MTLDepthStencilStateExt,
    MTLDevice, MTLDeviceExt, MTLDrawableExt, MTLDynamicLibraryExt, MTLEvent, MTLEventExt, MTLFenceExt, MTLFunction,
    MTLFunctionConstantValues, MTLFunctionExt, MTLFunctionHandleExt, MTLFunctionLogDebugLocationExt, MTLFunctionLogExt,
    MTLGPUFamily, MTLHeap, MTLHeapDescriptor, MTLHeapExt, MTLHeapType, MTLIOCommandBufferExt, MTLIOCommandQueueExt,
    MTLIOFileHandleExt, MTLIndirectCommandBufferExt, MTLIntersectionFunctionTableExt, MTLLibrary, MTLLibraryExt,
    MTLLogContainerExt, MTLLogStateExt, MTLPipelineOption, MTLPixelFormat, MTLRasterizationRateMapExt,
    MTLReadWriteTextureTier, MTLRenderCommandEncoder, MTLRenderCommandEncoderExt, MTLRenderPassDescriptor,
    MTLRenderPipelineDescriptor, MTLRenderPipelineState, MTLRenderPipelineStateExt, MTLResidencySetExt, MTLResource,
    MTLResourceExt, MTLResourceOptions, MTLResourceStateCommandEncoder, MTLResourceStateCommandEncoderExt,
    MTLResourceViewPoolExt, MTLSamplerDescriptor, MTLSamplerStateExt, MTLSharedEventExt, MTLSize, MTLSparsePageSize,
    MTLSparseTextureMappingMode, MTLStorageMode, MTLTensorBindingExt, MTLTensorExt, MTLTexture, MTLTextureDescriptor,
    MTLTextureExt, MTLTextureUsage, MTLVertexDescriptor, MTLVisibleFunctionTableExt, MetalError,
};
