use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;

use crate::{
    MTL4BinaryFunction, MTL4PipelineDescriptor, MTL4RenderPipelineBinaryFunctionsDescriptor, MTLAllocation, MTLDevice,
    MTLFunction, MTLFunctionHandle, MTLIntersectionFunctionTable, MTLIntersectionFunctionTableDescriptor,
    MTLRenderPipelineFunctionsDescriptor, MTLRenderPipelineReflection, MTLRenderStages, MTLResourceID,
    MTLShaderValidation, MTLSize, MTLVisibleFunctionTable, MTLVisibleFunctionTableDescriptor, MetalError,
    MetalErrorBridge,
};

extern_protocol!(
    /// A handle to compiled code for a render pipeline.
    ///
    /// A render pipeline state can only be used with the device that created it.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpipelinestate?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLRenderPipelineState` protocol.
    #[expect(
        clippy::missing_safety_doc,
        reason = "extern_protocol does not attach this safety section to its generated unsafe trait"
    )]
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlrenderpipelinestate):
    ///
    /// > `protocol MTLRenderPipelineState : MTLAllocation, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLRenderPipelineState: MTLAllocation + Send + Sync {
        /// The device that created this pipeline state.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The render pipeline's reflection information, if available.
        ///
        /// The value is `None` by default to reduce memory use. Metal only creates reflection information when
        /// an [`MTL4Compiler`](crate::MTL4Compiler) builds the pipeline with shader reflection enabled in its pipeline options; it is
        /// always `None` for pipelines created from an [`MTLDevice`](crate::MTLDevice).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(reflection))]
        #[unsafe(method_family = none)]
        fn reflection(&self) -> Option<Retained<MTLRenderPipelineReflection>>;

        /// Returns the function handle for a function this pipeline state links at the binary level for
        /// `stage`, or `None` if the function is not present.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(functionHandleWithBinaryFunction:stage:))]
        #[unsafe(method_family = none)]
        fn function_handle_with_binary_function(
            &self,
            function: &ProtocolObject<dyn MTL4BinaryFunction>,
            stage: MTLRenderStages,
        ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

        /// Creates a pipeline descriptor from this pipeline that you can use for pipeline specialization.
        ///
        /// The returned descriptor has every unspecialized field of this pipeline state set to unspecialized;
        /// other fields may not be valid. Use it only to specialize this pipeline through an [`MTL4Compiler`](crate::MTL4Compiler).
        /// The concrete class matches the descriptor that created this pipeline, for example
        /// [`MTL4TileRenderPipelineDescriptor`](crate::MTL4TileRenderPipelineDescriptor); callers can downcast
        /// to that concrete MTL4 descriptor class.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(newRenderPipelineDescriptorForSpecialization))]
        #[unsafe(method_family = new)]
        fn new_render_pipeline_descriptor_for_specialization(&self) -> Retained<MTL4PipelineDescriptor>;

        /// The maximum total number of threads in a single tile shader threadgroup.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        fn max_total_threads_per_threadgroup(&self) -> usize;

        /// Whether the pipeline requires a tile shader threadgroup size equal to the tile size.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(threadgroupSizeMatchesTileSize))]
        #[unsafe(method_family = none)]
        fn threadgroup_size_matches_tile_size(&self) -> bool;

        /// The imageblock memory length a single sample uses when rendered with this pipeline.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(imageblockSampleLength))]
        #[unsafe(method_family = none)]
        fn imageblock_sample_length(&self) -> usize;

        /// Returns the imageblock memory length for the given imageblock dimensions, which must be valid tile
        /// dimensions.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(imageblockMemoryLengthForDimensions:))]
        #[unsafe(method_family = none)]
        fn imageblock_memory_length_for_dimensions(
            &self,
            imageblock_dimensions: MTLSize,
        ) -> usize;

        /// Whether the pipeline can be used by commands in an indirect command buffer.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        fn support_indirect_command_buffers(&self) -> bool;

        /// The maximum total number of threads in a single object shader threadgroup.
        ///
        /// This value is set in [`MTLMeshRenderPipelineDescriptor`](crate::MTLMeshRenderPipelineDescriptor).
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(maxTotalThreadsPerObjectThreadgroup))]
        #[unsafe(method_family = none)]
        fn max_total_threads_per_object_threadgroup(&self) -> usize;

        /// The maximum total number of threads in a single mesh shader threadgroup.
        ///
        /// This value is set in [`MTLMeshRenderPipelineDescriptor`](crate::MTLMeshRenderPipelineDescriptor).
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(maxTotalThreadsPerMeshThreadgroup))]
        #[unsafe(method_family = none)]
        fn max_total_threads_per_mesh_threadgroup(&self) -> usize;

        /// The number of threads in a SIMD group of the object shader.
        ///
        /// The shader can also read this value through the `[[threads_per_simdgroup]]` attribute.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(objectThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        fn object_thread_execution_width(&self) -> usize;

        /// The number of threads in a SIMD group of the mesh shader.
        ///
        /// The shader can also read this value through the `[[threads_per_simdgroup]]` attribute.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(meshThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        fn mesh_thread_execution_width(&self) -> usize;

        /// The maximum total number of threadgroups in a single mesh shader grid.
        ///
        /// This value is set in [`MTLMeshRenderPipelineDescriptor`](crate::MTLMeshRenderPipelineDescriptor).
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(maxTotalThreadgroupsPerMeshGrid))]
        #[unsafe(method_family = none)]
        fn max_total_threadgroups_per_mesh_grid(&self) -> usize;

        /// The handle of this GPU resource, suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;

        /// Returns the function handle for `function` on `stage` of the pipeline, or `None` if it is not
        /// present.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(functionHandleWithFunction:stage:))]
        #[unsafe(method_family = none)]
        fn function_handle_with_function(
            &self,
            function: &ProtocolObject<dyn MTLFunction>,
            stage: MTLRenderStages,
        ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

        /// Allocates a visible function table for `stage` of the pipeline with the provided descriptor.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(newVisibleFunctionTableWithDescriptor:stage:))]
        #[unsafe(method_family = new)]
        fn new_visible_function_table_with_descriptor(
            &self,
            descriptor: &MTLVisibleFunctionTableDescriptor,
            stage: MTLRenderStages,
        ) -> Option<Retained<ProtocolObject<dyn MTLVisibleFunctionTable>>>;

        /// Allocates an intersection function table for `stage` of the pipeline with the provided descriptor.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(newIntersectionFunctionTableWithDescriptor:stage:))]
        #[unsafe(method_family = new)]
        fn new_intersection_function_table_with_descriptor(
            &self,
            descriptor: &MTLIntersectionFunctionTableDescriptor,
            stage: MTLRenderStages,
        ) -> Option<Retained<ProtocolObject<dyn MTLIntersectionFunctionTable>>>;

        /// The current state of Metal Shader Validation for the pipeline.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(shaderValidation))]
        #[unsafe(method_family = none)]
        fn shader_validation(&self) -> MTLShaderValidation;

        /// The required size of every tile shader threadgroup.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerTileThreadgroup))]
        #[unsafe(method_family = none)]
        fn required_threads_per_tile_threadgroup(&self) -> MTLSize;

        /// The required size of every object shader threadgroup.
        ///
        /// This value is set in [`MTLMeshRenderPipelineDescriptor`](crate::MTLMeshRenderPipelineDescriptor).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerObjectThreadgroup))]
        #[unsafe(method_family = none)]
        fn required_threads_per_object_threadgroup(&self) -> MTLSize;

        /// The required size of every mesh shader threadgroup.
        ///
        /// This value is set in [`MTLMeshRenderPipelineDescriptor`](crate::MTLMeshRenderPipelineDescriptor).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerMeshThreadgroup))]
        #[unsafe(method_family = none)]
        fn required_threads_per_mesh_threadgroup(&self) -> MTLSize;
    }
);

/// Methods of [`MTLRenderPipelineState`] that convert Foundation types to Rust types.
pub trait MTLRenderPipelineStateExt: MTLRenderPipelineState + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>;

    /// Returns the function handle for a function this pipeline links at the Metal IR level by `name` for
    /// `stage`, or `None` if no function matches.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn function_handle_with_name(
        &self,
        name: &str,
        stage: MTLRenderStages,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

    /// Creates a new render pipeline state by adding binary functions to each stage of this pipeline state.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the pipeline state.
    fn new_render_pipeline_state_with_binary_functions(
        &self,
        binary_functions_descriptor: &MTL4RenderPipelineBinaryFunctionsDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError>;

    /// Allocates a new render pipeline state by adding binary functions for each stage of this pipeline state.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the pipeline state.
    fn new_render_pipeline_state_with_additional_binary_functions(
        &self,
        additional_binary_functions: &MTLRenderPipelineFunctionsDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError>;
}

impl MTLRenderPipelineStateExt for ProtocolObject<dyn MTLRenderPipelineState> {
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    fn function_handle_with_name(
        &self,
        name: &str,
        stage: MTLRenderStages,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>> {
        let name = NSString::from_str(name);
        unsafe { msg_send![self, functionHandleWithName: &*name, stage: stage] }
    }

    fn new_render_pipeline_state_with_binary_functions(
        &self,
        binary_functions_descriptor: &MTL4RenderPipelineBinaryFunctionsDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError> {
        unsafe { msg_send![self, newRenderPipelineStateWithBinaryFunctions: binary_functions_descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    fn new_render_pipeline_state_with_additional_binary_functions(
        &self,
        additional_binary_functions: &MTLRenderPipelineFunctionsDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError> {
        unsafe {
            msg_send![
                self,
                newRenderPipelineStateWithAdditionalBinaryFunctions: additional_binary_functions,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }
}
