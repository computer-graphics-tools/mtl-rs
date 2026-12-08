use objc2::{extern_protocol, runtime::ProtocolObject};
use objc2_foundation::NSObjectProtocol;

use crate::{
    MTLBuffer, MTLCullMode, MTLDepthClipMode, MTLDepthStencilState, MTLIndexType, MTLPrimitiveType,
    MTLRenderPipelineState, MTLSize, MTLTriangleFillMode, MTLWinding,
};

extern_protocol!(
    /// A render command in an indirect command buffer, recorded on the CPU.
    ///
    /// Obtain one with [`MTLIndirectCommandBuffer::indirect_render_command`](crate::MTLIndirectCommandBuffer::indirect_render_command).
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectrendercommand?language=objc)
    pub unsafe trait MTLIndirectRenderCommand: NSObjectProtocol {
        /// Sets the render pipeline state of the command.
        ///
        /// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 13.0+
        #[unsafe(method(setRenderPipelineState:))]
        #[unsafe(method_family = none)]
        fn set_render_pipeline_state(
            &self,
            pipeline_state: &ProtocolObject<dyn MTLRenderPipelineState>,
        );

        /// Sets a vertex buffer at the bind point `index`.
        #[unsafe(method(setVertexBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            index: usize,
        );

        /// Sets a fragment buffer at the bind point `index`.
        #[unsafe(method(setFragmentBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_fragment_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            index: usize,
        );

        /// Sets a vertex buffer at the bind point `index` with an offset and attribute stride.
        ///
        /// Only call this when the buffer index is part of the vertex descriptor and its stride is
        /// [`MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC`](crate::MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        #[unsafe(method(setVertexBuffer:offset:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_vertex_buffer_with_attribute_stride(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            stride: usize,
            index: usize,
        );

        /// Encodes a draw of tessellated patches.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(drawPatches:patchStart:patchCount:patchIndexBuffer:patchIndexBufferOffset:instanceCount:baseInstance:tessellationFactorBuffer:tessellationFactorBufferOffset:tessellationFactorBufferInstanceStride:))]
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
            tessellation_factor_buffer: &ProtocolObject<dyn MTLBuffer>,
            tessellation_factor_buffer_offset: usize,
            tessellation_factor_buffer_instance_stride: usize,
        );

        /// Encodes a draw of tessellated patches using a control point index buffer.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(drawIndexedPatches:patchStart:patchCount:patchIndexBuffer:patchIndexBufferOffset:controlPointIndexBuffer:controlPointIndexBufferOffset:instanceCount:baseInstance:tessellationFactorBuffer:tessellationFactorBufferOffset:tessellationFactorBufferInstanceStride:))]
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
            tessellation_factor_buffer: &ProtocolObject<dyn MTLBuffer>,
            tessellation_factor_buffer_offset: usize,
            tessellation_factor_buffer_instance_stride: usize,
        );

        /// Encodes a draw of instanced primitives.
        #[unsafe(method(drawPrimitives:vertexStart:vertexCount:instanceCount:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_primitives(
            &self,
            primitive_type: MTLPrimitiveType,
            vertex_start: usize,
            vertex_count: usize,
            instance_count: usize,
            base_instance: usize,
        );

        /// Encodes a draw of instanced primitives using an index buffer.
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:baseVertex:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives(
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

        /// Sets the object threadgroup memory byte length at the bind point `index`.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setObjectThreadgroupMemoryLength:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_threadgroup_memory_length(
            &self,
            length: usize,
            index: usize,
        );

        /// Sets an object stage buffer at the bind point `index`.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setObjectBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            index: usize,
        );

        /// Sets a mesh stage buffer at the bind point `index`.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setMeshBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_mesh_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            index: usize,
        );

        /// Encodes a mesh draw with a grid of `threadgroups_per_grid` threadgroups.
        ///
        /// Requires [`MTLIndirectCommandType::DRAW_MESH_THREADGROUPS`](crate::MTLIndirectCommandType::DRAW_MESH_THREADGROUPS).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(drawMeshThreadgroups:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threadgroups(
            &self,
            threadgroups_per_grid: MTLSize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Encodes a mesh draw with a grid of `threads_per_grid` threads.
        ///
        /// Requires [`MTLIndirectCommandType::DRAW_MESH_THREADS`](crate::MTLIndirectCommandType::DRAW_MESH_THREADS).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(drawMeshThreads:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threads(
            &self,
            threads_per_grid: MTLSize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Adds a barrier so the command waits for the previous commands to complete.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setBarrier))]
        #[unsafe(method_family = none)]
        fn set_barrier(&self);

        /// Removes the barrier set by [`set_barrier`](Self::set_barrier).
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(clearBarrier))]
        #[unsafe(method_family = none)]
        fn clear_barrier(&self);

        /// Sets the depth stencil state of the command.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setDepthStencilState:))]
        #[unsafe(method_family = none)]
        fn set_depth_stencil_state(
            &self,
            depth_stencil_state: Option<&ProtocolObject<dyn MTLDepthStencilState>>,
        );

        /// Sets the depth bias, slope scale and clamp of the command.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setDepthBias:slopeScale:clamp:))]
        #[unsafe(method_family = none)]
        fn set_depth_bias(
            &self,
            depth_bias: f32,
            slope_scale: f32,
            clamp: f32,
        );

        /// Sets the depth clip mode of the command.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setDepthClipMode:))]
        #[unsafe(method_family = none)]
        fn set_depth_clip_mode(
            &self,
            depth_clip_mode: MTLDepthClipMode,
        );

        /// Sets the cull mode of the command.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setCullMode:))]
        #[unsafe(method_family = none)]
        fn set_cull_mode(
            &self,
            cull_mode: MTLCullMode,
        );

        /// Sets the front-facing winding of the command.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setFrontFacingWinding:))]
        #[unsafe(method_family = none)]
        fn set_front_facing_winding(
            &self,
            front_facing_winding: MTLWinding,
        );

        /// Sets the triangle fill mode of the command.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setTriangleFillMode:))]
        #[unsafe(method_family = none)]
        fn set_triangle_fill_mode(
            &self,
            fill_mode: MTLTriangleFillMode,
        );

        /// Resets the command to its default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        fn reset(&self);
    }
);
