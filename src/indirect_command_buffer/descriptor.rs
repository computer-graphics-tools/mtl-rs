use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLIndirectCommandType;

extern_class!(
    /// The limits and features of an indirect command buffer.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectcommandbufferdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLIndirectCommandBufferDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLIndirectCommandBufferDescriptor {}
);

unsafe impl CopyingHelper for MTLIndirectCommandBufferDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLIndirectCommandBufferDescriptor {}
);

impl MTLIndirectCommandBufferDescriptor {
    extern_methods!(
        /// A bit field of the command types that can be encoded.
        ///
        /// Dispatch command types cannot be mixed with any other command type.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+
        #[unsafe(method(commandTypes))]
        #[unsafe(method_family = none)]
        pub fn command_types(&self) -> MTLIndirectCommandType;

        /// Sets [`command_types`](Self::command_types).
        #[unsafe(method(setCommandTypes:))]
        #[unsafe(method_family = none)]
        pub fn set_command_types(
            &self,
            command_types: MTLIndirectCommandType,
        );

        /// Whether the render or compute pipeline is inherited from the encoder.
        ///
        /// Availability: macOS 10.14+, iOS 13.0+
        #[unsafe(method(inheritPipelineState))]
        #[unsafe(method_family = none)]
        pub fn inherit_pipeline_state(&self) -> bool;

        /// Sets [`inherit_pipeline_state`](Self::inherit_pipeline_state).
        #[unsafe(method(setInheritPipelineState:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_pipeline_state(
            &self,
            inherit_pipeline_state: bool,
        );

        /// Whether commands inherit their buffer arguments from the encoder instead of setting them.
        #[unsafe(method(inheritBuffers))]
        #[unsafe(method_family = none)]
        pub fn inherit_buffers(&self) -> bool;

        /// Sets [`inherit_buffers`](Self::inherit_buffers).
        #[unsafe(method(setInheritBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_buffers(
            &self,
            inherit_buffers: bool,
        );

        /// Whether the indirect command buffer inherits the depth stencil state from the encoder.
        ///
        /// Defaults to `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(inheritDepthStencilState))]
        #[unsafe(method_family = none)]
        pub fn inherit_depth_stencil_state(&self) -> bool;

        /// Sets [`inherit_depth_stencil_state`](Self::inherit_depth_stencil_state).
        #[unsafe(method(setInheritDepthStencilState:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_depth_stencil_state(
            &self,
            inherit: bool,
        );

        /// Whether the indirect command buffer inherits the depth bias from the encoder.
        ///
        /// Defaults to `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(inheritDepthBias))]
        #[unsafe(method_family = none)]
        pub fn inherit_depth_bias(&self) -> bool;

        /// Sets [`inherit_depth_bias`](Self::inherit_depth_bias).
        #[unsafe(method(setInheritDepthBias:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_depth_bias(
            &self,
            inherit: bool,
        );

        /// Whether the indirect command buffer inherits the depth clip mode from the encoder.
        ///
        /// Defaults to `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(inheritDepthClipMode))]
        #[unsafe(method_family = none)]
        pub fn inherit_depth_clip_mode(&self) -> bool;

        /// Sets [`inherit_depth_clip_mode`](Self::inherit_depth_clip_mode).
        #[unsafe(method(setInheritDepthClipMode:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_depth_clip_mode(
            &self,
            inherit: bool,
        );

        /// Whether the indirect command buffer inherits the cull mode from the encoder.
        ///
        /// Defaults to `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(inheritCullMode))]
        #[unsafe(method_family = none)]
        pub fn inherit_cull_mode(&self) -> bool;

        /// Sets [`inherit_cull_mode`](Self::inherit_cull_mode).
        #[unsafe(method(setInheritCullMode:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_cull_mode(
            &self,
            inherit: bool,
        );

        /// Whether the indirect command buffer inherits the front-facing winding from the encoder.
        ///
        /// Defaults to `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(inheritFrontFacingWinding))]
        #[unsafe(method_family = none)]
        pub fn inherit_front_facing_winding(&self) -> bool;

        /// Sets [`inherit_front_facing_winding`](Self::inherit_front_facing_winding).
        #[unsafe(method(setInheritFrontFacingWinding:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_front_facing_winding(
            &self,
            inherit: bool,
        );

        /// Whether the indirect command buffer inherits the triangle fill mode from the encoder.
        ///
        /// Defaults to `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(inheritTriangleFillMode))]
        #[unsafe(method_family = none)]
        pub fn inherit_triangle_fill_mode(&self) -> bool;

        /// Sets [`inherit_triangle_fill_mode`](Self::inherit_triangle_fill_mode).
        #[unsafe(method(setInheritTriangleFillMode:))]
        #[unsafe(method_family = none)]
        pub fn set_inherit_triangle_fill_mode(
            &self,
            inherit: bool,
        );

        /// The maximum bind index of vertex argument buffers that each command can set.
        #[unsafe(method(maxVertexBufferBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_vertex_buffer_bind_count(&self) -> usize;

        /// Sets [`max_vertex_buffer_bind_count`](Self::max_vertex_buffer_bind_count).
        #[unsafe(method(setMaxVertexBufferBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_vertex_buffer_bind_count(
            &self,
            count: usize,
        );

        /// The maximum bind index of fragment argument buffers that each command can set.
        #[unsafe(method(maxFragmentBufferBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_fragment_buffer_bind_count(&self) -> usize;

        /// Sets [`max_fragment_buffer_bind_count`](Self::max_fragment_buffer_bind_count).
        #[unsafe(method(setMaxFragmentBufferBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_fragment_buffer_bind_count(
            &self,
            count: usize,
        );

        /// The maximum bind index of kernel (or tile) argument buffers that each command can set.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        #[unsafe(method(maxKernelBufferBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_kernel_buffer_bind_count(&self) -> usize;

        /// Sets [`max_kernel_buffer_bind_count`](Self::max_kernel_buffer_bind_count).
        #[unsafe(method(setMaxKernelBufferBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_kernel_buffer_bind_count(
            &self,
            count: usize,
        );

        /// The maximum bind index of kernel (or tile) threadgroup memory that each command can set.
        ///
        /// Defaults to 31.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(maxKernelThreadgroupMemoryBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_kernel_threadgroup_memory_bind_count(&self) -> usize;

        /// Sets [`max_kernel_threadgroup_memory_bind_count`](Self::max_kernel_threadgroup_memory_bind_count).
        #[unsafe(method(setMaxKernelThreadgroupMemoryBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_kernel_threadgroup_memory_bind_count(
            &self,
            count: usize,
        );

        /// The maximum bind index of object stage buffers that each render command can set.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(maxObjectBufferBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_object_buffer_bind_count(&self) -> usize;

        /// Sets [`max_object_buffer_bind_count`](Self::max_object_buffer_bind_count).
        #[unsafe(method(setMaxObjectBufferBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_object_buffer_bind_count(
            &self,
            count: usize,
        );

        /// The maximum bind index of mesh stage buffers that each render command can set.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(maxMeshBufferBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_mesh_buffer_bind_count(&self) -> usize;

        /// Sets [`max_mesh_buffer_bind_count`](Self::max_mesh_buffer_bind_count).
        #[unsafe(method(setMaxMeshBufferBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_mesh_buffer_bind_count(
            &self,
            count: usize,
        );

        /// The maximum bind index of object threadgroup memory that each render command can set.
        ///
        /// Defaults to 0.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(maxObjectThreadgroupMemoryBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_object_threadgroup_memory_bind_count(&self) -> usize;

        /// Sets [`max_object_threadgroup_memory_bind_count`](Self::max_object_threadgroup_memory_bind_count).
        #[unsafe(method(setMaxObjectThreadgroupMemoryBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_object_threadgroup_memory_bind_count(
            &self,
            count: usize,
        );

        /// Whether the render or compute commands can use ray tracing. Defaults to `false`.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(supportRayTracing))]
        #[unsafe(method_family = none)]
        pub fn support_ray_tracing(&self) -> bool;

        /// Sets [`support_ray_tracing`](Self::support_ray_tracing).
        #[unsafe(method(setSupportRayTracing:))]
        #[unsafe(method_family = none)]
        pub fn set_support_ray_tracing(
            &self,
            support: bool,
        );

        /// Whether pipelines with a buffer layout stride of
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC) can be bound.
        ///
        /// Enables the attribute-stride variants of
        /// [`MTLIndirectRenderCommand::set_vertex_buffer_with_attribute_stride`](crate::MTLIndirectRenderCommand::set_vertex_buffer_with_attribute_stride)
        /// and
        /// [`MTLIndirectComputeCommand::set_kernel_buffer_with_attribute_stride`](crate::MTLIndirectComputeCommand::set_kernel_buffer_with_attribute_stride).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(supportDynamicAttributeStride))]
        #[unsafe(method_family = none)]
        pub fn support_dynamic_attribute_stride(&self) -> bool;

        /// Sets [`support_dynamic_attribute_stride`](Self::support_dynamic_attribute_stride).
        #[unsafe(method(setSupportDynamicAttributeStride:))]
        #[unsafe(method_family = none)]
        pub fn set_support_dynamic_attribute_stride(
            &self,
            support: bool,
        );

        /// Whether the indirect command buffer supports color attachment mapping.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(supportColorAttachmentMapping))]
        #[unsafe(method_family = none)]
        pub fn support_color_attachment_mapping(&self) -> bool;

        /// Sets [`support_color_attachment_mapping`](Self::support_color_attachment_mapping).
        #[unsafe(method(setSupportColorAttachmentMapping:))]
        #[unsafe(method_family = none)]
        pub fn set_support_color_attachment_mapping(
            &self,
            support: bool,
        );
    );
}

impl MTLIndirectCommandBufferDescriptor {
    extern_methods!(
        /// Initializes a newly allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLIndirectCommandBufferDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        command_types: Option<MTLIndirectCommandType>,
        inherit_pipeline_state: Option<bool>,
        inherit_buffers: Option<bool>,
        inherit_depth_stencil_state: Option<bool>,
        inherit_depth_bias: Option<bool>,
        inherit_depth_clip_mode: Option<bool>,
        inherit_cull_mode: Option<bool>,
        inherit_front_facing_winding: Option<bool>,
        inherit_triangle_fill_mode: Option<bool>,
        max_vertex_buffer_bind_count: Option<usize>,
        max_fragment_buffer_bind_count: Option<usize>,
        max_kernel_buffer_bind_count: Option<usize>,
        max_kernel_threadgroup_memory_bind_count: Option<usize>,
        max_object_buffer_bind_count: Option<usize>,
        max_mesh_buffer_bind_count: Option<usize>,
        max_object_threadgroup_memory_bind_count: Option<usize>,
        support_ray_tracing: Option<bool>,
        support_dynamic_attribute_stride: Option<bool>,
        support_color_attachment_mapping: Option<bool>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(command_types) = command_types {
            descriptor.set_command_types(command_types);
        }
        if let Some(inherit_pipeline_state) = inherit_pipeline_state {
            descriptor.set_inherit_pipeline_state(inherit_pipeline_state);
        }
        if let Some(inherit_buffers) = inherit_buffers {
            descriptor.set_inherit_buffers(inherit_buffers);
        }
        if let Some(inherit_depth_stencil_state) = inherit_depth_stencil_state {
            descriptor.set_inherit_depth_stencil_state(inherit_depth_stencil_state);
        }
        if let Some(inherit_depth_bias) = inherit_depth_bias {
            descriptor.set_inherit_depth_bias(inherit_depth_bias);
        }
        if let Some(inherit_depth_clip_mode) = inherit_depth_clip_mode {
            descriptor.set_inherit_depth_clip_mode(inherit_depth_clip_mode);
        }
        if let Some(inherit_cull_mode) = inherit_cull_mode {
            descriptor.set_inherit_cull_mode(inherit_cull_mode);
        }
        if let Some(inherit_front_facing_winding) = inherit_front_facing_winding {
            descriptor.set_inherit_front_facing_winding(inherit_front_facing_winding);
        }
        if let Some(inherit_triangle_fill_mode) = inherit_triangle_fill_mode {
            descriptor.set_inherit_triangle_fill_mode(inherit_triangle_fill_mode);
        }
        if let Some(max_vertex_buffer_bind_count) = max_vertex_buffer_bind_count {
            descriptor.set_max_vertex_buffer_bind_count(max_vertex_buffer_bind_count);
        }
        if let Some(max_fragment_buffer_bind_count) = max_fragment_buffer_bind_count {
            descriptor.set_max_fragment_buffer_bind_count(max_fragment_buffer_bind_count);
        }
        if let Some(max_kernel_buffer_bind_count) = max_kernel_buffer_bind_count {
            descriptor.set_max_kernel_buffer_bind_count(max_kernel_buffer_bind_count);
        }
        if let Some(max_kernel_threadgroup_memory_bind_count) = max_kernel_threadgroup_memory_bind_count {
            descriptor.set_max_kernel_threadgroup_memory_bind_count(max_kernel_threadgroup_memory_bind_count);
        }
        if let Some(max_object_buffer_bind_count) = max_object_buffer_bind_count {
            descriptor.set_max_object_buffer_bind_count(max_object_buffer_bind_count);
        }
        if let Some(max_mesh_buffer_bind_count) = max_mesh_buffer_bind_count {
            descriptor.set_max_mesh_buffer_bind_count(max_mesh_buffer_bind_count);
        }
        if let Some(max_object_threadgroup_memory_bind_count) = max_object_threadgroup_memory_bind_count {
            descriptor.set_max_object_threadgroup_memory_bind_count(max_object_threadgroup_memory_bind_count);
        }
        if let Some(support_ray_tracing) = support_ray_tracing {
            descriptor.set_support_ray_tracing(support_ray_tracing);
        }
        if let Some(support_dynamic_attribute_stride) = support_dynamic_attribute_stride {
            descriptor.set_support_dynamic_attribute_stride(support_dynamic_attribute_stride);
        }
        if let Some(support_color_attachment_mapping) = support_color_attachment_mapping {
            descriptor.set_support_color_attachment_mapping(support_color_attachment_mapping);
        }
        descriptor
    }
}
