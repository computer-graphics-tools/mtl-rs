use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol, NSString};

use crate::{
    MTLBinaryArchive, MTLFunction, MTLLinkedFunctions, MTLPipelineBufferDescriptorArray, MTLPixelFormat,
    MTLRenderPipelineColorAttachmentDescriptorArray, MTLShaderValidation, MTLSize,
};

extern_class!(
    /// Describes a render pipeline that uses an optional object shader, a mesh shader, and a fragment shader to
    /// render geometry, as an alternative to a vertex and fragment shader pipeline.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlmeshrenderpipelinedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLMeshRenderPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLMeshRenderPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTLMeshRenderPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLMeshRenderPipelineDescriptor {}
);

impl MTLMeshRenderPipelineDescriptor {
    extern_methods!(
        /// The optional shader function that determines how many mesh shader threadgroups to run and can provide
        /// payload data to the mesh stage.
        ///
        /// If this is `None`, no payload data is available to the mesh function, and the draw command determines
        /// how many mesh threadgroups to run. The default value is `None`.
        #[unsafe(method(objectFunction))]
        #[unsafe(method_family = none)]
        pub fn object_function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// Setter for [`object_function`][Self::object_function].
        #[unsafe(method(setObjectFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_object_function(
            &self,
            function: Option<&ProtocolObject<dyn MTLFunction>>,
        );

        /// The shader function that exports a chunk of geometry per threadgroup for the rasterizer.
        ///
        /// The default value is `None`.
        #[unsafe(method(meshFunction))]
        #[unsafe(method_family = none)]
        pub fn mesh_function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// Setter for [`mesh_function`][Self::mesh_function].
        #[unsafe(method(setMeshFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_mesh_function(
            &self,
            function: Option<&ProtocolObject<dyn MTLFunction>>,
        );

        /// The shader function that shades the fragments covered by the rasterized geometry.
        ///
        /// The default value is `None`. To create a pipeline, you must either set a fragment function or disable
        /// rasterization with [`set_rasterization_enabled`](Self::set_rasterization_enabled).
        #[unsafe(method(fragmentFunction))]
        #[unsafe(method_family = none)]
        pub fn fragment_function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// Setter for [`fragment_function`][Self::fragment_function].
        #[unsafe(method(setFragmentFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_fragment_function(
            &self,
            function: Option<&ProtocolObject<dyn MTLFunction>>,
        );

        /// The maximum product of `threads_per_object_threadgroup` that draws with this pipeline can use.
        ///
        /// The optimizer can use this to generate more efficient code, specifically when the value does not
        /// exceed the thread execution width of the GPU. The default value is 0, which means the
        /// `[[max_total_threads_per_threadgroup(N)]]` attribute of the object function is used. When both the
        /// attribute and a non-zero value are specified, they must match. The value cannot exceed the device's
        /// maximum threads per threadgroup.
        #[unsafe(method(maxTotalThreadsPerObjectThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_object_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_object_threadgroup`][Self::max_total_threads_per_object_threadgroup].
        #[unsafe(method(setMaxTotalThreadsPerObjectThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_object_threadgroup(
            &self,
            value: usize,
        );

        /// The maximum product of `threads_per_mesh_threadgroup` that draws with this pipeline can use.
        ///
        /// The optimizer can use this to generate more efficient code, specifically when the value does not
        /// exceed the thread execution width of the GPU. The default value is 0, which means the
        /// `[[max_total_threads_per_threadgroup(N)]]` attribute of the mesh function is used. When both the
        /// attribute and a non-zero value are specified, they must match. The value cannot exceed the device's
        /// maximum threads per threadgroup.
        #[unsafe(method(maxTotalThreadsPerMeshThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_mesh_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_mesh_threadgroup`][Self::max_total_threads_per_mesh_threadgroup].
        #[unsafe(method(setMaxTotalThreadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_mesh_threadgroup(
            &self,
            value: usize,
        );

        /// Whether every draw uses a `threads_per_object_threadgroup` product that is a multiple of the pipeline
        /// state's [`object_thread_execution_width`](crate::MTLRenderPipelineState::object_thread_execution_width).
        ///
        /// Set it to `true` only when that holds; the optimizer can use it to generate more efficient code. The
        /// default value is `false`.
        #[unsafe(method(objectThreadgroupSizeIsMultipleOfThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        pub fn object_threadgroup_size_is_multiple_of_thread_execution_width(&self) -> bool;

        /// Setter for [`object_threadgroup_size_is_multiple_of_thread_execution_width`][Self::object_threadgroup_size_is_multiple_of_thread_execution_width].
        #[unsafe(method(setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_object_threadgroup_size_is_multiple_of_thread_execution_width(
            &self,
            value: bool,
        );

        /// Whether every draw uses a `threads_per_mesh_threadgroup` product that is a multiple of the pipeline
        /// state's [`mesh_thread_execution_width`](crate::MTLRenderPipelineState::mesh_thread_execution_width).
        ///
        /// Set it to `true` only when that holds; the optimizer can use it to generate more efficient code. The
        /// default value is `false`.
        #[unsafe(method(meshThreadgroupSizeIsMultipleOfThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        pub fn mesh_threadgroup_size_is_multiple_of_thread_execution_width(&self) -> bool;

        /// Setter for [`mesh_threadgroup_size_is_multiple_of_thread_execution_width`][Self::mesh_threadgroup_size_is_multiple_of_thread_execution_width].
        #[unsafe(method(setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_mesh_threadgroup_size_is_multiple_of_thread_execution_width(
            &self,
            value: bool,
        );

        /// The size, in bytes, of the `[[payload]]` buffer in the object and mesh shaders.
        ///
        /// If this value is 0, the size of the dereferenced type the object shader declares for the buffer is used
        /// (space for a single element for pointers). The default value is 0.
        #[unsafe(method(payloadMemoryLength))]
        #[unsafe(method_family = none)]
        pub fn payload_memory_length(&self) -> usize;

        /// Setter for [`payload_memory_length`][Self::payload_memory_length].
        #[unsafe(method(setPayloadMemoryLength:))]
        #[unsafe(method_family = none)]
        pub fn set_payload_memory_length(
            &self,
            value: usize,
        );

        /// The maximum product of the vector elements the object shader may pass to
        /// `mesh_grid_properties::set_threadgroups_per_grid`.
        ///
        /// The default value is 0, which means the `[[max_total_threadgroups_per_mesh_grid(N)]]` attribute of the
        /// object function is used. When both the attribute and a non-zero value are specified, they must match.
        /// The value cannot exceed the device's maximum threadgroups per mesh grid. Setting it is optional and can
        /// improve scheduling; if neither the value nor the attribute is set, the device maximum is used.
        #[unsafe(method(maxTotalThreadgroupsPerMeshGrid))]
        #[unsafe(method_family = none)]
        pub fn max_total_threadgroups_per_mesh_grid(&self) -> usize;

        /// Setter for [`max_total_threadgroups_per_mesh_grid`][Self::max_total_threadgroups_per_mesh_grid].
        #[unsafe(method(setMaxTotalThreadgroupsPerMeshGrid:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threadgroups_per_mesh_grid(
            &self,
            value: usize,
        );

        /// Mutability information for the buffers the object function uses.
        ///
        /// Specifying these values is optional; it may be used to optimize the shader code.
        #[unsafe(method(objectBuffers))]
        #[unsafe(method_family = none)]
        pub fn object_buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// Mutability information for the buffers the mesh function uses.
        ///
        /// Specifying these values is optional; it may be used to optimize the shader code.
        #[unsafe(method(meshBuffers))]
        #[unsafe(method_family = none)]
        pub fn mesh_buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// Mutability information for the buffers the fragment function uses.
        ///
        /// Specifying these values is optional; it may be used to optimize the shader code.
        #[unsafe(method(fragmentBuffers))]
        #[unsafe(method_family = none)]
        pub fn fragment_buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// The number of samples per fragment of the render pass in which this pipeline is used.
        #[unsafe(method(rasterSampleCount))]
        #[unsafe(method_family = none)]
        pub fn raster_sample_count(&self) -> usize;

        /// Setter for [`raster_sample_count`][Self::raster_sample_count].
        #[unsafe(method(setRasterSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_raster_sample_count(
            &self,
            value: usize,
        );

        /// Whether the alpha value the fragment shader exports for the first color attachment is converted to a
        /// sample mask, which is then combined with the fragment's sample mask using AND.
        ///
        /// The default value is `false`.
        #[unsafe(method(isAlphaToCoverageEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_alpha_to_coverage_enabled(&self) -> bool;

        /// Setter for [`is_alpha_to_coverage_enabled`][Self::is_alpha_to_coverage_enabled].
        #[unsafe(method(setAlphaToCoverageEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_alpha_to_coverage_enabled(
            &self,
            enabled: bool,
        );

        /// Whether the alpha value the fragment shader exports for all color attachments is set to 1, after
        /// alpha-to-coverage is evaluated.
        ///
        /// The default value is `false`.
        #[unsafe(method(isAlphaToOneEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_alpha_to_one_enabled(&self) -> bool;

        /// Setter for [`is_alpha_to_one_enabled`][Self::is_alpha_to_one_enabled].
        #[unsafe(method(setAlphaToOneEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_alpha_to_one_enabled(
            &self,
            enabled: bool,
        );

        /// Whether the pipeline rasterizes primitives; when `false`, all primitives are dropped before
        /// rasterization.
        ///
        /// The default value is `true`.
        #[unsafe(method(isRasterizationEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_rasterization_enabled(&self) -> bool;

        /// Setter for [`is_rasterization_enabled`][Self::is_rasterization_enabled].
        #[unsafe(method(setRasterizationEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_rasterization_enabled(
            &self,
            enabled: bool,
        );

        /// The maximum count that can be passed to
        /// [`set_vertex_amplification_count`](crate::MTLRenderCommandEncoderExt::set_vertex_amplification_count)
        /// when using this pipeline.
        ///
        /// The default value is 1. The device must support the value, which you can check with
        /// [`supports_vertex_amplification_count`](crate::MTLDevice::supports_vertex_amplification_count).
        #[unsafe(method(maxVertexAmplificationCount))]
        #[unsafe(method_family = none)]
        pub fn max_vertex_amplification_count(&self) -> usize;

        /// Setter for [`max_vertex_amplification_count`][Self::max_vertex_amplification_count].
        #[unsafe(method(setMaxVertexAmplificationCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_vertex_amplification_count(
            &self,
            value: usize,
        );

        /// The color attachments of the render pass in which this pipeline is used.
        #[unsafe(method(colorAttachments))]
        #[unsafe(method_family = none)]
        pub fn color_attachments(&self) -> Retained<MTLRenderPipelineColorAttachmentDescriptorArray>;

        /// The pixel format of the depth attachment of the render pass in which this pipeline is used.
        ///
        /// The default value is [`MTLPixelFormat::INVALID`], meaning no depth attachment is used.
        #[unsafe(method(depthAttachmentPixelFormat))]
        #[unsafe(method_family = none)]
        pub fn depth_attachment_pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`depth_attachment_pixel_format`][Self::depth_attachment_pixel_format].
        #[unsafe(method(setDepthAttachmentPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_attachment_pixel_format(
            &self,
            format: MTLPixelFormat,
        );

        /// The pixel format of the stencil attachment of the render pass in which this pipeline is used.
        ///
        /// The default value is [`MTLPixelFormat::INVALID`], meaning no stencil attachment is used.
        #[unsafe(method(stencilAttachmentPixelFormat))]
        #[unsafe(method_family = none)]
        pub fn stencil_attachment_pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`stencil_attachment_pixel_format`][Self::stencil_attachment_pixel_format].
        #[unsafe(method(setStencilAttachmentPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_attachment_pixel_format(
            &self,
            format: MTLPixelFormat,
        );

        /// Whether this pipeline can be used by commands in an indirect command buffer.
        ///
        /// The default value is `false`.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        pub fn support_indirect_command_buffers(&self) -> bool;

        /// Setter for [`support_indirect_command_buffers`][Self::support_indirect_command_buffers].
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setSupportIndirectCommandBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_support_indirect_command_buffers(
            &self,
            enabled: bool,
        );

        /// The functions linked with the pipeline state and accessible from the object function.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(objectLinkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn object_linked_functions(&self) -> Retained<MTLLinkedFunctions>;

        /// Setter for [`object_linked_functions`][Self::object_linked_functions].
        ///
        /// Passing `None` resets the linked functions to their default.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setObjectLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_object_linked_functions(
            &self,
            functions: Option<&MTLLinkedFunctions>,
        );

        /// The functions linked with the pipeline state and accessible from the mesh function.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(meshLinkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn mesh_linked_functions(&self) -> Retained<MTLLinkedFunctions>;

        /// Setter for [`mesh_linked_functions`][Self::mesh_linked_functions].
        ///
        /// Passing `None` resets the linked functions to their default.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setMeshLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_mesh_linked_functions(
            &self,
            functions: Option<&MTLLinkedFunctions>,
        );

        /// The functions linked with the pipeline state and accessible from the fragment function.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(fragmentLinkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn fragment_linked_functions(&self) -> Retained<MTLLinkedFunctions>;

        /// Setter for [`fragment_linked_functions`][Self::fragment_linked_functions].
        ///
        /// Passing `None` resets the linked functions to their default.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setFragmentLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_fragment_linked_functions(
            &self,
            functions: Option<&MTLLinkedFunctions>,
        );

        /// Restores all mesh pipeline descriptor properties to their default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);

        /// Whether Metal shader validation is enabled or disabled for the pipeline.
        ///
        /// The `MTL_SHADER_VALIDATION_ENABLE_PIPELINES` and `MTL_SHADER_VALIDATION_DISABLE_PIPELINES` environment
        /// variables can override the value.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(shaderValidation))]
        #[unsafe(method_family = none)]
        pub fn shader_validation(&self) -> MTLShaderValidation;

        /// Setter for [`shader_validation`][Self::shader_validation].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setShaderValidation:))]
        #[unsafe(method_family = none)]
        pub fn set_shader_validation(
            &self,
            validation: MTLShaderValidation,
        );

        /// The required object threads per threadgroup for mesh draws.
        ///
        /// When set, the `threads_per_object_threadgroup` argument of every draw must match it. A size of 0 in
        /// every dimension disables the requirement.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerObjectThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_object_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_object_threadgroup`][Self::required_threads_per_object_threadgroup].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setRequiredThreadsPerObjectThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_object_threadgroup(
            &self,
            size: MTLSize,
        );

        /// The required mesh threads per threadgroup for mesh draws.
        ///
        /// When set, the `threads_per_mesh_threadgroup` argument of every draw must match it. A size of 0 in
        /// every dimension disables the requirement.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerMeshThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_mesh_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_mesh_threadgroup`][Self::required_threads_per_mesh_threadgroup].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setRequiredThreadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_mesh_threadgroup(
            &self,
            size: MTLSize,
        );
    );

    /// The binary archives to search for compiled code when creating the pipeline state.
    ///
    /// Providing archives of compiled code accelerates pipeline state creation, because no compilation is
    /// needed on the fast path.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn binary_archives(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLBinaryArchive>>]>> {
        let archives: Option<Retained<NSArray<ProtocolObject<dyn MTLBinaryArchive>>>> =
            unsafe { msg_send![self, binaryArchives] };
        archives.map(|archives| archives.to_vec().into_boxed_slice())
    }

    /// Setter for [`binary_archives`][Self::binary_archives].
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn set_binary_archives(
        &self,
        archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
    ) {
        let archives = archives.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setBinaryArchives: archives.as_deref()];
        }
    }

    /// A name or description that debugging tools display.
    ///
    /// The default value is `None`.
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Setter for [`label`][Self::label].
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLMeshRenderPipelineDescriptor {
    extern_methods!(
        /// Initializes a newly allocated mesh render pipeline descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a mesh render pipeline descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
