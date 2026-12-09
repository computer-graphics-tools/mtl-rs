use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::*;

extern_class!(
    /// Groups together properties you use to create a mesh render pipeline state object.
    ///
    /// Compared to [`MTLMeshRenderPipelineDescriptor`], this interface doesn't offer a mechanism to hint to Metal mutability
    /// of object, mesh, or fragment buffers. Additionally, when you use this descriptor, you don't specify binary archives.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4meshrenderpipelinedescriptor?language=objc)
    #[unsafe(super(MTL4PipelineDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4MeshRenderPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4MeshRenderPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTL4MeshRenderPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4MeshRenderPipelineDescriptor {}
);

impl MTL4MeshRenderPipelineDescriptor {
    extern_methods!(
        /// Assigns a function descriptor representing the function this pipeline executes for each *object* in the object shader stage.
        #[unsafe(method(objectFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn object_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`object_function_descriptor`][Self::object_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setObjectFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_object_function_descriptor(
            &self,
            object_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Assigns a function descriptor representing the function this pipeline executes for each primitive in the mesh shader stage.
        #[unsafe(method(meshFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn mesh_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`mesh_function_descriptor`][Self::mesh_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setMeshFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_mesh_function_descriptor(
            &self,
            mesh_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Assigns a function descriptor representing the function this pipeline executes for each fragment.
        #[unsafe(method(fragmentFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn fragment_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`fragment_function_descriptor`][Self::fragment_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setFragmentFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_fragment_function_descriptor(
            &self,
            fragment_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Controls the largest number of threads the pipeline state can execute in a single object shader threadgroup dispatch.
        ///
        /// This number represents the maximum size of the product of the components of parameter `threads_per_object_threadgroup`
        /// that Metal can use when drawing with this pipeline in mesh shader dispatch methods, such as
        /// [`MTL4RenderCommandEncoder::draw_mesh_threadgroups`].
        ///
        /// The compiler's optimizer can use the value of this property to generate more efficient code, specifically when
        /// the value doesn't exceed the thread execution width of the underlying GPU.
        ///
        /// The default value of this property is `0`, which indicates that the number you pass to attribute
        /// `[[max_total_threads_per_threadgroup(N)]]` of the pipeline's object function determines the maximum
        /// total threads per threadgroup.
        ///
        /// When you specify both the `[[max_total_threads_per_threadgroup(N)]]` attribute and this property, you are responsible
        /// for making sure these values match.
        ///
        /// Additionally, you are responsible for ensuring this value doesn't exceed the "maximum threads per threadgroup"
        /// device limit documented in the "Metal Feature Set Tables" PDF:
        /// <https://developer.apple.com/metal/Metal-Feature-Set-Tables.pdf>.
        #[unsafe(method(maxTotalThreadsPerObjectThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_object_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_object_threadgroup`][Self::max_total_threads_per_object_threadgroup].
        #[unsafe(method(setMaxTotalThreadsPerObjectThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_object_threadgroup(
            &self,
            max_total_threads_per_object_threadgroup: usize,
        );

        /// Controls the largest number of threads the pipeline state can execute in a single mesh shader threadgroup dispatch.
        ///
        /// This number represents the maximum size of the product of the components of parameter `threads_per_mesh_threadgroup`
        /// that Metal can use when drawing with this pipeline in mesh shader dispatch methods, such as
        /// [`MTL4RenderCommandEncoder::draw_mesh_threadgroups`].
        ///
        /// The compiler's optimizer can use the value of this property to generate more efficient code, specifically when
        /// the value doesn't exceed the thread execution width of the underlying GPU.
        ///
        /// The default value of this property is `0`, which indicates that the Metal Shader Language attribute
        /// `[[max_total_threads_per_threadgroup]]` you attach to the pipeline's mesh shader function determines
        /// the value of this property.
        ///
        /// When you specify both the `[[max_total_threads_per_threadgroup(N)]]` attribute and this property, you are responsible
        /// for making sure these values match.
        ///
        /// Additionally, you are responsible for ensuring this value doesn't exceed the "maximum threads per threadgroup"
        /// device limit documented in the "Metal Feature Set Tables" PDF:
        /// <https://developer.apple.com/metal/Metal-Feature-Set-Tables.pdf>.
        #[unsafe(method(maxTotalThreadsPerMeshThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_mesh_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_mesh_threadgroup`][Self::max_total_threads_per_mesh_threadgroup].
        #[unsafe(method(setMaxTotalThreadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_mesh_threadgroup(
            &self,
            max_total_threads_per_mesh_threadgroup: usize,
        );

        /// Controls the required number of object threads-per-threadgroup when drawing with a mesh shader pipeline you create
        /// from this descriptor.
        ///
        /// This argument is optional, unless this pipeline uses `CooperativeTensors`, in which case you are responsible for providing it.
        ///
        /// When this value is set to non-zero, you are responsible for ensuring the parameter `threads_per_object_threadgroup`
        /// in any mesh dispatch draw calls that use this mesh render pipeline, such as
        /// [`MTL4RenderCommandEncoder::draw_mesh_threadgroups`],
        /// match it.
        ///
        /// Setting this value to a size of 0 in every dimension disables this property.
        #[unsafe(method(requiredThreadsPerObjectThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_object_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_object_threadgroup`][Self::required_threads_per_object_threadgroup].
        #[unsafe(method(setRequiredThreadsPerObjectThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_object_threadgroup(
            &self,
            required_threads_per_object_threadgroup: MTLSize,
        );

        /// Controls the required number of mesh threads-per-threadgroup when drawing with a mesh shader pipeline you create
        /// from this descriptor.
        ///
        /// This argument is optional, unless this pipeline uses `CooperativeTensors`, in which case you are responsible for providing it.
        ///
        /// When this value is set to non-zero, you are responsible for ensuring the parameter `threads_per_mesh_threadgroup`
        /// in any mesh dispatch draw calls that use this mesh render pipeline, such as
        /// [`MTL4RenderCommandEncoder::draw_mesh_threadgroups`],
        /// match it.
        ///
        /// Setting this value to a size of 0 in every dimension disables this property.
        #[unsafe(method(requiredThreadsPerMeshThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_mesh_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_mesh_threadgroup`][Self::required_threads_per_mesh_threadgroup].
        #[unsafe(method(setRequiredThreadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_mesh_threadgroup(
            &self,
            required_threads_per_mesh_threadgroup: MTLSize,
        );

        /// Provides a guarantee to Metal regarding the number of threadgroup threads for the object stage of a pipeline you
        /// create from this descriptor.
        ///
        /// Setting it to `true` states that, for any mesh render pipeline you create from this descriptor, the number of
        /// threadgroup threads you dispatch for the object stage is a multiple of its
        /// [`MTLRenderPipelineState::object_thread_execution_width`]. The compiler's optimizer can use this guarantee to
        /// generate more efficient code.
        ///
        /// Defaults to `false`.
        #[unsafe(method(objectThreadgroupSizeIsMultipleOfThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        pub fn object_threadgroup_size_is_multiple_of_thread_execution_width(&self) -> bool;

        /// Setter for [`object_threadgroup_size_is_multiple_of_thread_execution_width`][Self::object_threadgroup_size_is_multiple_of_thread_execution_width].
        #[unsafe(method(setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_object_threadgroup_size_is_multiple_of_thread_execution_width(
            &self,
            object_threadgroup_size_is_multiple_of_thread_execution_width: bool,
        );

        /// Provides a guarantee to Metal regarding the number of threadgroup threads for the mesh stage of a pipeline you
        /// create from this descriptor.
        ///
        /// Setting it to `true` states that, for any mesh render pipeline you create from this descriptor, the number of
        /// threadgroup threads you dispatch for the mesh stage is a multiple of its
        /// [`MTLRenderPipelineState::mesh_thread_execution_width`]. The compiler's optimizer can use this guarantee to
        /// generate more efficient code.
        ///
        /// Defaults to `false`.
        #[unsafe(method(meshThreadgroupSizeIsMultipleOfThreadExecutionWidth))]
        #[unsafe(method_family = none)]
        pub fn mesh_threadgroup_size_is_multiple_of_thread_execution_width(&self) -> bool;

        /// Setter for [`mesh_threadgroup_size_is_multiple_of_thread_execution_width`][Self::mesh_threadgroup_size_is_multiple_of_thread_execution_width].
        #[unsafe(method(setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_mesh_threadgroup_size_is_multiple_of_thread_execution_width(
            &self,
            mesh_threadgroup_size_is_multiple_of_thread_execution_width: bool,
        );

        /// Reserves storage for the object-to-mesh stage payload.
        ///
        /// This property determines the size, in bytes, of the buffer you indicate via the Metal Shading Language `[[payload]]`
        /// attribute in the object and mesh shader functions of the mesh render pipeline.
        ///
        /// If this value is `0`, Metal derives the size from the (dereferenced) type you declare for the payload in the object
        /// shader function. If the type is a pointer, Metal reserves space for a single element.
        ///
        /// The default value is `0`.
        #[unsafe(method(payloadMemoryLength))]
        #[unsafe(method_family = none)]
        pub fn payload_memory_length(&self) -> usize;

        /// Setter for [`payload_memory_length`][Self::payload_memory_length].
        #[unsafe(method(setPayloadMemoryLength:))]
        #[unsafe(method_family = none)]
        pub fn set_payload_memory_length(
            &self,
            payload_memory_length: usize,
        );

        /// Controls the largest number of threads the pipeline state can execute when the object stage of a mesh
        /// render pipeline you create from this descriptor dispatches its mesh stage.
        ///
        /// This number represents the maximum size of the product of the components of the parameter you pass to Metal
        /// Shading Language's built-in function `mesh_grid_properties::set_threadgroups_per_grid`.
        ///
        /// The default value of this property is `0`, which indicates that the Metal Shading Language attribute
        /// `[[max_total_threadgroups_per_mesh_grid(N)]]` you attach to the pipeline's mesh shader function determines
        /// the value of this property.
        ///
        /// When you specify both the `[[max_total_threadgroups_per_mesh_grid(N)]]` attribute and this property, you are
        /// responsible for making sure these values match.
        ///
        /// Additionally, you are responsible for ensuring this value doesn't exceed the "maximum threads per mesh grid"
        /// device limit documented in the "Metal Feature Set Tables" PDF:
        /// <https://developer.apple.com/metal/Metal-Feature-Set-Tables.pdf>.
        #[unsafe(method(maxTotalThreadgroupsPerMeshGrid))]
        #[unsafe(method_family = none)]
        pub fn max_total_threadgroups_per_mesh_grid(&self) -> usize;

        /// Setter for [`max_total_threadgroups_per_mesh_grid`][Self::max_total_threadgroups_per_mesh_grid].
        #[unsafe(method(setMaxTotalThreadgroupsPerMeshGrid:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threadgroups_per_mesh_grid(
            &self,
            max_total_threadgroups_per_mesh_grid: usize,
        );

        /// Sets number of samples this pipeline applies for each fragment.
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

        /// Indicates whether to read and use the alpha channel fragment output of color attachments to compute a sample coverage mask.
        #[unsafe(method(alphaToCoverageState))]
        #[unsafe(method_family = none)]
        pub fn alpha_to_coverage_state(&self) -> MTL4AlphaToCoverageState;

        /// Setter for [`alpha_to_coverage_state`][Self::alpha_to_coverage_state].
        #[unsafe(method(setAlphaToCoverageState:))]
        #[unsafe(method_family = none)]
        pub fn set_alpha_to_coverage_state(
            &self,
            alpha_to_coverage_state: MTL4AlphaToCoverageState,
        );

        /// Indicates whether the pipeline forces alpha channel values of color attachments to the largest representable value.
        #[unsafe(method(alphaToOneState))]
        #[unsafe(method_family = none)]
        pub fn alpha_to_one_state(&self) -> MTL4AlphaToOneState;

        /// Setter for [`alpha_to_one_state`][Self::alpha_to_one_state].
        #[unsafe(method(setAlphaToOneState:))]
        #[unsafe(method_family = none)]
        pub fn set_alpha_to_one_state(
            &self,
            alpha_to_one_state: MTL4AlphaToOneState,
        );

        /// Determines whether the pipeline rasterizes primitives.
        ///
        /// Defaults to `true`. Set it to `false` when you don't provide a fragment shader function through
        /// [`fragment_function_descriptor`][Self::fragment_function_descriptor].
        #[unsafe(method(isRasterizationEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_rasterization_enabled(&self) -> bool;

        /// Setter for [`is_rasterization_enabled`][Self::is_rasterization_enabled].
        #[unsafe(method(setRasterizationEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_rasterization_enabled(
            &self,
            rasterization_enabled: bool,
        );

        /// Determines the maximum value you can pass as the pipeline's amplification count.
        ///
        /// This property controls the maximum count you pass to [`MTL4RenderCommandEncoderExt::set_vertex_amplification_count`]
        /// when using vertex amplification with this pipeline.
        #[unsafe(method(maxVertexAmplificationCount))]
        #[unsafe(method_family = none)]
        pub fn max_vertex_amplification_count(&self) -> usize;

        /// Setter for [`max_vertex_amplification_count`][Self::max_vertex_amplification_count].
        #[unsafe(method(setMaxVertexAmplificationCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_vertex_amplification_count(
            &self,
            max_vertex_amplification_count: usize,
        );

        /// Accesses an array containing descriptions of the color attachments this pipeline writes to.
        #[unsafe(method(colorAttachments))]
        #[unsafe(method_family = none)]
        pub fn color_attachments(&self) -> Retained<MTL4RenderPipelineColorAttachmentDescriptorArray>;

        /// Provides static linking information for the object stage of the render pipeline.
        ///
        /// Use this property to link extra shader functions to the object stage of the render pipeline.
        #[unsafe(method(objectStaticLinkingDescriptor))]
        #[unsafe(method_family = none)]
        pub fn object_static_linking_descriptor(&self) -> Retained<MTL4StaticLinkingDescriptor>;

        /// Setter for [`object_static_linking_descriptor`][Self::object_static_linking_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        /// Passing `None` resets it to a default descriptor.
        #[unsafe(method(setObjectStaticLinkingDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_object_static_linking_descriptor(
            &self,
            object_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        );

        /// Provides static linking information for the mesh stage of the render pipeline.
        ///
        /// Use this property to link extra shader functions to the mesh stage of the render pipeline.
        #[unsafe(method(meshStaticLinkingDescriptor))]
        #[unsafe(method_family = none)]
        pub fn mesh_static_linking_descriptor(&self) -> Retained<MTL4StaticLinkingDescriptor>;

        /// Setter for [`mesh_static_linking_descriptor`][Self::mesh_static_linking_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        /// Passing `None` resets it to a default descriptor.
        #[unsafe(method(setMeshStaticLinkingDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_mesh_static_linking_descriptor(
            &self,
            mesh_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        );

        /// Provides static linking information for the fragment stage of the render pipeline.
        ///
        /// Use this property to link extra shader functions to the fragment stage of the render pipeline.
        #[unsafe(method(fragmentStaticLinkingDescriptor))]
        #[unsafe(method_family = none)]
        pub fn fragment_static_linking_descriptor(&self) -> Retained<MTL4StaticLinkingDescriptor>;

        /// Setter for [`fragment_static_linking_descriptor`][Self::fragment_static_linking_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        /// Passing `None` resets it to a default descriptor.
        #[unsafe(method(setFragmentStaticLinkingDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_fragment_static_linking_descriptor(
            &self,
            fragment_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        );

        /// Indicates whether you can use the render pipeline to create new pipelines by adding binary functions to the object
        /// shader function’s callable functions list.
        #[unsafe(method(supportObjectBinaryLinking))]
        #[unsafe(method_family = none)]
        pub fn support_object_binary_linking(&self) -> bool;

        /// Setter for [`support_object_binary_linking`][Self::support_object_binary_linking].
        #[unsafe(method(setSupportObjectBinaryLinking:))]
        #[unsafe(method_family = none)]
        pub fn set_support_object_binary_linking(
            &self,
            support_object_binary_linking: bool,
        );

        /// Indicates whether you can use the render pipeline to create new pipelines by adding binary functions to the mesh
        /// shader function’s callable functions list.
        #[unsafe(method(supportMeshBinaryLinking))]
        #[unsafe(method_family = none)]
        pub fn support_mesh_binary_linking(&self) -> bool;

        /// Setter for [`support_mesh_binary_linking`][Self::support_mesh_binary_linking].
        #[unsafe(method(setSupportMeshBinaryLinking:))]
        #[unsafe(method_family = none)]
        pub fn set_support_mesh_binary_linking(
            &self,
            support_mesh_binary_linking: bool,
        );

        /// Indicates whether you can use the render pipeline to create new pipelines by adding binary functions to the fragment
        /// shader function’s callable functions list.
        #[unsafe(method(supportFragmentBinaryLinking))]
        #[unsafe(method_family = none)]
        pub fn support_fragment_binary_linking(&self) -> bool;

        /// Setter for [`support_fragment_binary_linking`][Self::support_fragment_binary_linking].
        #[unsafe(method(setSupportFragmentBinaryLinking:))]
        #[unsafe(method_family = none)]
        pub fn set_support_fragment_binary_linking(
            &self,
            support_fragment_binary_linking: bool,
        );

        /// Sets the logical-to-physical rendering remap state.
        ///
        /// Use this property to assign how a [`MTL4RenderCommandEncoder`] instance maps the output of your fragment shader to
        /// physical color attachments.
        #[unsafe(method(colorAttachmentMappingState))]
        #[unsafe(method_family = none)]
        pub fn color_attachment_mapping_state(&self) -> MTL4LogicalToPhysicalColorAttachmentMappingState;

        /// Setter for [`color_attachment_mapping_state`][Self::color_attachment_mapping_state].
        #[unsafe(method(setColorAttachmentMappingState:))]
        #[unsafe(method_family = none)]
        pub fn set_color_attachment_mapping_state(
            &self,
            color_attachment_mapping_state: MTL4LogicalToPhysicalColorAttachmentMappingState,
        );

        /// Indicates whether the pipeline supports indirect command buffers.
        #[unsafe(method(supportIndirectCommandBuffers))]
        #[unsafe(method_family = none)]
        pub fn support_indirect_command_buffers(&self) -> MTL4IndirectCommandBufferSupportState;

        /// Setter for [`support_indirect_command_buffers`][Self::support_indirect_command_buffers].
        #[unsafe(method(setSupportIndirectCommandBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_support_indirect_command_buffers(
            &self,
            support_indirect_command_buffers: MTL4IndirectCommandBufferSupportState,
        );

        /// Resets this descriptor to its default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4MeshRenderPipelineDescriptor {
    extern_methods!(
        /// Initializes a newly allocated instance with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an instance with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4MeshRenderPipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<&MTL4PipelineOptions>,
        label: Option<&str>,
        object_function_descriptor: Option<&MTL4FunctionDescriptor>,
        mesh_function_descriptor: Option<&MTL4FunctionDescriptor>,
        fragment_function_descriptor: Option<&MTL4FunctionDescriptor>,
        max_total_threads_per_object_threadgroup: Option<usize>,
        max_total_threads_per_mesh_threadgroup: Option<usize>,
        required_threads_per_object_threadgroup: Option<MTLSize>,
        required_threads_per_mesh_threadgroup: Option<MTLSize>,
        object_threadgroup_size_is_multiple_of_thread_execution_width: Option<bool>,
        mesh_threadgroup_size_is_multiple_of_thread_execution_width: Option<bool>,
        payload_memory_length: Option<usize>,
        max_total_threadgroups_per_mesh_grid: Option<usize>,
        raster_sample_count: Option<usize>,
        alpha_to_coverage_state: Option<MTL4AlphaToCoverageState>,
        alpha_to_one_state: Option<MTL4AlphaToOneState>,
        rasterization_enabled: Option<bool>,
        max_vertex_amplification_count: Option<usize>,
        object_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        mesh_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        fragment_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        support_object_binary_linking: Option<bool>,
        support_mesh_binary_linking: Option<bool>,
        support_fragment_binary_linking: Option<bool>,
        color_attachment_mapping_state: Option<MTL4LogicalToPhysicalColorAttachmentMappingState>,
        support_indirect_command_buffers: Option<MTL4IndirectCommandBufferSupportState>,
        color_attachments: Option<&[&MTL4RenderPipelineColorAttachmentDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(Some(options));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(object_function_descriptor) = object_function_descriptor {
            descriptor.set_object_function_descriptor(Some(object_function_descriptor));
        }
        if let Some(mesh_function_descriptor) = mesh_function_descriptor {
            descriptor.set_mesh_function_descriptor(Some(mesh_function_descriptor));
        }
        if let Some(fragment_function_descriptor) = fragment_function_descriptor {
            descriptor.set_fragment_function_descriptor(Some(fragment_function_descriptor));
        }
        if let Some(max_total_threads_per_object_threadgroup) = max_total_threads_per_object_threadgroup {
            descriptor.set_max_total_threads_per_object_threadgroup(max_total_threads_per_object_threadgroup);
        }
        if let Some(max_total_threads_per_mesh_threadgroup) = max_total_threads_per_mesh_threadgroup {
            descriptor.set_max_total_threads_per_mesh_threadgroup(max_total_threads_per_mesh_threadgroup);
        }
        if let Some(required_threads_per_object_threadgroup) = required_threads_per_object_threadgroup {
            descriptor.set_required_threads_per_object_threadgroup(required_threads_per_object_threadgroup);
        }
        if let Some(required_threads_per_mesh_threadgroup) = required_threads_per_mesh_threadgroup {
            descriptor.set_required_threads_per_mesh_threadgroup(required_threads_per_mesh_threadgroup);
        }
        if let Some(object_threadgroup_size_is_multiple_of_thread_execution_width) =
            object_threadgroup_size_is_multiple_of_thread_execution_width
        {
            descriptor.set_object_threadgroup_size_is_multiple_of_thread_execution_width(
                object_threadgroup_size_is_multiple_of_thread_execution_width,
            );
        }
        if let Some(mesh_threadgroup_size_is_multiple_of_thread_execution_width) =
            mesh_threadgroup_size_is_multiple_of_thread_execution_width
        {
            descriptor.set_mesh_threadgroup_size_is_multiple_of_thread_execution_width(
                mesh_threadgroup_size_is_multiple_of_thread_execution_width,
            );
        }
        if let Some(payload_memory_length) = payload_memory_length {
            descriptor.set_payload_memory_length(payload_memory_length);
        }
        if let Some(max_total_threadgroups_per_mesh_grid) = max_total_threadgroups_per_mesh_grid {
            descriptor.set_max_total_threadgroups_per_mesh_grid(max_total_threadgroups_per_mesh_grid);
        }
        if let Some(raster_sample_count) = raster_sample_count {
            descriptor.set_raster_sample_count(raster_sample_count);
        }
        if let Some(alpha_to_coverage_state) = alpha_to_coverage_state {
            descriptor.set_alpha_to_coverage_state(alpha_to_coverage_state);
        }
        if let Some(alpha_to_one_state) = alpha_to_one_state {
            descriptor.set_alpha_to_one_state(alpha_to_one_state);
        }
        if let Some(rasterization_enabled) = rasterization_enabled {
            descriptor.set_rasterization_enabled(rasterization_enabled);
        }
        if let Some(max_vertex_amplification_count) = max_vertex_amplification_count {
            descriptor.set_max_vertex_amplification_count(max_vertex_amplification_count);
        }
        if let Some(object_static_linking_descriptor) = object_static_linking_descriptor {
            descriptor.set_object_static_linking_descriptor(Some(object_static_linking_descriptor));
        }
        if let Some(mesh_static_linking_descriptor) = mesh_static_linking_descriptor {
            descriptor.set_mesh_static_linking_descriptor(Some(mesh_static_linking_descriptor));
        }
        if let Some(fragment_static_linking_descriptor) = fragment_static_linking_descriptor {
            descriptor.set_fragment_static_linking_descriptor(Some(fragment_static_linking_descriptor));
        }
        if let Some(support_object_binary_linking) = support_object_binary_linking {
            descriptor.set_support_object_binary_linking(support_object_binary_linking);
        }
        if let Some(support_mesh_binary_linking) = support_mesh_binary_linking {
            descriptor.set_support_mesh_binary_linking(support_mesh_binary_linking);
        }
        if let Some(support_fragment_binary_linking) = support_fragment_binary_linking {
            descriptor.set_support_fragment_binary_linking(support_fragment_binary_linking);
        }
        if let Some(color_attachment_mapping_state) = color_attachment_mapping_state {
            descriptor.set_color_attachment_mapping_state(color_attachment_mapping_state);
        }
        if let Some(support_indirect_command_buffers) = support_indirect_command_buffers {
            descriptor.set_support_indirect_command_buffers(support_indirect_command_buffers);
        }
        if let Some(color_attachments) = color_attachments {
            for (index, color_attachment) in color_attachments.iter().enumerate() {
                descriptor.color_attachments().set(index, Some(color_attachment));
            }
        }
        descriptor
    }
}
