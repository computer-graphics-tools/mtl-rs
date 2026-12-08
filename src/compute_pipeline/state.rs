use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSString};

use crate::{
    MTL4BinaryFunction, MTLAllocation, MTLComputePipelineReflection, MTLDevice, MTLForwardProgressUsage, MTLFunction,
    MTLFunctionHandle, MTLIntersectionFunctionTable, MTLIntersectionFunctionTableDescriptor, MTLResourceID,
    MTLShaderValidation, MTLSize, MTLVisibleFunctionTable, MTLVisibleFunctionTableDescriptor, MetalError,
    MetalErrorBridge,
};

extern_protocol!(
    /// A handle to compiled code for a compute function.
    ///
    /// A compute pipeline state is a single compute function. It can only be used with the device that it was
    /// created against.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcomputepipelinestate?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLComputePipelineState` protocol.
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlcomputepipelinestate):
    ///
    /// > `protocol MTLComputePipelineState : MTLAllocation, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    #[expect(
        clippy::missing_safety_doc,
        reason = "extern_protocol does not attach this safety section to its generated unsafe trait"
    )]
    pub unsafe trait MTLComputePipelineState: MTLAllocation + Send + Sync {
        /// The device this resource was created against. This resource can only be used with this device.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The maximum total number of threads that can be in a single compute threadgroup.
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        fn max_total_threads_per_threadgroup(&self) -> usize;

        /// For most efficient execution, the threadgroup size should be a multiple of this when executing the
        /// kernel.
        #[unsafe(method(threadExecutionWidth))]
        #[unsafe(method_family = none)]
        fn thread_execution_width(&self) -> usize;

        /// The length in bytes of threadgroup memory that is statically allocated.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(staticThreadgroupMemoryLength))]
        #[unsafe(method_family = none)]
        fn static_threadgroup_memory_length(&self) -> usize;

        /// Handle of the GPU resource suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;

        /// The compute pipeline's reflection information, if available.
        ///
        /// `None` by default to reduce memory footprint. To create reflection, build the pipeline with an
        /// [`MTL4Compiler`](crate::MTL4Compiler) from an [`MTL4PipelineDescriptor`](crate::MTL4PipelineDescriptor)
        /// whose [`MTL4PipelineOptions`](crate::MTL4PipelineOptions) configure shader reflection. Always `None`
        /// for pipeline states created from an [`MTLDevice`].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(reflection))]
        #[unsafe(method_family = none)]
        fn reflection(&self) -> Option<Retained<MTLComputePipelineReflection>>;

        /// Allocates a visible function table for the pipeline with the provided descriptor.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(newVisibleFunctionTableWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_visible_function_table(
            &self,
            descriptor: &MTLVisibleFunctionTableDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLVisibleFunctionTable>>>;

        /// Allocates an intersection function table for the pipeline with the provided descriptor.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(newIntersectionFunctionTableWithDescriptor:))]
        #[unsafe(method_family = new)]
        fn new_intersection_function_table(
            &self,
            descriptor: &MTLIntersectionFunctionTableDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLIntersectionFunctionTable>>>;

        /// Returns the function handle for a function this pipeline links at the binary level, or `None` if
        /// `function` matches no function in this pipeline state.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(functionHandleWithBinaryFunction:))]
        #[unsafe(method_family = none)]
        fn function_handle_with_binary_function(
            &self,
            function: &ProtocolObject<dyn MTL4BinaryFunction>,
        ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

        /// Returns the imageblock memory length for the given imageblock dimensions.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(imageblockMemoryLengthForDimensions:))]
        #[unsafe(method_family = none)]
        fn imageblock_memory_length_for_dimensions(
            &self,
            imageblock_dimensions: MTLSize,
        ) -> usize;

        /// Whether this pipeline state is usable through an indirect command buffer.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        fn support_indirect_command_buffers(&self) -> bool;

        /// Returns the function handle for `function` from the pipeline state, or `None` if the pipeline does
        /// not contain it.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        #[unsafe(method(functionHandleWithFunction:))]
        #[unsafe(method_family = none)]
        fn function_handle_with_function(
            &self,
            function: &ProtocolObject<dyn MTLFunction>,
        ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

        /// The current state of Metal Shader Validation for the pipeline.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(shaderValidation))]
        #[unsafe(method_family = none)]
        fn shader_validation(&self) -> MTLShaderValidation;

        /// The required size of every compute threadgroup.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        fn required_threads_per_threadgroup(&self) -> MTLSize;

        /// The recommended number of threadgroups per grid for a persistent kernel dispatched with
        /// `threads_per_threadgroup`.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(recommendedPersistentThreadgroupsPerGridForThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        fn recommended_persistent_threadgroups_per_grid_for_threads_per_threadgroup(
            &self,
            threads_per_threadgroup: MTLSize,
        ) -> usize;

        /// The forward progress guarantee the pipeline was created with.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(forwardProgressUsage))]
        #[unsafe(method_family = none)]
        fn forward_progress_usage(&self) -> MTLForwardProgressUsage;
    }
);

/// Methods of [`MTLComputePipelineState`] that convert Foundation types to Rust types.
pub trait MTLComputePipelineStateExt: MTLComputePipelineState + Message {
    /// A string to help identify this object.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    fn label(&self) -> Option<String>;

    /// Returns the function handle for a function this pipeline links at the Metal IR level by `name`, or
    /// `None` if no function in this pipeline state matches the name.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn function_handle_with_name(
        &self,
        name: &str,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>>;

    /// Allocates a new compute pipeline state by adding binary functions to this pipeline state.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the pipeline state.
    fn new_compute_pipeline_state_with_binary_functions(
        &self,
        additional_binary_functions: &[&ProtocolObject<dyn MTL4BinaryFunction>],
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError>;

    /// Allocates a new compute pipeline state by adding binary functions to this pipeline state.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it cannot create the pipeline state.
    fn new_compute_pipeline_state_with_additional_binary_functions(
        &self,
        functions: &[&ProtocolObject<dyn MTLFunction>],
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError>;
}

impl MTLComputePipelineStateExt for ProtocolObject<dyn MTLComputePipelineState> {
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|s| s.to_string())
    }

    fn function_handle_with_name(
        &self,
        name: &str,
    ) -> Option<Retained<ProtocolObject<dyn MTLFunctionHandle>>> {
        let name = NSString::from_str(name);
        unsafe { msg_send![self, functionHandleWithName: &*name] }
    }

    fn new_compute_pipeline_state_with_binary_functions(
        &self,
        additional_binary_functions: &[&ProtocolObject<dyn MTL4BinaryFunction>],
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError> {
        let additional_binary_functions = NSArray::from_slice(additional_binary_functions);
        unsafe {
            msg_send![
                self,
                newComputePipelineStateWithBinaryFunctions: &*additional_binary_functions,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }

    fn new_compute_pipeline_state_with_additional_binary_functions(
        &self,
        functions: &[&ProtocolObject<dyn MTLFunction>],
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError> {
        let functions = NSArray::from_slice(functions);
        unsafe {
            msg_send![
                self,
                newComputePipelineStateWithAdditionalBinaryFunctions: &*functions,
                error: _
            ]
        }
        .map_err(MetalError::from_nserror)
    }
}
