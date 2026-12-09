use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::ProtocolObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::*;

extern_class!(
    /// Describes a render pass.
    ///
    /// You use render pass descriptors to create [`MTL4RenderCommandEncoder`] instances from an
    /// [`MTL4CommandBuffer`] and encode draw commands into it. Creating the encoder with
    /// [`MTL4RenderEncoderOptions`] lets you encode a render pass in parallel from multiple CPU cores by creating
    /// *suspending* and *resuming* render passes.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4renderpassdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4RenderPassDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4RenderPassDescriptor {}
);

unsafe impl CopyingHelper for MTL4RenderPassDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4RenderPassDescriptor {}
);

impl MTL4RenderPassDescriptor {
    extern_methods!(
        /// Accesses the array of state information for render attachments that store color data.
        #[unsafe(method(colorAttachments))]
        #[unsafe(method_family = none)]
        pub fn color_attachments(&self) -> Retained<MTLRenderPassColorAttachmentDescriptorArray>;

        /// Accesses state information for a render attachment that stores depth data.
        #[unsafe(method(depthAttachment))]
        #[unsafe(method_family = none)]
        pub fn depth_attachment(&self) -> Retained<MTLRenderPassDepthAttachmentDescriptor>;

        /// Sets [`depth_attachment`](Self::depth_attachment).
        ///
        /// Metal copies the descriptor; `None` resets it to the default.
        #[unsafe(method(setDepthAttachment:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_attachment(
            &self,
            depth_attachment: Option<&MTLRenderPassDepthAttachmentDescriptor>,
        );

        /// Accesses state information for a render attachment that stores stencil data.
        #[unsafe(method(stencilAttachment))]
        #[unsafe(method_family = none)]
        pub fn stencil_attachment(&self) -> Retained<MTLRenderPassStencilAttachmentDescriptor>;

        /// Sets [`stencil_attachment`](Self::stencil_attachment).
        ///
        /// Metal copies the descriptor; `None` resets it to the default.
        #[unsafe(method(setStencilAttachment:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_attachment(
            &self,
            stencil_attachment: Option<&MTLRenderPassStencilAttachmentDescriptor>,
        );

        /// Assigns the number of layers that all attachments this descriptor references have.
        #[unsafe(method(renderTargetArrayLength))]
        #[unsafe(method_family = none)]
        pub fn render_target_array_length(&self) -> usize;

        /// Sets [`render_target_array_length`](Self::render_target_array_length).
        #[unsafe(method(setRenderTargetArrayLength:))]
        #[unsafe(method_family = none)]
        pub fn set_render_target_array_length(
            &self,
            render_target_array_length: usize,
        );

        /// Assigns the per-sample size, in bytes, of the largest explicit imageblock layout in the render pass.
        #[unsafe(method(imageblockSampleLength))]
        #[unsafe(method_family = none)]
        pub fn imageblock_sample_length(&self) -> usize;

        /// Sets [`imageblock_sample_length`](Self::imageblock_sample_length).
        #[unsafe(method(setImageblockSampleLength:))]
        #[unsafe(method_family = none)]
        pub fn set_imageblock_sample_length(
            &self,
            imageblock_sample_length: usize,
        );

        /// Assigns the per-tile size, in bytes, of the persistent threadgroup memory allocation of this render pass.
        #[unsafe(method(threadgroupMemoryLength))]
        #[unsafe(method_family = none)]
        pub fn threadgroup_memory_length(&self) -> usize;

        /// Sets [`threadgroup_memory_length`](Self::threadgroup_memory_length).
        #[unsafe(method(setThreadgroupMemoryLength:))]
        #[unsafe(method_family = none)]
        pub fn set_threadgroup_memory_length(
            &self,
            threadgroup_memory_length: usize,
        );

        /// The width of the tiles, in pixels, a render pass you create with this descriptor applies to its attachments.
        ///
        /// For tile-based rendering, Metal divides each render attachment into smaller regions, or _tiles_.
        /// The property's default is `0`, which tells Metal to select a size that fits in tile memory.
        ///
        /// See [Tailor your apps for Apple GPUs and tile-based deferred rendering](https://developer.apple.com/documentation/metal/tailor-your-apps-for-apple-gpus-and-tile-based-deferred-rendering)
        /// for more information about tiles, tile memory, and deferred rendering.
        #[unsafe(method(tileWidth))]
        #[unsafe(method_family = none)]
        pub fn tile_width(&self) -> usize;

        /// Sets [`tile_width`](Self::tile_width).
        #[unsafe(method(setTileWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_tile_width(
            &self,
            tile_width: usize,
        );

        /// The height of the tiles, in pixels, a render pass you create with this descriptor applies to its attachments.
        ///
        /// For tile-based rendering, Metal divides each render attachment into smaller regions, or _tiles_.
        /// The property's default is `0`, which tells Metal to select a size that fits in tile memory.
        ///
        /// See [Tailor your apps for Apple GPUs and tile-based deferred rendering](https://developer.apple.com/documentation/metal/tailor-your-apps-for-apple-gpus-and-tile-based-deferred-rendering)
        /// for more information about tiles, tile memory, and deferred rendering.
        #[unsafe(method(tileHeight))]
        #[unsafe(method_family = none)]
        pub fn tile_height(&self) -> usize;

        /// Sets [`tile_height`](Self::tile_height).
        #[unsafe(method(setTileHeight:))]
        #[unsafe(method_family = none)]
        pub fn set_tile_height(
            &self,
            tile_height: usize,
        );

        /// Sets the default raster sample count for the render pass when it references no attachments.
        #[unsafe(method(defaultRasterSampleCount))]
        #[unsafe(method_family = none)]
        pub fn default_raster_sample_count(&self) -> usize;

        /// Sets [`default_raster_sample_count`](Self::default_raster_sample_count).
        #[unsafe(method(setDefaultRasterSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_default_raster_sample_count(
            &self,
            default_raster_sample_count: usize,
        );

        /// Sets the width, in pixels, to which Metal constrains the render target.
        ///
        /// When this value is non-zero, you need to assign it to be smaller than or equal to the minimum width of all attachments.
        ///
        /// The default value of this property is `0`.
        #[unsafe(method(renderTargetWidth))]
        #[unsafe(method_family = none)]
        pub fn render_target_width(&self) -> usize;

        /// Sets [`render_target_width`](Self::render_target_width).
        #[unsafe(method(setRenderTargetWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_render_target_width(
            &self,
            render_target_width: usize,
        );

        /// Sets the height, in pixels, to which Metal constrains the render target.
        ///
        /// When this value is non-zero, you need to assign it to be smaller than or equal to the minimum height of all attachments.
        ///
        /// The default value of this property is `0`.
        #[unsafe(method(renderTargetHeight))]
        #[unsafe(method_family = none)]
        pub fn render_target_height(&self) -> usize;

        /// Sets [`render_target_height`](Self::render_target_height).
        #[unsafe(method(setRenderTargetHeight:))]
        #[unsafe(method_family = none)]
        pub fn set_render_target_height(
            &self,
            render_target_height: usize,
        );

        /// Assigns an optional variable rasterization rate map that Metal uses in the render pass.
        ///
        /// Enabling variable rasterization rate allows Metal to decrease the rasterization rate, typically in unimportant
        /// regions of color attachments, to accelerate processing.
        ///
        /// When `None`, the default, Metal doesn't use variable rasterization rate.
        #[unsafe(method(rasterizationRateMap))]
        #[unsafe(method_family = none)]
        pub fn rasterization_rate_map(&self) -> Option<Retained<ProtocolObject<dyn MTLRasterizationRateMap>>>;

        /// Sets [`rasterization_rate_map`](Self::rasterization_rate_map).
        #[unsafe(method(setRasterizationRateMap:))]
        #[unsafe(method_family = none)]
        pub fn set_rasterization_rate_map(
            &self,
            rasterization_rate_map: Option<&ProtocolObject<dyn MTLRasterizationRateMap>>,
        );

        /// Configures a buffer into which Metal writes counts of fragments (pixels) passing the depth and stencil tests.
        #[unsafe(method(visibilityResultBuffer))]
        #[unsafe(method_family = none)]
        pub fn visibility_result_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`visibility_result_buffer`](Self::visibility_result_buffer).
        #[unsafe(method(setVisibilityResultBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_visibility_result_buffer(
            &self,
            visibility_result_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Determines if Metal accumulates visibility results between render encoders or resets them.
        #[unsafe(method(visibilityResultType))]
        #[unsafe(method_family = none)]
        pub fn visibility_result_type(&self) -> MTLVisibilityResultType;

        /// Sets [`visibility_result_type`](Self::visibility_result_type).
        #[unsafe(method(setVisibilityResultType:))]
        #[unsafe(method_family = none)]
        pub fn set_visibility_result_type(
            &self,
            visibility_result_type: MTLVisibilityResultType,
        );

        /// Controls whether the render pass supports color attachment mapping.
        ///
        /// See [`MTL4RenderCommandEncoder::set_color_attachment_map`].
        #[unsafe(method(supportColorAttachmentMapping))]
        #[unsafe(method_family = none)]
        pub fn support_color_attachment_mapping(&self) -> bool;

        /// Sets [`support_color_attachment_mapping`](Self::support_color_attachment_mapping).
        #[unsafe(method(setSupportColorAttachmentMapping:))]
        #[unsafe(method_family = none)]
        pub fn set_support_color_attachment_mapping(
            &self,
            support_color_attachment_mapping: bool,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4RenderPassDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

impl MTL4RenderPassDescriptor {
    /// Configures the custom sample positions to use in MSAA rendering.
    ///
    /// The slice length needs to be a valid sample count; pass an empty slice to disable custom sample positions.
    pub fn set_sample_positions(
        &self,
        positions: &[MTLSamplePosition],
    ) {
        unsafe {
            let _: () = msg_send![self, setSamplePositions: positions.as_ptr(), count: positions.len()];
        }
    }

    /// Returns the previously configured custom sample positions.
    ///
    /// The result is empty when no custom sample positions are set.
    pub fn sample_positions(&self) -> Box<[MTLSamplePosition]> {
        let count: usize =
            unsafe { msg_send![self, getSamplePositions: core::ptr::null_mut::<MTLSamplePosition>(), count: 0usize] };
        let mut positions = vec![MTLSamplePosition::new(0.0, 0.0); count];
        let written: usize =
            unsafe { msg_send![self, getSamplePositions: positions.as_mut_ptr(), count: positions.len()] };
        positions.truncate(written);
        positions.into_boxed_slice()
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4RenderPassDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        depth_attachment: Option<&MTLRenderPassDepthAttachmentDescriptor>,
        stencil_attachment: Option<&MTLRenderPassStencilAttachmentDescriptor>,
        render_target_array_length: Option<usize>,
        imageblock_sample_length: Option<usize>,
        threadgroup_memory_length: Option<usize>,
        tile_width: Option<usize>,
        tile_height: Option<usize>,
        default_raster_sample_count: Option<usize>,
        render_target_width: Option<usize>,
        render_target_height: Option<usize>,
        rasterization_rate_map: Option<&ProtocolObject<dyn MTLRasterizationRateMap>>,
        visibility_result_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        visibility_result_type: Option<MTLVisibilityResultType>,
        support_color_attachment_mapping: Option<bool>,
        sample_positions: Option<&[MTLSamplePosition]>,
        color_attachments: Option<&[&MTLRenderPassColorAttachmentDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(depth_attachment) = depth_attachment {
            descriptor.set_depth_attachment(Some(depth_attachment));
        }
        if let Some(stencil_attachment) = stencil_attachment {
            descriptor.set_stencil_attachment(Some(stencil_attachment));
        }
        if let Some(render_target_array_length) = render_target_array_length {
            descriptor.set_render_target_array_length(render_target_array_length);
        }
        if let Some(imageblock_sample_length) = imageblock_sample_length {
            descriptor.set_imageblock_sample_length(imageblock_sample_length);
        }
        if let Some(threadgroup_memory_length) = threadgroup_memory_length {
            descriptor.set_threadgroup_memory_length(threadgroup_memory_length);
        }
        if let Some(tile_width) = tile_width {
            descriptor.set_tile_width(tile_width);
        }
        if let Some(tile_height) = tile_height {
            descriptor.set_tile_height(tile_height);
        }
        if let Some(default_raster_sample_count) = default_raster_sample_count {
            descriptor.set_default_raster_sample_count(default_raster_sample_count);
        }
        if let Some(render_target_width) = render_target_width {
            descriptor.set_render_target_width(render_target_width);
        }
        if let Some(render_target_height) = render_target_height {
            descriptor.set_render_target_height(render_target_height);
        }
        if let Some(rasterization_rate_map) = rasterization_rate_map {
            descriptor.set_rasterization_rate_map(Some(rasterization_rate_map));
        }
        if let Some(visibility_result_buffer) = visibility_result_buffer {
            descriptor.set_visibility_result_buffer(Some(visibility_result_buffer));
        }
        if let Some(visibility_result_type) = visibility_result_type {
            descriptor.set_visibility_result_type(visibility_result_type);
        }
        if let Some(support_color_attachment_mapping) = support_color_attachment_mapping {
            descriptor.set_support_color_attachment_mapping(support_color_attachment_mapping);
        }
        if let Some(sample_positions) = sample_positions {
            descriptor.set_sample_positions(sample_positions);
        }
        if let Some(color_attachments) = color_attachments {
            for (index, color_attachment) in color_attachments.iter().enumerate() {
                descriptor.color_attachments().set(index, Some(color_attachment));
            }
        }
        descriptor
    }
}
