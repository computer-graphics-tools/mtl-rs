use core::{ffi::c_float, ops::Range};

use objc2::{
    Message,
    encode::{Encode, Encoding, RefEncode},
    extern_protocol, msg_send,
    runtime::ProtocolObject,
};
use objc2_foundation::NSRange;

use crate::*;

/// Custom render pass options you specify at encoder creation time.
///
/// Use these options to encode a render pass in parallel across multiple CPU threads by passing them when you
/// create a render command encoder from an [`MTL4CommandBuffer`], and observing these requirements:
///
/// 1. Commit all the command buffers together in one array you pass to [`MTL4CommandQueueExt::commit`] or
///    [`MTL4CommandQueueExt::commit_with_options`].
/// 2. The first command buffer contains a render pass that you start with [`Suspending`](Self::Suspending).
/// 3. The last command buffer contains the same render pass that you start with [`Resuming`](Self::Resuming).
/// 4. All command buffers in between contain the same render pass that you start with both
///    [`Resuming`](Self::Resuming) and [`Suspending`](Self::Suspending).
/// 5. The sequence of render passes, in submission order, doesn't intermix with compute, blit, acceleration
///    structure, or machine learning encoding.
/// 6. A command buffer doesn't contain a render pass that you start with [`Suspending`](Self::Suspending) if it
///    already contains a render pass that you start with [`Resuming`](Self::Resuming).
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4renderencoderoptions?language=objc)
// NS_OPTIONS
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4RenderEncoderOptions(pub usize);
bitflags::bitflags! {
    impl MTL4RenderEncoderOptions: usize {
        /// Declares that this render pass neither suspends nor resumes.
        #[doc(alias = "MTL4RenderEncoderOptionNone")]
        const None = 0;
        /// Configures the render pass as *suspending*, so Metal can stitch its work with a subsequent resuming
        /// render command encoder.
        #[doc(alias = "MTL4RenderEncoderOptionSuspending")]
        const Suspending = 1<<0;
        /// Configures the render pass as *resuming*, so Metal can stitch its work with a prior suspending
        /// render command encoder.
        #[doc(alias = "MTL4RenderEncoderOptionResuming")]
        const Resuming = 1<<1;
    }
}

unsafe impl Encode for MTL4RenderEncoderOptions {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTL4RenderEncoderOptions {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_protocol!(
    /// Encodes a render pass into a command buffer, including all its draw calls and configuration.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4rendercommandencoder?language=objc)
    pub unsafe trait MTL4RenderCommandEncoder: MTL4CommandEncoder {
        /// The width of a tile for this render pass.
        #[unsafe(method(tileWidth))]
        #[unsafe(method_family = none)]
        fn tile_width(&self) -> usize;

        /// The height of a tile for this render pass.
        #[unsafe(method(tileHeight))]
        #[unsafe(method_family = none)]
        fn tile_height(&self) -> usize;

        /// Sets the mapping from logical shader color outputs to the physical color attachments of the render
        /// pass.
        ///
        /// The physical attachments are the ones in [`MTL4RenderPassDescriptor::color_attachments`]. To use this
        /// feature, set [`MTL4RenderPassDescriptor::set_support_color_attachment_mapping`] to `true`.
        #[unsafe(method(setColorAttachmentMap:))]
        #[unsafe(method_family = none)]
        fn set_color_attachment_map(
            &self,
            mapping: Option<&MTLLogicalToPhysicalColorAttachmentMap>,
        );

        /// Configures this encoder with a render pipeline state that applies to your subsequent draw commands.
        #[unsafe(method(setRenderPipelineState:))]
        #[unsafe(method_family = none)]
        fn set_render_pipeline_state(
            &self,
            pipeline_state: &ProtocolObject<dyn MTLRenderPipelineState>,
        );

        /// Sets the viewport that transforms vertices from normalized device coordinates to window coordinates.
        ///
        /// Metal clips fragments outside this viewport, and optionally clamps fragments outside the z-near/z-far
        /// range depending on [`set_depth_clip_mode`](Self::set_depth_clip_mode).
        #[unsafe(method(setViewport:))]
        #[unsafe(method_family = none)]
        fn set_viewport(
            &self,
            viewport: MTLViewport,
        );

        /// Controls whether Metal culls front-facing primitives, back-facing primitives, or no primitives.
        #[unsafe(method(setCullMode:))]
        #[unsafe(method_family = none)]
        fn set_cull_mode(
            &self,
            cull_mode: MTLCullMode,
        );

        /// Controls the behavior for fragments outside of the near or far planes.
        #[unsafe(method(setDepthClipMode:))]
        #[unsafe(method_family = none)]
        fn set_depth_clip_mode(
            &self,
            depth_clip_mode: MTLDepthClipMode,
        );

        /// Configures the adjustments the render pass applies to depth values from fragment shader functions.
        ///
        /// `depth_bias` is a constant bias for all fragments, and `slope_scale` a coefficient that scales with the
        /// depth of the primitive relative to the camera. `clamp` limits the largest magnitude of a positive or
        /// negative bias, respectively, when positive or negative; `0` disables clamping.
        #[unsafe(method(setDepthBias:slopeScale:clamp:))]
        #[unsafe(method_family = none)]
        fn set_depth_bias(
            &self,
            depth_bias: c_float,
            slope_scale: c_float,
            clamp: c_float,
        );

        /// Configures the minimum and maximum bounds for depth bounds testing.
        ///
        /// Depth bounds testing discards fragments with a stored depth less than `min_bound` or greater than
        /// `max_bound`. It's disabled by default, and whenever `min_bound` is `0.0` and `max_bound` is `1.0`.
        /// Both bounds need to be within `[0.0, 1.0]`, and `min_bound` needs to be less than or equal to
        /// `max_bound`.
        #[unsafe(method(setDepthTestMinBound:maxBound:))]
        #[unsafe(method_family = none)]
        fn set_depth_test_bounds(
            &self,
            min_bound: c_float,
            max_bound: c_float,
        );

        /// Sets a scissor rectangle; Metal discards all fragments outside it.
        ///
        /// The rectangle needs to lie completely within the current render attachment.
        #[unsafe(method(setScissorRect:))]
        #[unsafe(method_family = none)]
        fn set_scissor_rect(
            &self,
            rect: MTLScissorRect,
        );

        /// Configures how subsequent draw commands rasterize triangle and triangle strip primitives.
        #[unsafe(method(setTriangleFillMode:))]
        #[unsafe(method_family = none)]
        fn set_triangle_fill_mode(
            &self,
            fill_mode: MTLTriangleFillMode,
        );

        /// Configures each component, including alpha, of the render pipeline's constant blend color.
        #[unsafe(method(setBlendColorRed:green:blue:alpha:))]
        #[unsafe(method_family = none)]
        fn set_blend_color(
            &self,
            red: c_float,
            green: c_float,
            blue: c_float,
            alpha: c_float,
        );

        /// Configures this encoder with a depth stencil state that applies to your subsequent draw commands.
        #[unsafe(method(setDepthStencilState:))]
        #[unsafe(method_family = none)]
        fn set_depth_stencil_state(
            &self,
            depth_stencil_state: Option<&ProtocolObject<dyn MTLDepthStencilState>>,
        );

        /// Sets the stencil test reference value for both front-facing and back-facing primitives.
        #[unsafe(method(setStencilReferenceValue:))]
        #[unsafe(method_family = none)]
        fn set_stencil_reference_value(
            &self,
            reference_value: u32,
        );

        /// Sets different stencil test reference values for front-facing and back-facing primitives.
        #[unsafe(method(setStencilFrontReferenceValue:backReferenceValue:))]
        #[unsafe(method_family = none)]
        fn set_stencil_reference_values(
            &self,
            front_reference_value: u32,
            back_reference_value: u32,
        );

        /// Configures a visibility test for Metal to run, and the destination for any results it generates.
        ///
        /// `mode` enables or disables the test, and selects whether it reports a boolean for passing fragments or
        /// counts them. Metal stores the result at byte `offset` of
        /// [`MTL4RenderPassDescriptor::visibility_result_buffer`]; `offset` needs to be a multiple of 8.
        #[unsafe(method(setVisibilityResultMode:offset:))]
        #[unsafe(method_family = none)]
        fn set_visibility_result_mode(
            &self,
            mode: MTLVisibilityResultMode,
            offset: usize,
        );

        /// Configures the store action for the color attachment at `color_attachment_index`.
        ///
        /// `store_action` can't be [`MTLStoreAction::UNKNOWN`].
        #[unsafe(method(setColorStoreAction:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_color_store_action(
            &self,
            store_action: MTLStoreAction,
            color_attachment_index: usize,
        );

        /// Configures the store action for the depth attachment.
        ///
        /// `store_action` can't be [`MTLStoreAction::UNKNOWN`].
        #[unsafe(method(setDepthStoreAction:))]
        #[unsafe(method_family = none)]
        fn set_depth_store_action(
            &self,
            store_action: MTLStoreAction,
        );

        /// Configures the store action for the stencil attachment.
        ///
        /// `store_action` can't be [`MTLStoreAction::UNKNOWN`].
        #[unsafe(method(setStencilStoreAction:))]
        #[unsafe(method_family = none)]
        fn set_stencil_store_action(
            &self,
            store_action: MTLStoreAction,
        );

        /// Encodes a draw command that renders an instance of a geometric primitive.
        ///
        /// The command assigns each vertex a unique `vertex_id` value from `vertex_start` through
        /// `vertex_start + vertex_count - 1`, which your vertex shader can use to identify each vertex.
        #[unsafe(method(drawPrimitives:vertexStart:vertexCount:))]
        #[unsafe(method_family = none)]
        fn draw_primitives(
            &self,
            primitive_type: MTLPrimitiveType,
            vertex_start: usize,
            vertex_count: usize,
        );

        /// Encodes a draw command that renders multiple instances of a geometric primitive.
        ///
        /// Within each instance, the command assigns each vertex a unique `vertex_id` value from `vertex_start`
        /// through `vertex_start + vertex_count - 1`. It assigns each instance a unique `instance_id` value from
        /// `0` through `instance_count - 1`.
        #[unsafe(method(drawPrimitives:vertexStart:vertexCount:instanceCount:))]
        #[unsafe(method_family = none)]
        fn draw_primitives_instanced(
            &self,
            primitive_type: MTLPrimitiveType,
            vertex_start: usize,
            vertex_count: usize,
            instance_count: usize,
        );

        /// Encodes a draw command that renders multiple instances of a geometric primitive, starting with a custom
        /// instance identification number.
        ///
        /// Within each instance, the command assigns each vertex a unique `vertex_id` value from `vertex_start`
        /// through `vertex_start + vertex_count - 1`. It assigns each instance a unique `instance_id` value from
        /// `base_instance` through `base_instance + instance_count - 1`.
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

        /// Encodes a draw command that renders an instance of a geometric primitive with indexed vertices.
        ///
        /// `index_buffer` is the GPU address of an [`MTLBuffer`] containing `index_count` indices of `index_type`.
        /// The address needs 2-byte alignment for [`MTLIndexType::UINT16`] and 4-byte alignment for
        /// [`MTLIndexType::UINT32`], and `index_buffer_length` (in bytes) needs to be a multiple of 2 or 4
        /// respectively. Metal assigns `0` to `vertex_id` for indices it reads at or beyond `index_buffer_length`.
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the index buffer.
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferLength:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives(
            &self,
            primitive_type: MTLPrimitiveType,
            index_count: usize,
            index_type: MTLIndexType,
            index_buffer: MTLGPUAddress,
            index_buffer_length: usize,
        );

        /// Encodes a draw command that renders multiple instances of a geometric primitive with indexed vertices.
        ///
        /// The command assigns each instance a unique `instance_id` value from `0` through `instance_count - 1`.
        /// The index buffer requirements match [`draw_indexed_primitives`](Self::draw_indexed_primitives).
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferLength:instanceCount:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives_instanced(
            &self,
            primitive_type: MTLPrimitiveType,
            index_count: usize,
            index_type: MTLIndexType,
            index_buffer: MTLGPUAddress,
            index_buffer_length: usize,
            instance_count: usize,
        );

        /// Encodes a draw command that renders multiple instances of a geometric primitive with indexed vertices,
        /// starting with a custom vertex and instance.
        ///
        /// `base_vertex` offsets the `vertex_id` value Metal passes to the vertex shader, and the command assigns
        /// each instance a unique `instance_id` value from `base_instance` through
        /// `base_instance + instance_count - 1`. The index buffer requirements match
        /// [`draw_indexed_primitives`](Self::draw_indexed_primitives).
        #[unsafe(method(drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferLength:instanceCount:baseVertex:baseInstance:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives_instanced_with_base_vertex(
            &self,
            primitive_type: MTLPrimitiveType,
            index_count: usize,
            index_type: MTLIndexType,
            index_buffer: MTLGPUAddress,
            index_buffer_length: usize,
            instance_count: usize,
            base_vertex: isize,
            base_instance: usize,
        );

        /// Encodes a draw command that renders multiple instances of a geometric primitive, reading its arguments
        /// from a buffer.
        ///
        /// This lets a compute pipeline determine the draw arguments in a GPU-driven workflow. `indirect_buffer` is
        /// the GPU address of an [`MTLBuffer`] whose contents match the layout of
        /// [`MTLDrawPrimitivesIndirectArguments`]; the address requires 4-byte alignment.
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the indirect buffer.
        #[unsafe(method(drawPrimitives:indirectBuffer:))]
        #[unsafe(method_family = none)]
        fn draw_primitives_indirect(
            &self,
            primitive_type: MTLPrimitiveType,
            indirect_buffer: MTLGPUAddress,
        );

        /// Encodes a draw command that renders multiple instances of a geometric primitive with indexed vertices,
        /// reading its arguments from a buffer.
        ///
        /// `indirect_buffer` is the GPU address of an [`MTLBuffer`] whose contents match the layout of
        /// [`MTLDrawIndexedPrimitivesIndirectArguments`]; its
        /// [`index_start`](MTLDrawIndexedPrimitivesIndirectArguments::index_start) and
        /// [`index_count`](MTLDrawIndexedPrimitivesIndirectArguments::index_count) select the range of
        /// `index_buffer` that forms the primitives. The indirect buffer address requires 4-byte alignment, and the
        /// index buffer requirements match [`draw_indexed_primitives`](Self::draw_indexed_primitives).
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the indirect buffer and the index buffer.
        #[unsafe(method(drawIndexedPrimitives:indexType:indexBuffer:indexBufferLength:indirectBuffer:))]
        #[unsafe(method_family = none)]
        fn draw_indexed_primitives_indirect(
            &self,
            primitive_type: MTLPrimitiveType,
            index_type: MTLIndexType,
            index_buffer: MTLGPUAddress,
            index_buffer_length: usize,
            indirect_buffer: MTLGPUAddress,
        );

        /// Encodes a command that runs commands from an indirect command buffer, reading the execution range from
        /// a buffer.
        ///
        /// This lets you calculate the span of commands Metal executes in the GPU timeline, enabling GPU-driven
        /// workflows. `indirect_range_buffer` is the GPU address of an [`MTLBuffer`] whose contents match the layout
        /// of [`MTLIndirectCommandBufferExecutionRange`]; the address requires 4-byte alignment.
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the buffer that `indirect_range_buffer` references.
        #[unsafe(method(executeCommandsInBuffer:indirectBuffer:))]
        #[unsafe(method_family = none)]
        fn execute_commands_in_buffer_indirect(
            &self,
            indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
            indirect_range_buffer: MTLGPUAddress,
        );

        /// Configures the size, in bytes, of a threadgroup memory buffer for a threadgroup argument in the object
        /// shader function.
        ///
        /// `index` corresponds to the argument you annotate with attribute `[[threadgroup(index)]]`.
        #[unsafe(method(setObjectThreadgroupMemoryLength:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_object_threadgroup_memory_length(
            &self,
            length: usize,
            index: usize,
        );

        /// Encodes a draw command that invokes a mesh shader and, optionally, an object shader with a grid of
        /// threadgroups.
        #[unsafe(method(drawMeshThreadgroups:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threadgroups(
            &self,
            threadgroups_per_grid: MTLSize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Encodes a draw command that invokes a mesh shader and, optionally, an object shader with a grid of
        /// threads.
        ///
        /// For mesh shaders, the command rounds `threads_per_grid` down to the nearest multiple of
        /// `threads_per_mesh_threadgroup` in each dimension. For object shaders, it doesn't need to be a multiple
        /// of `threads_per_object_threadgroup`.
        #[unsafe(method(drawMeshThreads:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threads(
            &self,
            threads_per_grid: MTLSize,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Encodes a draw command that invokes a mesh shader and, optionally, an object shader, reading the
        /// threadgroups-per-grid counts from a buffer.
        ///
        /// `indirect_buffer` is the GPU address of an [`MTLBuffer`] whose contents match the layout of
        /// [`MTLDispatchThreadgroupsIndirectArguments`]; the address requires 4-byte alignment.
        ///
        /// Use an [`MTLResidencySet`] to mark residency of the indirect buffer.
        #[unsafe(method(drawMeshThreadgroupsWithIndirectBuffer:threadsPerObjectThreadgroup:threadsPerMeshThreadgroup:))]
        #[unsafe(method_family = none)]
        fn draw_mesh_threadgroups_indirect(
            &self,
            indirect_buffer: MTLGPUAddress,
            threads_per_object_threadgroup: MTLSize,
            threads_per_mesh_threadgroup: MTLSize,
        );

        /// Encodes a command that invokes a tile shader function from the encoder's current tile render pipeline
        /// state.
        ///
        /// Set `threads_per_tile.width` and `.height` to at most [`tile_width`](Self::tile_width) and
        /// [`tile_height`](Self::tile_height), and `.depth` to `1`. Some GPU families only support square tile
        /// dispatches and require equal width and height.
        #[unsafe(method(dispatchThreadsPerTile:))]
        #[unsafe(method_family = none)]
        fn dispatch_threads_per_tile(
            &self,
            threads_per_tile: MTLSize,
        );

        /// Configures the size of a threadgroup memory buffer for a threadgroup argument in the fragment and tile
        /// shader functions.
        ///
        /// `length` is the size in bytes, and `offset` the byte location from the start of the threadgroup memory
        /// buffer at `index` where the memory begins. `index` corresponds to the argument you annotate with
        /// attribute `[[threadgroup(index)]]`.
        #[unsafe(method(setThreadgroupMemoryLength:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_threadgroup_memory_length(
            &self,
            length: usize,
            offset: usize,
            index: usize,
        );

        /// Associates an argument table with a set of render stages, or clears it with `None`.
        ///
        /// Metal snapshots the resources in the table when you encode a draw, dispatch, or execute command, and
        /// makes the snapshot available to `stages`.
        #[unsafe(method(setArgumentTable:atStages:))]
        #[unsafe(method_family = none)]
        fn set_argument_table(
            &self,
            argument_table: Option<&ProtocolObject<dyn MTL4ArgumentTable>>,
            stages: MTLRenderStages,
        );

        /// Configures the vertex winding order that determines which face of a primitive is the front one.
        #[unsafe(method(setFrontFacingWinding:))]
        #[unsafe(method_family = none)]
        fn set_front_facing_winding(
            &self,
            front_facing_winding: MTLWinding,
        );

        /// Writes a GPU timestamp into `counter_heap` at `index` after `stage` completes.
        ///
        /// Metal only guarantees that all draws before this command are complete when it writes the timestamp; the
        /// timestamp may also include subsequent operations. `stage` may include related later stages, for example
        /// [`MTLRenderStages::Mesh`] may include [`MTLRenderStages::Vertex`]. If you call this before any draw
        /// calls, Metal writes the timestamp before `stage` begins.
        #[unsafe(method(writeTimestampWithGranularity:afterStage:intoHeap:atIndex:))]
        #[unsafe(method_family = none)]
        fn write_timestamp(
            &self,
            granularity: MTL4TimestampGranularity,
            stage: MTLRenderStages,
            counter_heap: &ProtocolObject<dyn MTL4CounterHeap>,
            index: usize,
        );
    }
);

/// Slice- and range-taking [`MTL4RenderCommandEncoder`] methods.
pub trait MTL4RenderCommandEncoderExt: MTL4RenderCommandEncoder + Message {
    /// Sets an array of viewports that transform vertices from normalized device coordinates to window
    /// coordinates.
    ///
    /// Metal selects the viewport from the `[[viewport_array_index]]` attribute of the vertex shader function.
    fn set_viewports(
        &self,
        viewports: &[MTLViewport],
    ) {
        unsafe {
            let _: () = msg_send![self, setViewports: viewports.as_ptr(), count: viewports.len()];
        }
    }

    /// Sets the vertex amplification count and, optionally, the view mapping for each amplification ID.
    ///
    /// Each mapping routes the corresponding amplification ID to a viewport and render target array index by
    /// offsetting the `[[render_target_array_index]]` and `[[viewport_array_index]]` outputs of the vertex shader.
    ///
    /// # Panics
    ///
    /// Panics if `count` exceeds 2, or if `mappings` is `Some` and its length differs from `count`.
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
            let _: () = msg_send![self, setVertexAmplificationCount: count, viewMappings: mappings];
        }
    }

    /// Sets an array of scissor rectangles for the fragment scissor test.
    ///
    /// Metal selects the rectangle from the `[[viewport_array_index]]` output of the vertex shader function and
    /// discards all fragments outside it.
    fn set_scissor_rects(
        &self,
        scissor_rects: &[MTLScissorRect],
    ) {
        unsafe {
            let _: () = msg_send![self, setScissorRects: scissor_rects.as_ptr(), count: scissor_rects.len()];
        }
    }

    /// Encodes a command that runs a range of commands from an indirect command buffer.
    ///
    /// If `indirect_command_buffer` references any pipeline state objects, add them to an [`MTLResidencySet`] in
    /// use when you commit the command buffer.
    ///
    /// # Panics
    ///
    /// Panics if `execution_range.start` exceeds `execution_range.end`.
    fn execute_commands_in_buffer(
        &self,
        indirect_command_buffer: &ProtocolObject<dyn MTLIndirectCommandBuffer>,
        execution_range: Range<usize>,
    ) {
        let execution_range = NSRange::from(execution_range);
        unsafe {
            let _: () = msg_send![
                self,
                executeCommandsInBuffer: indirect_command_buffer,
                withRange: execution_range
            ];
        }
    }
}

impl<T: MTL4RenderCommandEncoder + Message> MTL4RenderCommandEncoderExt for T {}
