use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol, NSString};

use crate::{
    MTLBinaryArchive, MTLDynamicLibrary, MTLLinkedFunctions, MTLPipelineBufferDescriptorArray, MTLPixelFormat,
    MTLPrimitiveTopologyClass, MTLRenderPipelineColorAttachmentDescriptorArray, MTLShaderValidation,
    MTLTessellationControlPointIndexType, MTLTessellationFactorFormat, MTLTessellationFactorStepFunction,
    MTLTessellationPartitionMode, MTLVertexDescriptor, MTLWinding, library::MTLFunction,
};

extern_class!(
    /// The configuration used to create a vertex and fragment [`MTLRenderPipelineState`](crate::MTLRenderPipelineState).
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpipelinedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPipelineDescriptor {}
);

impl MTLRenderPipelineDescriptor {
    extern_methods!(
        /// The vertex function of the pipeline.
        #[unsafe(method(vertexFunction))]
        #[unsafe(method_family = none)]
        pub fn vertex_function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// Setter for [`vertex_function`][Self::vertex_function].
        #[unsafe(method(setVertexFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_function(
            &self,
            function: Option<&ProtocolObject<dyn MTLFunction>>,
        );

        /// The fragment function of the pipeline.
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

        /// The mutability of the buffers the vertex function uses.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(vertexBuffers))]
        #[unsafe(method_family = none)]
        pub fn vertex_buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// The mutability of the buffers the fragment function uses.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(fragmentBuffers))]
        #[unsafe(method_family = none)]
        pub fn fragment_buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// The set of functions linked with the pipeline state and accessed from the vertex function.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(vertexLinkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn vertex_linked_functions(&self) -> Retained<MTLLinkedFunctions>;

        /// Setter for [`vertex_linked_functions`][Self::vertex_linked_functions].
        ///
        /// The value is copied; `None` resets it to an empty set.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(setVertexLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_linked_functions(
            &self,
            functions: Option<&MTLLinkedFunctions>,
        );

        /// The set of functions linked with the pipeline state and accessed from the fragment function.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(fragmentLinkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn fragment_linked_functions(&self) -> Retained<MTLLinkedFunctions>;

        /// Setter for [`fragment_linked_functions`][Self::fragment_linked_functions].
        ///
        /// The value is copied; `None` resets it to an empty set.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(setFragmentLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_fragment_linked_functions(
            &self,
            functions: Option<&MTLLinkedFunctions>,
        );

        /// Whether the pipeline supports creating a new pipeline by adding binary functions to the vertex stage.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(supportAddingVertexBinaryFunctions))]
        #[unsafe(method_family = none)]
        pub fn support_adding_vertex_binary_functions(&self) -> bool;

        /// Setter for [`support_adding_vertex_binary_functions`][Self::support_adding_vertex_binary_functions].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setSupportAddingVertexBinaryFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_support_adding_vertex_binary_functions(
            &self,
            val: bool,
        );

        /// Whether the pipeline supports creating a new pipeline by adding binary functions to the fragment stage.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(supportAddingFragmentBinaryFunctions))]
        #[unsafe(method_family = none)]
        pub fn support_adding_fragment_binary_functions(&self) -> bool;

        /// Setter for [`support_adding_fragment_binary_functions`][Self::support_adding_fragment_binary_functions].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setSupportAddingFragmentBinaryFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_support_adding_fragment_binary_functions(
            &self,
            val: bool,
        );

        /// The maximum call stack depth, in stack frames, of the vertex function. Defaults to 1 additional frame.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(maxVertexCallStackDepth))]
        #[unsafe(method_family = none)]
        pub fn max_vertex_call_stack_depth(&self) -> usize;

        /// Setter for [`max_vertex_call_stack_depth`][Self::max_vertex_call_stack_depth].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMaxVertexCallStackDepth:))]
        #[unsafe(method_family = none)]
        pub fn set_max_vertex_call_stack_depth(
            &self,
            depth: usize,
        );

        /// The maximum call stack depth, in stack frames, of the fragment function. Defaults to 1 additional frame.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(maxFragmentCallStackDepth))]
        #[unsafe(method_family = none)]
        pub fn max_fragment_call_stack_depth(&self) -> usize;

        /// Setter for [`max_fragment_call_stack_depth`][Self::max_fragment_call_stack_depth].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMaxFragmentCallStackDepth:))]
        #[unsafe(method_family = none)]
        pub fn set_max_fragment_call_stack_depth(
            &self,
            depth: usize,
        );

        /// The number of samples for each pixel.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
        #[deprecated(note = "use raster_sample_count")]
        #[unsafe(method(sampleCount))]
        #[unsafe(method_family = none)]
        pub fn sample_count(&self) -> usize;

        /// Setter for [`sample_count`][Self::sample_count].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
        #[deprecated(note = "use set_raster_sample_count")]
        #[unsafe(method(setSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_sample_count(
            &self,
            sample_count: usize,
        );

        /// The number of samples for each pixel.
        #[unsafe(method(rasterSampleCount))]
        #[unsafe(method_family = none)]
        pub fn raster_sample_count(&self) -> usize;

        /// Setter for [`raster_sample_count`][Self::raster_sample_count].
        #[unsafe(method(setRasterSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_raster_sample_count(
            &self,
            raster_sample_count: usize,
        );

        /// Whether the alpha value of the first color attachment is converted to a coverage sample mask.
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

        /// Whether the alpha values of all color attachments are forced to 1.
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

        /// The maximum vertex amplification count this pipeline supports.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(maxVertexAmplificationCount))]
        #[unsafe(method_family = none)]
        pub fn max_vertex_amplification_count(&self) -> usize;

        /// Setter for [`max_vertex_amplification_count`][Self::max_vertex_amplification_count].
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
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

        /// The pixel format of the depth attachment.
        #[unsafe(method(depthAttachmentPixelFormat))]
        #[unsafe(method_family = none)]
        pub fn depth_attachment_pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`depth_attachment_pixel_format`][Self::depth_attachment_pixel_format].
        #[unsafe(method(setDepthAttachmentPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_attachment_pixel_format(
            &self,
            fmt: MTLPixelFormat,
        );

        /// The pixel format of the stencil attachment.
        #[unsafe(method(stencilAttachmentPixelFormat))]
        #[unsafe(method_family = none)]
        pub fn stencil_attachment_pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`stencil_attachment_pixel_format`][Self::stencil_attachment_pixel_format].
        #[unsafe(method(setStencilAttachmentPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_attachment_pixel_format(
            &self,
            fmt: MTLPixelFormat,
        );

        /// The class of primitives the pipeline rasterizes.
        ///
        /// Availability: macOS 10.11+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(inputPrimitiveTopology))]
        #[unsafe(method_family = none)]
        pub fn input_primitive_topology(&self) -> MTLPrimitiveTopologyClass;

        /// Setter for [`input_primitive_topology`][Self::input_primitive_topology].
        ///
        /// Availability: macOS 10.11+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(setInputPrimitiveTopology:))]
        #[unsafe(method_family = none)]
        pub fn set_input_primitive_topology(
            &self,
            topo: MTLPrimitiveTopologyClass,
        );

        /// How the tessellator partitions patch edges.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(tessellationPartitionMode))]
        #[unsafe(method_family = none)]
        pub fn tessellation_partition_mode(&self) -> MTLTessellationPartitionMode;

        /// Setter for [`tessellation_partition_mode`][Self::tessellation_partition_mode].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationPartitionMode:))]
        #[unsafe(method_family = none)]
        pub fn set_tessellation_partition_mode(
            &self,
            mode: MTLTessellationPartitionMode,
        );

        /// The maximum tessellation factor.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(maxTessellationFactor))]
        #[unsafe(method_family = none)]
        pub fn max_tessellation_factor(&self) -> usize;

        /// Setter for [`max_tessellation_factor`][Self::max_tessellation_factor].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setMaxTessellationFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_max_tessellation_factor(
            &self,
            factor: usize,
        );

        /// Whether the tessellation factors are scaled by the encoder's tessellation factor scale.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(isTessellationFactorScaleEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_tessellation_factor_scale_enabled(&self) -> bool;

        /// Setter for [`is_tessellation_factor_scale_enabled`][Self::is_tessellation_factor_scale_enabled].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationFactorScaleEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_tessellation_factor_scale_enabled(
            &self,
            enabled: bool,
        );

        /// The format of the tessellation factors.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(tessellationFactorFormat))]
        #[unsafe(method_family = none)]
        pub fn tessellation_factor_format(&self) -> MTLTessellationFactorFormat;

        /// Setter for [`tessellation_factor_format`][Self::tessellation_factor_format].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationFactorFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_tessellation_factor_format(
            &self,
            format: MTLTessellationFactorFormat,
        );

        /// The type of the control point indices.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(tessellationControlPointIndexType))]
        #[unsafe(method_family = none)]
        pub fn tessellation_control_point_index_type(&self) -> MTLTessellationControlPointIndexType;

        /// Setter for [`tessellation_control_point_index_type`][Self::tessellation_control_point_index_type].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationControlPointIndexType:))]
        #[unsafe(method_family = none)]
        pub fn set_tessellation_control_point_index_type(
            &self,
            index_type: MTLTessellationControlPointIndexType,
        );

        /// How the tessellator steps through the tessellation factor buffer.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(tessellationFactorStepFunction))]
        #[unsafe(method_family = none)]
        pub fn tessellation_factor_step_function(&self) -> MTLTessellationFactorStepFunction;

        /// Setter for [`tessellation_factor_step_function`][Self::tessellation_factor_step_function].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationFactorStepFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_tessellation_factor_step_function(
            &self,
            step_function: MTLTessellationFactorStepFunction,
        );

        /// The winding order of the triangles the tessellator outputs.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(tessellationOutputWindingOrder))]
        #[unsafe(method_family = none)]
        pub fn tessellation_output_winding_order(&self) -> MTLWinding;

        /// Setter for [`tessellation_output_winding_order`][Self::tessellation_output_winding_order].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationOutputWindingOrder:))]
        #[unsafe(method_family = none)]
        pub fn set_tessellation_output_winding_order(
            &self,
            winding: MTLWinding,
        );

        /// The layout of the vertex data the vertex function reads.
        #[unsafe(method(vertexDescriptor))]
        #[unsafe(method_family = none)]
        pub fn vertex_descriptor(&self) -> Option<Retained<MTLVertexDescriptor>>;

        /// Setter for [`vertex_descriptor`][Self::vertex_descriptor].
        ///
        /// The descriptor is copied.
        #[unsafe(method(setVertexDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_descriptor(
            &self,
            vertex_descriptor: Option<&MTLVertexDescriptor>,
        );

        /// Whether the pipeline can be used by commands in an indirect command buffer.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        pub fn support_indirect_command_buffers(&self) -> bool;

        /// Setter for [`support_indirect_command_buffers`][Self::support_indirect_command_buffers].
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(setSupportIndirectCommandBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_support_indirect_command_buffers(
            &self,
            enabled: bool,
        );

        /// Restores all pipeline descriptor properties to their default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);

        /// Whether Metal Shader Validation is enabled or disabled for the pipeline.
        ///
        /// The `MTL_SHADER_VALIDATION_ENABLE_PIPELINES` and `MTL_SHADER_VALIDATION_DISABLE_PIPELINES`
        /// environment variables can override this value.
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
            shader_validation: MTLShaderValidation,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLRenderPipelineDescriptor {
    extern_methods!(
        /// Initializes a newly allocated render pipeline descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a render pipeline descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

impl MTLRenderPipelineDescriptor {
    /// The dynamic libraries used to resolve the vertex function's external symbols before its dependent
    /// libraries.
    ///
    /// Typical workflows record dependent libraries at compile time through the compile options instead. Use this
    /// to override symbols from dependent libraries, or to provide dynamically created libraries that have no
    /// stable install name to load from the file system.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn vertex_preloaded_libraries(&self) -> Box<[Retained<ProtocolObject<dyn MTLDynamicLibrary>>]> {
        let libraries: Retained<NSArray<ProtocolObject<dyn MTLDynamicLibrary>>> =
            unsafe { msg_send![self, vertexPreloadedLibraries] };
        libraries.to_vec().into_boxed_slice()
    }

    /// Setter for [`vertex_preloaded_libraries`][Self::vertex_preloaded_libraries].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn set_vertex_preloaded_libraries(
        &self,
        libraries: &[&ProtocolObject<dyn MTLDynamicLibrary>],
    ) {
        let libraries = NSArray::from_slice(libraries);
        unsafe {
            let _: () = msg_send![self, setVertexPreloadedLibraries: &*libraries];
        }
    }

    /// The dynamic libraries used to resolve the fragment function's external symbols before its dependent
    /// libraries.
    ///
    /// Typical workflows record dependent libraries at compile time through the compile options instead. Use this
    /// to override symbols from dependent libraries, or to provide dynamically created libraries that have no
    /// stable install name to load from the file system.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn fragment_preloaded_libraries(&self) -> Box<[Retained<ProtocolObject<dyn MTLDynamicLibrary>>]> {
        let libraries: Retained<NSArray<ProtocolObject<dyn MTLDynamicLibrary>>> =
            unsafe { msg_send![self, fragmentPreloadedLibraries] };
        libraries.to_vec().into_boxed_slice()
    }

    /// Setter for [`fragment_preloaded_libraries`][Self::fragment_preloaded_libraries].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn set_fragment_preloaded_libraries(
        &self,
        libraries: &[&ProtocolObject<dyn MTLDynamicLibrary>],
    ) {
        let libraries = NSArray::from_slice(libraries);
        unsafe {
            let _: () = msg_send![self, setFragmentPreloadedLibraries: &*libraries];
        }
    }

    /// The binary archives to search for compiled code when creating the pipeline state.
    ///
    /// Providing archives of compiled code lets pipeline state creation skip compilation on the fast path.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn binary_archives(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLBinaryArchive>>]>> {
        let archives: Option<Retained<NSArray<ProtocolObject<dyn MTLBinaryArchive>>>> =
            unsafe { msg_send![self, binaryArchives] };
        archives.map(|archives| archives.to_vec().into_boxed_slice())
    }

    /// Setter for [`binary_archives`][Self::binary_archives].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn set_binary_archives(
        &self,
        archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
    ) {
        let archives = archives.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setBinaryArchives: archives.as_deref()];
        }
    }

    /// A string to help identify the created object.
    pub fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|s| s.to_string())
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
