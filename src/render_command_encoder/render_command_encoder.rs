use core::{ffi::c_void, ops::Range};

use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};
use objc2_foundation::NSRange;

use crate::{
    MTLAccelerationStructure, MTLBarrierScope, MTLBuffer, MTLCommandEncoder, MTLCounterSampleBuffer, MTLCullMode,
    MTLDepthClipMode, MTLDepthStencilState, MTLFence, MTLHeap, MTLIndexType, MTLIndirectCommandBuffer,
    MTLIntersectionFunctionTable, MTLLogicalToPhysicalColorAttachmentMap, MTLPrimitiveType, MTLRenderPipelineState,
    MTLRenderStages, MTLResource, MTLResourceUsage, MTLSamplerState, MTLScissorRect, MTLSize, MTLStoreAction,
    MTLStoreActionOptions, MTLTexture, MTLTriangleFillMode, MTLVertexAmplificationViewMapping, MTLViewport,
    MTLVisibilityResultMode, MTLVisibleFunctionTable, MTLWinding,
    util::{checked_range, opt_ref_slice_as_ptr, ref_slice_as_ptr},
};

extern_protocol!(
    /// A container for graphics rendering state and the code that translates that state into commands the device
    /// can execute.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrendercommandencoder?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be Objective-C objects that conform to Apple's
    /// `MTLRenderCommandEncoder` protocol.
    pub unsafe trait MTLRenderCommandEncoder: MTLCommandEncoder {
        /// Sets the current render pipeline state object.
        #[unsafe(method(setRenderPipelineState:))]
        #[unsafe(method_family = none)]
        fn set_render_pipeline_state(
            &self,
            pipeline_state: &ProtocolObject<dyn MTLRenderPipelineState>,
        );

        /// Sets a global buffer for all vertex shaders at the given bind point index.
        #[unsafe(method(setVertexBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Sets the offset within the current global buffer for all vertex shaders at the given bind point index.
        ///
        /// Availability: macOS 10.11+, iOS 8.3+
        #[unsafe(method(setVertexBufferOffset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_buffer_offset(
            &self,
            offset: usize,
            index: usize,
        );

        /// Sets a vertex buffer at the given index with the provided offset and stride.
        ///
        /// Only call this when the buffer index is part of the vertex descriptor and its stride is
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setVertexBuffer:offset:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_buffer_with_attribute_stride(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            attribute_stride: usize,
            index: usize,
        );

        /// Sets the offset and stride of the vertex buffer at the given index.
        ///
        /// Only call this when the buffer index is part of the vertex descriptor and its stride is
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setVertexBufferOffset:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_buffer_offset_with_attribute_stride(
            &self,
            offset: usize,
            attribute_stride: usize,
            index: usize,
        );

        /// Sets a global texture for all vertex shaders at the given bind point index.
        #[unsafe(method(setVertexTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_texture(
            &self,
            texture: Option<&ProtocolObject<dyn MTLTexture>>,
            index: usize,
        );

        /// Sets a global sampler for all vertex shaders at the given bind point index.
        #[unsafe(method(setVertexSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_sampler_state(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            index: usize,
        );

        /// Sets a global sampler with LOD clamps for all vertex shaders at the given bind point index.
        #[unsafe(method(setVertexSamplerState:lodMinClamp:lodMaxClamp:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_sampler_state_with_lod(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            lod_min_clamp: f32,
            lod_max_clamp: f32,
            index: usize,
        );

        /// Sets a global visible function table for all vertex shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setVertexVisibleFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_visible_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global intersection function table for all vertex shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setVertexIntersectionFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_intersection_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global acceleration structure for all vertex shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setVertexAccelerationStructure:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_acceleration_structure(
            &self,
            acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            buffer_index: usize,
        );

        /// Sets the viewport, which transforms vertices from normalized device coordinates to window coordinates.
        ///
        /// Fragments that lie outside of the viewport are clipped, and optionally clamped for fragments outside of
        /// `znear`/`zfar`.
        #[unsafe(method(setViewport:))]
        #[unsafe(method_family = none)]
        fn set_viewport(
            &self,
            viewport: MTLViewport,
        );

        /// Sets the winding order of front-facing primitives.
        #[unsafe(method(setFrontFacingWinding:))]
        #[unsafe(method_family = none)]
        fn set_front_facing_winding(
            &self,
            winding: MTLWinding,
        );

        /// Controls whether primitives are culled when front facing, back facing, or not culled at all.
        #[unsafe(method(setCullMode:))]
        #[unsafe(method_family = none)]
        fn set_cull_mode(
            &self,
            cull_mode: MTLCullMode,
        );

        /// Controls what is done with fragments outside of the near or far planes.
        ///
        /// Availability: macOS 10.11+, iOS 11.0+
        #[unsafe(method(setDepthClipMode:))]
        #[unsafe(method_family = none)]
        fn set_depth_clip_mode(
            &self,
            mode: MTLDepthClipMode,
        );

        /// Sets the depth bias, slope scale, and clamp.
        #[unsafe(method(setDepthBias:slopeScale:clamp:))]
        #[unsafe(method_family = none)]
        fn set_depth_bias(
            &self,
            depth_bias: f32,
            slope_scale: f32,
            clamp: f32,
        );

        /// Configures the minimum and maximum bounds for depth bounds testing.
        ///
        /// The encoder disables depth bounds testing by default, and also whenever `min_bound` is `0.0` and
        /// `max_bound` is `1.0`. Both bounds must be within `[0.0, 1.0]`, and `min_bound` must be less than or equal
        /// to `max_bound`. Testing discards fragments whose stored depth is less than `min_bound` or greater than
        /// `max_bound`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setDepthTestMinBound:maxBound:))]
        #[unsafe(method_family = none)]
        fn set_depth_test_bounds(
            &self,
            min_bound: f32,
            max_bound: f32,
        );

        /// Specifies a rectangle for a fragment scissor test; all fragments outside of it are discarded.
        #[unsafe(method(setScissorRect:))]
        #[unsafe(method_family = none)]
        fn set_scissor_rect(
            &self,
            rect: MTLScissorRect,
        );

        /// Sets how to rasterize triangle and triangle strip primitives.
        #[unsafe(method(setTriangleFillMode:))]
        #[unsafe(method_family = none)]
        fn set_triangle_fill_mode(
            &self,
            mode: MTLTriangleFillMode,
        );

        /// Sets a global buffer for all fragment shaders at the given bind point index.
        #[unsafe(method(setFragmentBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Sets the offset within the current global buffer for all fragment shaders at the given bind point index.
        ///
        /// Availability: macOS 10.11+, iOS 8.3+
        #[unsafe(method(setFragmentBufferOffset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_buffer_offset(
            &self,
            offset: usize,
            index: usize,
        );

        /// Sets a global texture for all fragment shaders at the given bind point index.
        #[unsafe(method(setFragmentTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_texture(
            &self,
            texture: Option<&ProtocolObject<dyn MTLTexture>>,
            index: usize,
        );

        /// Sets a global sampler for all fragment shaders at the given bind point index.
        #[unsafe(method(setFragmentSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_sampler_state(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            index: usize,
        );

        /// Sets a global sampler with LOD clamps for all fragment shaders at the given bind point index.
        #[unsafe(method(setFragmentSamplerState:lodMinClamp:lodMaxClamp:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_sampler_state_with_lod(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            lod_min_clamp: f32,
            lod_max_clamp: f32,
            index: usize,
        );

        /// Sets a global visible function table for all fragment shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setFragmentVisibleFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_visible_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global intersection function table for all fragment shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setFragmentIntersectionFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_intersection_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global acceleration structure for all fragment shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setFragmentAccelerationStructure:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_acceleration_structure(
            &self,
            acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            buffer_index: usize,
        );

        /// Sets the constant blend color used across all blending on all render targets.
        #[unsafe(method(setBlendColorRed:green:blue:alpha:))]
        #[unsafe(method_family = none)]
        fn set_blend_color(
            &self,
            red: f32,
            green: f32,
            blue: f32,
            alpha: f32,
        );

        /// Sets the depth and stencil state object.
        #[unsafe(method(setDepthStencilState:))]
        #[unsafe(method_family = none)]
        fn set_depth_stencil_state(
            &self,
            depth_stencil_state: Option<&ProtocolObject<dyn MTLDepthStencilState>>,
        );

        /// Sets the stencil reference value for both the back and front stencil buffers.
        #[unsafe(method(setStencilReferenceValue:))]
        #[unsafe(method_family = none)]
        fn set_stencil_reference_value(
            &self,
            reference_value: u32,
        );

        /// Sets the stencil reference value for the front and back stencil buffers independently.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(setStencilFrontReferenceValue:backReferenceValue:))]
        #[unsafe(method_family = none)]
        fn set_stencil_reference_values(
            &self,
            front: u32,
            back: u32,
        );

        /// Monitors whether samples pass the depth and stencil tests.
        ///
        /// `mode` controls whether the counter is disabled or monitors passing samples. `offset` is relative to the
        /// visibility result buffer of the render pass descriptor that created the encoder and must be a multiple
        /// of 8.
        #[unsafe(method(setVisibilityResultMode:offset:))]
        #[unsafe(method_family = none)]
        fn set_visibility_result_mode(
            &self,
            mode: MTLVisibilityResultMode,
            offset: usize,
        );

        /// Finalizes the store action of a color attachment created with [`MTLStoreAction::UNKNOWN`].
        ///
        /// When the color attachment's store action was [`MTLStoreAction::UNKNOWN`] at encoder creation, call this
        /// before [`end_encoding`](crate::MTLCommandEncoder::end_encoding). `store_action` may be any value other
        /// than [`MTLStoreAction::UNKNOWN`].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setColorStoreAction:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_color_store_action(
            &self,
            store_action: MTLStoreAction,
            color_attachment_index: usize,
        );

        /// Finalizes the store action of a depth attachment created with [`MTLStoreAction::UNKNOWN`].
        ///
        /// Call this before [`end_encoding`](crate::MTLCommandEncoder::end_encoding).
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setDepthStoreAction:))]
        #[unsafe(method_family = none)]
        fn set_depth_store_action(
            &self,
            store_action: MTLStoreAction,
        );

        /// Finalizes the store action of a stencil attachment created with [`MTLStoreAction::UNKNOWN`].
        ///
        /// Call this before [`end_encoding`](crate::MTLCommandEncoder::end_encoding).
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setStencilStoreAction:))]
        #[unsafe(method_family = none)]
        fn set_stencil_store_action(
            &self,
            store_action: MTLStoreAction,
        );

        /// Finalizes the store action options of a color attachment created with [`MTLStoreAction::UNKNOWN`].
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
        #[deprecated(note = "store action options have no effect on Apple Silicon")]
        #[unsafe(method(setColorStoreActionOptions:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_color_store_action_options(
            &self,
            store_action_options: MTLStoreActionOptions,
            color_attachment_index: usize,
        );

        /// Finalizes the store action options of a depth attachment created with [`MTLStoreAction::UNKNOWN`].
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
        #[deprecated(note = "store action options have no effect on Apple Silicon")]
        #[unsafe(method(setDepthStoreActionOptions:))]
        #[unsafe(method_family = none)]
        fn set_depth_store_action_options(
            &self,
            store_action_options: MTLStoreActionOptions,
        );

        /// Finalizes the store action options of a stencil attachment created with [`MTLStoreAction::UNKNOWN`].
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
        #[deprecated(note = "store action options have no effect on Apple Silicon")]
        #[unsafe(method(setStencilStoreActionOptions:))]
        #[unsafe(method_family = none)]
        fn set_stencil_store_action_options(
            &self,
            store_action_options: MTLStoreActionOptions,
        );

        /// Sets a global buffer for all object shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setObjectBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Sets the offset within the current global buffer for all object shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setObjectBufferOffset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_buffer_offset(
            &self,
            offset: usize,
            index: usize,
        );

        /// Sets a global texture for all object shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setObjectTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_texture(
            &self,
            texture: Option<&ProtocolObject<dyn MTLTexture>>,
            index: usize,
        );

        /// Sets a global sampler for all object shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setObjectSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_sampler_state(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            index: usize,
        );

        /// Sets a global sampler with LOD clamps for all object shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setObjectSamplerState:lodMinClamp:lodMaxClamp:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_sampler_state_with_lod(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            lod_min_clamp: f32,
            lod_max_clamp: f32,
            index: usize,
        );

        /// Sets the threadgroup memory byte length at the given binding point for all object shaders.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setObjectThreadgroupMemoryLength:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_threadgroup_memory_length(
            &self,
            length: usize,
            index: usize,
        );

        /// Sets a global buffer for all mesh shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setMeshBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_mesh_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Sets the offset within the current global buffer for all mesh shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setMeshBufferOffset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_mesh_buffer_offset(
            &self,
            offset: usize,
            index: usize,
        );

        /// Sets a global texture for all mesh shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setMeshTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_mesh_texture(
            &self,
            texture: Option<&ProtocolObject<dyn MTLTexture>>,
            index: usize,
        );

        /// Sets a global sampler for all mesh shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setMeshSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_mesh_sampler_state(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            index: usize,
        );

        /// Sets a global sampler with LOD clamps for all mesh shaders at the given bind point index.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setMeshSamplerState:lodMinClamp:lodMaxClamp:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_mesh_sampler_state_with_lod(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            lod_min_clamp: f32,
            lod_max_clamp: f32,
            index: usize,
        );

        /// Enqueues a grid of object (if present) or mesh shader threadgroups.
        ///
        /// The dimensions of the threadgroups and the grid are specified directly. `threadgroups_per_grid` is the
        /// number of threadgroups in the object (if present) or mesh shader grid. `threads_per_object_threadgroup`
        /// is ignored if the pipeline has no object shader.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(drawMeshThreadgroups:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threadgroups(
            &self,
            threadgroups_per_grid: MTLSize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Enqueues a grid of object (if present) or mesh shader threads.
        ///
        /// For object shaders, `threads_per_grid` does not have to be a multiple of the threadgroup size. For mesh
        /// shaders, Metal rounds `threads_per_grid` down to the nearest multiple of `threads_per_mesh_threadgroup` in
        /// each dimension. `threads_per_object_threadgroup` is ignored if the pipeline has no object shader.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(drawMeshThreads:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threads(
            &self,
            threads_per_grid: MTLSize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Enqueues a grid of object (if present) or mesh shader threadgroups whose grid size the GPU reads from a
        /// buffer.
        ///
        /// The GPU reads the grid size, in threadgroups, from `indirect_buffer` at `indirect_buffer_offset` with the
        /// layout of [`MTLDispatchThreadgroupsIndirectArguments`](crate::MTLDispatchThreadgroupsIndirectArguments).
        /// The offset must be a multiple of 4. `threads_per_object_threadgroup` is ignored if the pipeline has no
        /// object shader.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(drawMeshThreadgroupsWithIndirectBuffer:indirectBufferOffset:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threadgroups_indirect(
            &self,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Draws primitives without an index list.
        ///
        /// For each instance, draws `vertex_count` vertices starting at `vertex_start`, assembled into
        /// `primitive_type` primitives.
        #[unsafe(method(drawPrimitives:vertexStart:vertexCount:))]
        #[unsafe(method_family = none)]
        fn draw_primitives(
            &self,
            primitive_type: MTLPrimitiveType,
            vertex_start: usize,
            vertex_count: usize,
        );

        /// Draws `instance_count` instances of primitives without an index list.
        #[unsafe(method(drawPrimitives:vertexStart:vertexCount:instanceCount:))]
        #[unsafe(method_family = none)]
        fn draw_primitives_instanced(
            &self,
            primitive_type: MTLPrimitiveType,
            vertex_start: usize,
            vertex_count: usize,
            instance_count: usize,
        );

        /// Draws instances of primitives without an index list, offsetting `instance_id` by `base_instance`.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(drawPrimitives:vertexStart:vertexCount:instanceCount:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_primitives_instanced_with_base_instance(
            &self,
            primitive_type: MTLPrimitiveType,
            vertex_start: usize,
            vertex_count: usize,
            instance_count: usize,
            base_instance: usize,
        );

        /// Draws primitives with an index list.
        ///
        /// Reads `index_count` indices of type `index_type` from `index_buffer` starting at byte offset
        /// `index_buffer_offset`, which must be a multiple of the index size.
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives(
            &self,
            primitive_type: MTLPrimitiveType,
            index_count: usize,
            index_type: MTLIndexType,
            index_buffer: &ProtocolObject<dyn MTLBuffer>,
            index_buffer_offset: usize,
        );

        /// Draws `instance_count` instances of primitives with an index list.
        ///
        /// `index_buffer_offset` must be a multiple of the index size.
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives_instanced(
            &self,
            primitive_type: MTLPrimitiveType,
            index_count: usize,
            index_type: MTLIndexType,
            index_buffer: &ProtocolObject<dyn MTLBuffer>,
            index_buffer_offset: usize,
            instance_count: usize,
        );

        /// Draws instances of primitives with an index list, offsetting `vertex_id` and `instance_id`.
        ///
        /// `base_vertex` offsets `vertex_id` and can be negative; `base_instance` offsets `instance_id`.
        /// `index_buffer_offset` must be a multiple of the index size.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:baseVertex:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives_instanced_with_base_vertex(
            &self,
            primitive_type: MTLPrimitiveType,
            index_count: usize,
            index_type: MTLIndexType,
            index_buffer: &ProtocolObject<dyn MTLBuffer>,
            index_buffer_offset: usize,
            instance_count: usize,
            base_vertex: isize,
            base_instance: usize,
        );

        /// Draws primitives without an index list, reading the draw arguments from a buffer.
        ///
        /// The GPU reads [`MTLDrawPrimitivesIndirectArguments`](crate::MTLDrawPrimitivesIndirectArguments) from
        /// `indirect_buffer` at `indirect_buffer_offset`, which must be a multiple of 4.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(drawPrimitives:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn draw_primitives_indirect(
            &self,
            primitive_type: MTLPrimitiveType,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Draws primitives with an index list, reading the draw arguments from a buffer.
        ///
        /// The GPU reads [`MTLDrawIndexedPrimitivesIndirectArguments`](crate::MTLDrawIndexedPrimitivesIndirectArguments)
        /// from `indirect_buffer` at `indirect_buffer_offset`, which must be a multiple of 4.
        /// `index_buffer_offset` must be a multiple of the index size.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(drawIndexedPrimitives:indexType:indexBuffer:indexBufferOffset:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives_indirect(
            &self,
            primitive_type: MTLPrimitiveType,
            index_type: MTLIndexType,
            index_buffer: &ProtocolObject<dyn MTLBuffer>,
            index_buffer_offset: usize,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Ensures that following fragment shaders can read textures, including the framebuffer, that previous
        /// draw calls wrote.
        ///
        /// Availability: macOS 10.11+; deprecated in macOS 10.14; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "use memory_barrier_with_scope with MTLBarrierScope::RenderTargets instead")]
        #[unsafe(method(textureBarrier))]
        #[unsafe(method_family = none)]
        fn texture_barrier(&self);

        /// Updates the fence to capture all GPU work this encoder has enqueued so far for the given stages.
        ///
        /// Unlike a fence update for the whole encoder, this updates the fence when the given stages complete, so
        /// commands can overlap in execution. On iOS, render command encoder fence updates are always delayed
        /// until the end of the encoder.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(updateFence:afterStages:))]
        #[unsafe(method_family = none)]
        fn update_fence_after_stages(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
            stages: MTLRenderStages,
        );

        /// Prevents further GPU work for the given stages until the fence is reached.
        ///
        /// Only commands associated with the given stages wait, so commands can overlap in execution. On iOS,
        /// render command encoder fence waits always occur at the beginning of the encoder.
        ///
        /// Availability: macOS 10.13+, iOS 10.0+
        #[unsafe(method(waitForFence:beforeStages:))]
        #[unsafe(method_family = none)]
        fn wait_for_fence_before_stages(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
            stages: MTLRenderStages,
        );

        /// Sets the buffer that holds per-patch tessellation factors.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationFactorBuffer:offset:instanceStride:))]
        #[unsafe(method_family = none)]
        fn set_tessellation_factor_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            instance_stride: usize,
        );

        /// Sets the scale factor applied to the per-patch tessellation factors.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setTessellationFactorScale:))]
        #[unsafe(method_family = none)]
        fn set_tessellation_factor_scale(
            &self,
            scale: f32,
        );

        /// Draws tessellated patches.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(drawPatches:patchStart:patchCount:patchIndexBuffer:patchIndexBufferOffset:instanceCount:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_patches(
            &self,
            number_of_patch_control_points: usize,
            patch_start: usize,
            patch_count: usize,
            patch_index_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            patch_index_buffer_offset: usize,
            instance_count: usize,
            base_instance: usize,
        );

        /// Draws tessellated patches, reading
        /// [`MTLDrawPatchIndirectArguments`](crate::MTLDrawPatchIndirectArguments) from a buffer.
        ///
        /// Availability: macOS 10.12+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(drawPatches:patchIndexBuffer:patchIndexBufferOffset:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn draw_patches_indirect(
            &self,
            number_of_patch_control_points: usize,
            patch_index_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            patch_index_buffer_offset: usize,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Draws tessellated patches with a control point index buffer.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(drawIndexedPatches:patchStart:patchCount:patchIndexBuffer:patchIndexBufferOffset:controlPointIndexBuffer:controlPointIndexBufferOffset:instanceCount:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_patches(
            &self,
            number_of_patch_control_points: usize,
            patch_start: usize,
            patch_count: usize,
            patch_index_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            patch_index_buffer_offset: usize,
            control_point_index_buffer: &ProtocolObject<dyn MTLBuffer>,
            control_point_index_buffer_offset: usize,
            instance_count: usize,
            base_instance: usize,
        );

        /// Draws tessellated patches with a control point index buffer, reading
        /// [`MTLDrawPatchIndirectArguments`](crate::MTLDrawPatchIndirectArguments) from a buffer.
        ///
        /// Availability: macOS 10.12+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(drawIndexedPatches:patchIndexBuffer:patchIndexBufferOffset:controlPointIndexBuffer:controlPointIndexBufferOffset:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_patches_indirect(
            &self,
            number_of_patch_control_points: usize,
            patch_index_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            patch_index_buffer_offset: usize,
            control_point_index_buffer: &ProtocolObject<dyn MTLBuffer>,
            control_point_index_buffer_offset: usize,
            indirect_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// The width of the tile for this render pass.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(tileWidth))]
        #[unsafe(method_family = none)]
        fn tile_width(&self) -> usize;

        /// The height of the tile for this render pass.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(tileHeight))]
        #[unsafe(method_family = none)]
        fn tile_height(&self) -> usize;

        /// Sets a global buffer for all tile shaders at the given bind point index.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Sets the offset within the current global buffer for all tile shaders at the given bind point index.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileBufferOffset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_buffer_offset(
            &self,
            offset: usize,
            index: usize,
        );

        /// Sets a global texture for all tile shaders at the given bind point index.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_texture(
            &self,
            texture: Option<&ProtocolObject<dyn MTLTexture>>,
            index: usize,
        );

        /// Sets a global sampler for all tile shaders at the given bind point index.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_sampler_state(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            index: usize,
        );

        /// Sets a global sampler with LOD clamps for all tile shaders at the given bind point index.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileSamplerState:lodMinClamp:lodMaxClamp:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_sampler_state_with_lod(
            &self,
            sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
            lod_min_clamp: f32,
            lod_max_clamp: f32,
            index: usize,
        );

        /// Sets a global visible function table for all tile shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setTileVisibleFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_visible_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global intersection function table for all tile shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setTileIntersectionFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_intersection_function_table(
            &self,
            table: Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>,
            buffer_index: usize,
        );

        /// Sets a global acceleration structure for all tile shaders at the given buffer bind point index.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setTileAccelerationStructure:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_tile_acceleration_structure(
            &self,
            acceleration_structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
            buffer_index: usize,
        );

        /// Dispatches threads to perform a mid-render compute operation.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(dispatchThreadsPerTile:))]
        #[unsafe(method_family = none)]
        fn dispatch_threads_per_tile(
            &self,
            threads_per_tile: MTLSize,
        );

        /// Sets the size of the threadgroup memory argument at the given bind point index and offset.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setThreadgroupMemoryLength:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_threadgroup_memory_length(
            &self,
            length: usize,
            offset: usize,
            index: usize,
        );

        /// Declares that the render pass may access a resource through an argument buffer.
        ///
        /// This does not protect against data hazards; address them with an [`MTLFence`]. Call it before encoding
        /// any draw that may access the resource through an argument buffer. It may decompress color attachments,
        /// so call it as late as possible; declaring a minimal (read-only) usage may prevent that on some devices.
        /// It does not retain the resource: keep the resource alive until the command buffer has executed.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 13.0, iOS 16.0
        #[deprecated(note = "use use_resource_at_stages instead")]
        #[unsafe(method(useResource:usage:))]
        #[unsafe(method_family = none)]
        fn use_resource(
            &self,
            resource: &ProtocolObject<dyn MTLResource>,
            usage: MTLResourceUsage,
        );

        /// Declares that the given render stages may access a resource through an argument buffer.
        ///
        /// For hazard-tracked resources, this protects against data hazards. Call it before encoding any draw that
        /// may access the resource through an argument buffer. It may decompress color attachments, so call it as
        /// late as possible; declaring a minimal (read-only) usage may prevent that on some devices. It does not
        /// retain the resource: keep the resource alive until the command buffer has executed.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(useResource:usage:stages:))]
        #[unsafe(method_family = none)]
        fn use_resource_at_stages(
            &self,
            resource: &ProtocolObject<dyn MTLResource>,
            usage: MTLResourceUsage,
            stages: MTLRenderStages,
        );

        /// Declares that the render pass may access the resources allocated from a heap through an argument
        /// buffer.
        ///
        /// This does not protect against data hazards; address them with an [`MTLFence`]. Call it before encoding
        /// any draw that may access the heap's resources through an argument buffer. It may decompress all color
        /// attachments allocated from the heap, so prefer [`Self::use_resource`] with a minimal (read-only) usage
        /// for color attachments.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 13.0, iOS 16.0
        #[deprecated(note = "use use_heap_at_stages instead")]
        #[unsafe(method(useHeap:))]
        #[unsafe(method_family = none)]
        fn use_heap(
            &self,
            heap: &ProtocolObject<dyn MTLHeap>,
        );

        /// Declares that the given render stages may access the resources allocated from a heap through an
        /// argument buffer.
        ///
        /// Call it before encoding any draw that may access the heap's resources through an argument buffer. It
        /// may decompress all color attachments allocated from the heap, so prefer
        /// [`Self::use_resource_at_stages`] with a minimal (read-only) usage for color attachments.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(useHeap:stages:))]
        #[unsafe(method_family = none)]
        fn use_heap_at_stages(
            &self,
            heap: &ProtocolObject<dyn MTLHeap>,
            stages: MTLRenderStages,
        );

        /// Runs commands from an indirect command buffer with an execution range that the GPU reads from a buffer.
        ///
        /// The GPU reads an [`MTLIndirectCommandBufferExecutionRange`](crate::MTLIndirectCommandBufferExecutionRange)
        /// from `indirect_range_buffer` at `indirect_buffer_offset`, which must be a multiple of 4. The same
        /// indirect command buffer can run any number of times within the same encoder.
        ///
        /// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 13.0+
        #[unsafe(method(executeCommandsInBuffer:indirectBuffer:indirectBufferOffset:))]
        #[unsafe(method_family = none)]
        fn execute_commands_in_buffer_indirect(
            &self,
            indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
            indirect_range_buffer: &ProtocolObject<dyn MTLBuffer>,
            indirect_buffer_offset: usize,
        );

        /// Makes stores to memory encoded before the barrier coherent with loads from memory encoded after it.
        ///
        /// The barrier affects stores to resources of a type in `scope` that happen at or before `after_stages`,
        /// and only loads that happen at or after `before_stages`.
        ///
        /// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 16.0+
        #[unsafe(method(memoryBarrierWithScope:afterStages:beforeStages:))]
        #[unsafe(method_family = none)]
        fn memory_barrier_with_scope(
            &self,
            scope: MTLBarrierScope,
            after_stages: MTLRenderStages,
            before_stages: MTLRenderStages,
        );

        /// Samples hardware counters at this point in the encoder into `sample_buffer` at `sample_index`.
        ///
        /// When `barrier` is `true`, all work encoded before this call in the encoder completes before the sample
        /// is taken, which gives more repeatable results but may cost performance; it does not isolate the work
        /// from other encoders. When `false`, the sample may run concurrently with other work in the encoder.
        ///
        /// Availability: macOS 10.15+, iOS 14.0+
        #[unsafe(method(sampleCountersInBuffer:atSampleIndex:withBarrier:))]
        #[unsafe(method_family = none)]
        fn sample_counters_in_buffer(
            &self,
            sample_buffer: &ProtocolObject<dyn MTLCounterSampleBuffer>,
            sample_index: usize,
            barrier: bool,
        );

        /// Sets the mapping from logical shader color outputs to physical render pass color attachments.
        ///
        /// `mapping` defines how the physical attachments in
        /// [`MTLRenderPassDescriptor::color_attachments`](crate::MTLRenderPassDescriptor::color_attachments) map to
        /// the logical color outputs the fragment shader writes. Requires
        /// [`MTLRenderPassDescriptor::support_color_attachment_mapping`](crate::MTLRenderPassDescriptor::support_color_attachment_mapping)
        /// to be `true`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setColorAttachmentMap:))]
        #[unsafe(method_family = none)]
        fn set_color_attachment_map(
            &self,
            mapping: Option<&MTLLogicalToPhysicalColorAttachmentMap>,
        );
    }
);

/// Slice-based render encoder methods for selectors that take arrays, byte copies, or ranges.
///
/// Bulk binding methods panic unless every input slice length equals the binding range length, preventing Metal
/// from reading beyond a slice passed across FFI. Methods with an explicit count derive it from the corresponding
/// slice.
pub trait MTLRenderCommandEncoderExt: MTLRenderCommandEncoder + Message + Sized {
    /// Copies `bytes` into the vertex buffer binding point at `index`.
    ///
    /// This removes any existing [`MTLBuffer`] from the binding point.
    ///
    /// Availability: macOS 10.11+, iOS 8.3+
    fn set_vertex_bytes(
        &self,
        bytes: &[u8],
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setVertexBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                atIndex: index
            ];
        }
    }

    /// Copies `bytes` into the vertex buffer binding point at `index` with the given attribute stride.
    ///
    /// Only call this when the buffer index is part of the vertex descriptor and its stride is
    /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    fn set_vertex_bytes_with_attribute_stride(
        &self,
        bytes: &[u8],
        attribute_stride: usize,
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setVertexBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                attributeStride: attribute_stride,
                atIndex: index
            ];
        }
    }

    /// Sets an array of global buffers for all vertex shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, and `range` have the same length.
    fn set_vertex_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexBuffers: opt_ref_slice_as_ptr(buffers),
                offsets: offsets.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of vertex buffers with offsets and attribute strides over the bind point `range`.
    ///
    /// At least one buffer must be part of the vertex descriptor; set the stride of the others to
    /// [`MTL_ATTRIBUTE_STRIDE_STATIC`](crate::MTL_ATTRIBUTE_STRIDE_STATIC).
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, `attribute_strides`, and `range` have the same length.
    fn set_vertex_buffers_with_attribute_strides(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        attribute_strides: &[usize],
        range: Range<usize>,
    ) {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        assert_eq!(buffers.len(), attribute_strides.len(), "buffers and attribute strides must have equal lengths");
        let range = checked_range(range, buffers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexBuffers: opt_ref_slice_as_ptr(buffers),
                offsets: offsets.as_ptr(),
                attributeStrides: attribute_strides.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global textures for all vertex shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_vertex_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, textures.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexTextures: opt_ref_slice_as_ptr(textures),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers for all vertex shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_vertex_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexSamplerStates: opt_ref_slice_as_ptr(samplers),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers with LOD clamps for all vertex shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers`, `lod_min_clamps`, `lod_max_clamps`, and `range` have the same length.
    fn set_vertex_sampler_states_with_lods(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        lod_min_clamps: &[f32],
        lod_max_clamps: &[f32],
        range: Range<usize>,
    ) {
        assert_eq!(samplers.len(), lod_min_clamps.len(), "samplers and minimum LODs must have equal lengths");
        assert_eq!(samplers.len(), lod_max_clamps.len(), "samplers and maximum LODs must have equal lengths");
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexSamplerStates: opt_ref_slice_as_ptr(samplers),
                lodMinClamps: lod_min_clamps.as_ptr(),
                lodMaxClamps: lod_max_clamps.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global visible function tables for all vertex shaders over the buffer bind point `range`.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_vertex_visible_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, tables.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexVisibleFunctionTables: opt_ref_slice_as_ptr(tables),
                withBufferRange: range
            ];
        }
    }

    /// Sets an array of global intersection function tables for all vertex shaders over the buffer bind point
    /// `range`.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_vertex_intersection_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, tables.len());
        unsafe {
            let _: () = msg_send![
                self,
                setVertexIntersectionFunctionTables: opt_ref_slice_as_ptr(tables),
                withBufferRange: range
            ];
        }
    }

    /// Specifies an array of viewports that transform vertices from normalized device coordinates to window
    /// coordinates.
    ///
    /// The vertex shader's `[[viewport_array_index]]` output selects the viewport.
    ///
    /// Availability: macOS 10.13+, iOS 12.0+, tvOS 14.5+
    fn set_viewports(
        &self,
        viewports: &[MTLViewport],
    ) {
        unsafe {
            let _: () = msg_send![self, setViewports: viewports.as_ptr(), count: viewports.len()];
        }
    }

    /// Specifies the vertex amplification count and the view mapping for each amplification ID.
    ///
    /// Each mapping routes the corresponding amplification ID to a viewport and render target array index by
    /// offsetting the base indices from the vertex shader's `[[viewport_array_index]]` and
    /// `[[render_target_array_index]]` outputs, which cannot be amplified themselves.
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics if `count` exceeds 2, Metal's current maximum, or if `mappings` is `Some` with a length other than
    /// `count`.
    fn set_vertex_amplification_count(
        &self,
        count: usize,
        mappings: Option<&[MTLVertexAmplificationViewMapping]>,
    ) {
        assert!(count <= 2, "Metal supports at most two vertex amplifications");
        if let Some(mappings) = mappings {
            assert_eq!(mappings.len(), count, "mapping count must match amplification count");
        }
        let mappings = mappings.map_or(core::ptr::null(), <[MTLVertexAmplificationViewMapping]>::as_ptr);
        unsafe {
            let _: () = msg_send![
                self,
                setVertexAmplificationCount: count,
                viewMappings: mappings
            ];
        }
    }

    /// Specifies an array of rectangles for a fragment scissor test.
    ///
    /// The vertex shader's `[[viewport_array_index]]` output selects the rectangle; fragments outside of it are
    /// discarded.
    ///
    /// Availability: macOS 10.13+, iOS 12.0+, tvOS 14.5+
    fn set_scissor_rects(
        &self,
        rects: &[MTLScissorRect],
    ) {
        unsafe {
            let _: () = msg_send![self, setScissorRects: rects.as_ptr(), count: rects.len()];
        }
    }

    /// Copies `bytes` into the fragment buffer binding point at `index`.
    ///
    /// This removes any existing [`MTLBuffer`] from the binding point.
    ///
    /// Availability: macOS 10.11+, iOS 8.3+
    fn set_fragment_bytes(
        &self,
        bytes: &[u8],
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                atIndex: index
            ];
        }
    }

    /// Sets an array of global buffers for all fragment shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, and `range` have the same length.
    fn set_fragment_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentBuffers: opt_ref_slice_as_ptr(buffers),
                offsets: offsets.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global textures for all fragment shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_fragment_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, textures.len());
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentTextures: opt_ref_slice_as_ptr(textures),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers for all fragment shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_fragment_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentSamplerStates: opt_ref_slice_as_ptr(samplers),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers with LOD clamps for all fragment shaders over the bind point `range`.
    ///
    /// # Panics
    ///
    /// Panics unless `samplers`, `lod_min_clamps`, `lod_max_clamps`, and `range` have the same length.
    fn set_fragment_sampler_states_with_lods(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        lod_min_clamps: &[f32],
        lod_max_clamps: &[f32],
        range: Range<usize>,
    ) {
        assert_eq!(samplers.len(), lod_min_clamps.len(), "samplers and minimum LODs must have equal lengths");
        assert_eq!(samplers.len(), lod_max_clamps.len(), "samplers and maximum LODs must have equal lengths");
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentSamplerStates: opt_ref_slice_as_ptr(samplers),
                lodMinClamps: lod_min_clamps.as_ptr(),
                lodMaxClamps: lod_max_clamps.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global visible function tables for all fragment shaders over the buffer bind point
    /// `range`.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_fragment_visible_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, tables.len());
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentVisibleFunctionTables: opt_ref_slice_as_ptr(tables),
                withBufferRange: range
            ];
        }
    }

    /// Sets an array of global intersection function tables for all fragment shaders over the buffer bind point
    /// `range`.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_fragment_intersection_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, tables.len());
        unsafe {
            let _: () = msg_send![
                self,
                setFragmentIntersectionFunctionTables: opt_ref_slice_as_ptr(tables),
                withBufferRange: range
            ];
        }
    }

    /// Copies `bytes` into the object shader buffer binding point at `index`.
    ///
    /// This removes any existing [`MTLBuffer`] from the binding point.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    fn set_object_bytes(
        &self,
        bytes: &[u8],
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setObjectBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                atIndex: index
            ];
        }
    }

    /// Sets an array of global buffers for all object shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, and `range` have the same length.
    fn set_object_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setObjectBuffers: opt_ref_slice_as_ptr(buffers),
                offsets: offsets.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global textures for all object shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_object_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, textures.len());
        unsafe {
            let _: () = msg_send![
                self,
                setObjectTextures: opt_ref_slice_as_ptr(textures),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers for all object shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_object_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setObjectSamplerStates: opt_ref_slice_as_ptr(samplers),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers with LOD clamps for all object shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `samplers`, `lod_min_clamps`, `lod_max_clamps`, and `range` have the same length.
    fn set_object_sampler_states_with_lods(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        lod_min_clamps: &[f32],
        lod_max_clamps: &[f32],
        range: Range<usize>,
    ) {
        assert_eq!(samplers.len(), lod_min_clamps.len(), "samplers and minimum LODs must have equal lengths");
        assert_eq!(samplers.len(), lod_max_clamps.len(), "samplers and maximum LODs must have equal lengths");
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setObjectSamplerStates: opt_ref_slice_as_ptr(samplers),
                lodMinClamps: lod_min_clamps.as_ptr(),
                lodMaxClamps: lod_max_clamps.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Copies `bytes` into the mesh shader buffer binding point at `index`.
    ///
    /// This removes any existing [`MTLBuffer`] from the binding point.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    fn set_mesh_bytes(
        &self,
        bytes: &[u8],
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setMeshBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                atIndex: index
            ];
        }
    }

    /// Sets an array of global buffers for all mesh shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, and `range` have the same length.
    fn set_mesh_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setMeshBuffers: opt_ref_slice_as_ptr(buffers),
                offsets: offsets.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global textures for all mesh shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_mesh_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, textures.len());
        unsafe {
            let _: () = msg_send![
                self,
                setMeshTextures: opt_ref_slice_as_ptr(textures),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers for all mesh shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_mesh_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setMeshSamplerStates: opt_ref_slice_as_ptr(samplers),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers with LOD clamps for all mesh shaders over the bind point `range`.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `samplers`, `lod_min_clamps`, `lod_max_clamps`, and `range` have the same length.
    fn set_mesh_sampler_states_with_lods(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        lod_min_clamps: &[f32],
        lod_max_clamps: &[f32],
        range: Range<usize>,
    ) {
        assert_eq!(samplers.len(), lod_min_clamps.len(), "samplers and minimum LODs must have equal lengths");
        assert_eq!(samplers.len(), lod_max_clamps.len(), "samplers and maximum LODs must have equal lengths");
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setMeshSamplerStates: opt_ref_slice_as_ptr(samplers),
                lodMinClamps: lod_min_clamps.as_ptr(),
                lodMaxClamps: lod_max_clamps.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Copies `bytes` into the tile buffer binding point at `index`.
    ///
    /// This removes any existing [`MTLBuffer`] from the binding point.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    fn set_tile_bytes(
        &self,
        bytes: &[u8],
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                setTileBytes: bytes.as_ptr().cast::<c_void>(),
                length: bytes.len(),
                atIndex: index
            ];
        }
    }

    /// Sets an array of global buffers for all tile shaders over the bind point `range`.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// # Panics
    ///
    /// Panics unless `buffers`, `offsets`, and `range` have the same length.
    fn set_tile_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) {
        assert_eq!(buffers.len(), offsets.len(), "buffers and offsets must have equal lengths");
        let range = checked_range(range, buffers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setTileBuffers: opt_ref_slice_as_ptr(buffers),
                offsets: offsets.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global textures for all tile shaders over the bind point `range`.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// # Panics
    ///
    /// Panics unless `textures` and `range` have the same length.
    fn set_tile_textures(
        &self,
        textures: &[Option<&ProtocolObject<dyn MTLTexture>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, textures.len());
        unsafe {
            let _: () = msg_send![self, setTileTextures: opt_ref_slice_as_ptr(textures), withRange: range];
        }
    }

    /// Sets an array of global samplers for all tile shaders over the bind point `range`.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// # Panics
    ///
    /// Panics unless `samplers` and `range` have the same length.
    fn set_tile_sampler_states(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setTileSamplerStates: opt_ref_slice_as_ptr(samplers),
                withRange: range
            ];
        }
    }

    /// Sets an array of global samplers with LOD clamps for all tile shaders over the bind point `range`.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// # Panics
    ///
    /// Panics unless `samplers`, `lod_min_clamps`, `lod_max_clamps`, and `range` have the same length.
    fn set_tile_sampler_states_with_lods(
        &self,
        samplers: &[Option<&ProtocolObject<dyn MTLSamplerState>>],
        lod_min_clamps: &[f32],
        lod_max_clamps: &[f32],
        range: Range<usize>,
    ) {
        assert_eq!(samplers.len(), lod_min_clamps.len(), "samplers and minimum LODs must have equal lengths");
        assert_eq!(samplers.len(), lod_max_clamps.len(), "samplers and maximum LODs must have equal lengths");
        let range = checked_range(range, samplers.len());
        unsafe {
            let _: () = msg_send![
                self,
                setTileSamplerStates: opt_ref_slice_as_ptr(samplers),
                lodMinClamps: lod_min_clamps.as_ptr(),
                lodMaxClamps: lod_max_clamps.as_ptr(),
                withRange: range
            ];
        }
    }

    /// Sets an array of global visible function tables for all tile shaders over the buffer bind point `range`.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_tile_visible_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, tables.len());
        unsafe {
            let _: () = msg_send![
                self,
                setTileVisibleFunctionTables: opt_ref_slice_as_ptr(tables),
                withBufferRange: range
            ];
        }
    }

    /// Sets an array of global intersection function tables for all tile shaders over the buffer bind point
    /// `range`.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// # Panics
    ///
    /// Panics unless `tables` and `range` have the same length.
    fn set_tile_intersection_function_tables(
        &self,
        tables: &[Option<&ProtocolObject<dyn MTLIntersectionFunctionTable>>],
        range: Range<usize>,
    ) {
        let range = checked_range(range, tables.len());
        unsafe {
            let _: () = msg_send![
                self,
                setTileIntersectionFunctionTables: opt_ref_slice_as_ptr(tables),
                withBufferRange: range
            ];
        }
    }

    /// Declares that the render pass may access an array of resources through an argument buffer.
    ///
    /// This does not protect against data hazards; address them with an [`MTLFence`]. Call it before encoding
    /// any draw that may access the resources through an argument buffer. It does not retain the resources: keep
    /// them alive until the command buffer has executed.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use use_resources_at_stages instead")]
    fn use_resources(
        &self,
        resources: &[&ProtocolObject<dyn MTLResource>],
        usage: MTLResourceUsage,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                useResources: ref_slice_as_ptr(resources),
                count: resources.len(),
                usage: usage
            ];
        }
    }

    /// Declares that the given render stages may access an array of resources through an argument buffer.
    ///
    /// For hazard-tracked resources, this protects against data hazards. Call it before encoding any draw that
    /// may access the resources through an argument buffer. It may decompress color attachments, so call it as
    /// late as possible. It does not retain the resources: keep them alive until the command buffer has executed.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+
    fn use_resources_at_stages(
        &self,
        resources: &[&ProtocolObject<dyn MTLResource>],
        usage: MTLResourceUsage,
        stages: MTLRenderStages,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                useResources: ref_slice_as_ptr(resources),
                count: resources.len(),
                usage: usage,
                stages: stages
            ];
        }
    }

    /// Declares that the render pass may access the resources allocated from an array of heaps through an
    /// argument buffer.
    ///
    /// This does not protect against data hazards; address them with an [`MTLFence`].
    ///
    /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 13.0, iOS 16.0
    #[deprecated(note = "use use_heaps_at_stages instead")]
    fn use_heaps(
        &self,
        heaps: &[&ProtocolObject<dyn MTLHeap>],
    ) {
        unsafe {
            let _: () = msg_send![self, useHeaps: ref_slice_as_ptr(heaps), count: heaps.len()];
        }
    }

    /// Declares that the given render stages may access the resources allocated from an array of heaps through
    /// an argument buffer.
    ///
    /// This does not protect against data hazards; address them with an [`MTLFence`].
    ///
    /// Availability: macOS 10.15+, iOS 13.0+
    fn use_heaps_at_stages(
        &self,
        heaps: &[&ProtocolObject<dyn MTLHeap>],
        stages: MTLRenderStages,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                useHeaps: ref_slice_as_ptr(heaps),
                count: heaps.len(),
                stages: stages
            ];
        }
    }

    /// Executes the commands in `execution_range` of an indirect command buffer.
    ///
    /// The same indirect command buffer may be executed any number of times within the same encoder.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    fn execute_commands_in_buffer(
        &self,
        indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        execution_range: Range<usize>,
    ) {
        let range = NSRange::from(execution_range);
        unsafe {
            let _: () = msg_send![
                self,
                executeCommandsInBuffer: indirect_command_buffer,
                withRange: range
            ];
        }
    }

    /// Makes stores to the given resources encoded before the barrier coherent with loads encoded after it.
    ///
    /// The barrier affects stores to `resources` that happen at or before `after_stages`, and only loads that
    /// happen at or after `before_stages`.
    ///
    /// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 16.0+
    fn memory_barrier_with_resources(
        &self,
        resources: &[&ProtocolObject<dyn MTLResource>],
        after_stages: MTLRenderStages,
        before_stages: MTLRenderStages,
    ) {
        unsafe {
            let _: () = msg_send![
                self,
                memoryBarrierWithResources: ref_slice_as_ptr(resources),
                count: resources.len(),
                afterStages: after_stages,
                beforeStages: before_stages
            ];
        }
    }
}

impl<T: MTLRenderCommandEncoder + Message> MTLRenderCommandEncoderExt for T {}
