use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{
    MTLBuffer, MTLRasterizationRateMap, MTLRenderPassColorAttachmentDescriptorArray,
    MTLRenderPassDepthAttachmentDescriptor, MTLRenderPassSampleBufferAttachmentDescriptorArray,
    MTLRenderPassStencilAttachmentDescriptor, MTLSamplePosition, MTLVisibilityResultType,
};
#[cfg(feature = "bon")]
use crate::{MTLRenderPassColorAttachmentDescriptor, MTLRenderPassSampleBufferAttachmentDescriptor};

extern_class!(
    /// A collection of attachments used to create a concrete render command encoder.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrenderpassdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRenderPassDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRenderPassDescriptor {}
);

unsafe impl CopyingHelper for MTLRenderPassDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRenderPassDescriptor {}
);

impl MTLRenderPassDescriptor {
    extern_methods!(
        /// The color attachments of the render pass.
        #[unsafe(method(colorAttachments))]
        #[unsafe(method_family = none)]
        pub fn color_attachments(&self) -> Retained<MTLRenderPassColorAttachmentDescriptorArray>;

        /// The depth attachment of the render pass.
        #[unsafe(method(depthAttachment))]
        #[unsafe(method_family = none)]
        pub fn depth_attachment(&self) -> Retained<MTLRenderPassDepthAttachmentDescriptor>;

        /// Setter for [`depth_attachment`][Self::depth_attachment].
        ///
        /// The descriptor is copied; `None` resets the attachment to default values.
        #[unsafe(method(setDepthAttachment:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_attachment(
            &self,
            depth: Option<&MTLRenderPassDepthAttachmentDescriptor>,
        );

        /// The stencil attachment of the render pass.
        #[unsafe(method(stencilAttachment))]
        #[unsafe(method_family = none)]
        pub fn stencil_attachment(&self) -> Retained<MTLRenderPassStencilAttachmentDescriptor>;

        /// Setter for [`stencil_attachment`][Self::stencil_attachment].
        ///
        /// The descriptor is copied; `None` resets the attachment to default values.
        #[unsafe(method(setStencilAttachment:))]
        #[unsafe(method_family = none)]
        pub fn set_stencil_attachment(
            &self,
            stencil: Option<&MTLRenderPassStencilAttachmentDescriptor>,
        );

        /// The buffer into which samples passing the depth and stencil tests are counted.
        #[unsafe(method(visibilityResultBuffer))]
        #[unsafe(method_family = none)]
        pub fn visibility_result_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Setter for [`visibility_result_buffer`][Self::visibility_result_buffer].
        #[unsafe(method(setVisibilityResultBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_visibility_result_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// The number of active layers.
        ///
        /// Availability: macOS 10.11+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(renderTargetArrayLength))]
        #[unsafe(method_family = none)]
        pub fn render_target_array_length(&self) -> usize;

        /// Setter for [`render_target_array_length`][Self::render_target_array_length].
        ///
        /// Availability: macOS 10.11+, iOS 12.0+, tvOS 14.5+
        #[unsafe(method(setRenderTargetArrayLength:))]
        #[unsafe(method_family = none)]
        pub fn set_render_target_array_length(
            &self,
            len: usize,
        );

        /// The per-sample size, in bytes, of the largest explicit imageblock layout in the render pass.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(imageblockSampleLength))]
        #[unsafe(method_family = none)]
        pub fn imageblock_sample_length(&self) -> usize;

        /// Setter for [`imageblock_sample_length`][Self::imageblock_sample_length].
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setImageblockSampleLength:))]
        #[unsafe(method_family = none)]
        pub fn set_imageblock_sample_length(
            &self,
            len: usize,
        );

        /// The per-tile size, in bytes, of the persistent threadgroup memory allocation.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(threadgroupMemoryLength))]
        #[unsafe(method_family = none)]
        pub fn threadgroup_memory_length(&self) -> usize;

        /// Setter for [`threadgroup_memory_length`][Self::threadgroup_memory_length].
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setThreadgroupMemoryLength:))]
        #[unsafe(method_family = none)]
        pub fn set_threadgroup_memory_length(
            &self,
            len: usize,
        );

        /// The width of the tile, in pixels.
        ///
        /// Defaults to 0, which means Metal chooses a width that fits within the local memory.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(tileWidth))]
        #[unsafe(method_family = none)]
        pub fn tile_width(&self) -> usize;

        /// Setter for [`tile_width`][Self::tile_width].
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_tile_width(
            &self,
            width: usize,
        );

        /// The height of the tile, in pixels.
        ///
        /// Defaults to 0, which means Metal chooses a height that fits within the local memory.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(tileHeight))]
        #[unsafe(method_family = none)]
        pub fn tile_height(&self) -> usize;

        /// Setter for [`tile_height`][Self::tile_height].
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setTileHeight:))]
        #[unsafe(method_family = none)]
        pub fn set_tile_height(
            &self,
            height: usize,
        );

        /// The raster sample count for the render pass when no attachments are given.
        ///
        /// Availability: macOS 10.15+, Mac Catalyst 13.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(defaultRasterSampleCount))]
        #[unsafe(method_family = none)]
        pub fn default_raster_sample_count(&self) -> usize;

        /// Setter for [`default_raster_sample_count`][Self::default_raster_sample_count].
        ///
        /// Availability: macOS 10.15+, Mac Catalyst 13.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setDefaultRasterSampleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_default_raster_sample_count(
            &self,
            count: usize,
        );

        /// The width, in pixels, to constrain the render target to.
        ///
        /// Defaults to 0. A non-zero value must be less than or equal to the minimum width of all attachments.
        ///
        /// Availability: macOS 10.15+, Mac Catalyst 13.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(renderTargetWidth))]
        #[unsafe(method_family = none)]
        pub fn render_target_width(&self) -> usize;

        /// Setter for [`render_target_width`][Self::render_target_width].
        ///
        /// Availability: macOS 10.15+, Mac Catalyst 13.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setRenderTargetWidth:))]
        #[unsafe(method_family = none)]
        pub fn set_render_target_width(
            &self,
            width: usize,
        );

        /// The height, in pixels, to constrain the render target to.
        ///
        /// Defaults to 0. A non-zero value must be less than or equal to the minimum height of all attachments.
        ///
        /// Availability: macOS 10.15+, Mac Catalyst 13.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(renderTargetHeight))]
        #[unsafe(method_family = none)]
        pub fn render_target_height(&self) -> usize;

        /// Setter for [`render_target_height`][Self::render_target_height].
        ///
        /// Availability: macOS 10.15+, Mac Catalyst 13.0+, iOS 11.0+, tvOS 14.5+
        #[unsafe(method(setRenderTargetHeight:))]
        #[unsafe(method_family = none)]
        pub fn set_render_target_height(
            &self,
            height: usize,
        );

        /// The variable rasterization rate map used when rendering this pass.
        ///
        /// `None`, the default, disables variable rasterization rate. Enabling it lets the pass decrease the
        /// rasterization rate in unimportant regions of screen space.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(rasterizationRateMap))]
        #[unsafe(method_family = none)]
        pub fn rasterization_rate_map(&self) -> Option<Retained<ProtocolObject<dyn MTLRasterizationRateMap>>>;

        /// Setter for [`rasterization_rate_map`][Self::rasterization_rate_map].
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
        #[unsafe(method(setRasterizationRateMap:))]
        #[unsafe(method_family = none)]
        pub fn set_rasterization_rate_map(
            &self,
            map: Option<&ProtocolObject<dyn MTLRasterizationRateMap>>,
        );

        /// An array of sample buffers and associated sample indices.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(sampleBufferAttachments))]
        #[unsafe(method_family = none)]
        pub fn sample_buffer_attachments(&self) -> Retained<MTLRenderPassSampleBufferAttachmentDescriptorArray>;

        /// Whether Metal accumulates visibility results between render encoders or resets them.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(visibilityResultType))]
        #[unsafe(method_family = none)]
        pub fn visibility_result_type(&self) -> MTLVisibilityResultType;

        /// Setter for [`visibility_result_type`][Self::visibility_result_type].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setVisibilityResultType:))]
        #[unsafe(method_family = none)]
        pub fn set_visibility_result_type(
            &self,
            visibility_result_type: MTLVisibilityResultType,
        );

        /// Whether the render pass supports color attachment mapping.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(supportColorAttachmentMapping))]
        #[unsafe(method_family = none)]
        pub fn support_color_attachment_mapping(&self) -> bool;

        /// Setter for [`support_color_attachment_mapping`][Self::support_color_attachment_mapping].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setSupportColorAttachmentMapping:))]
        #[unsafe(method_family = none)]
        pub fn set_support_color_attachment_mapping(
            &self,
            enabled: bool,
        );
    );
}

impl MTLRenderPassDescriptor {
    /// Configures the custom sample positions used in MSAA rendering (when the sample count is greater than 1).
    ///
    /// The slice length must be a valid sample count, or 0 to disable custom sample positions.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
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
    /// The result is empty when no custom sample positions are configured.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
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

/// Methods declared on superclass `NSObject`.
impl MTLRenderPassDescriptor {
    extern_methods!(
        /// Initializes a newly allocated render pass descriptor with default attachments.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a render pass descriptor with default attachments.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRenderPassDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        depth_attachment: Option<&MTLRenderPassDepthAttachmentDescriptor>,
        stencil_attachment: Option<&MTLRenderPassStencilAttachmentDescriptor>,
        visibility_result_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        render_target_array_length: Option<usize>,
        imageblock_sample_length: Option<usize>,
        threadgroup_memory_length: Option<usize>,
        tile_width: Option<usize>,
        tile_height: Option<usize>,
        default_raster_sample_count: Option<usize>,
        render_target_width: Option<usize>,
        render_target_height: Option<usize>,
        rasterization_rate_map: Option<&ProtocolObject<dyn MTLRasterizationRateMap>>,
        visibility_result_type: Option<MTLVisibilityResultType>,
        support_color_attachment_mapping: Option<bool>,
        sample_positions: Option<&[MTLSamplePosition]>,
        color_attachments: Option<&[&MTLRenderPassColorAttachmentDescriptor]>,
        sample_buffer_attachments: Option<&[&MTLRenderPassSampleBufferAttachmentDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(depth_attachment) = depth_attachment {
            descriptor.set_depth_attachment(Some(depth_attachment));
        }
        if let Some(stencil_attachment) = stencil_attachment {
            descriptor.set_stencil_attachment(Some(stencil_attachment));
        }
        if let Some(visibility_result_buffer) = visibility_result_buffer {
            descriptor.set_visibility_result_buffer(Some(visibility_result_buffer));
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
        if let Some(sample_buffer_attachments) = sample_buffer_attachments {
            for (index, sample_buffer_attachment) in sample_buffer_attachments.iter().enumerate() {
                descriptor.sample_buffer_attachments().set(index, Some(sample_buffer_attachment));
            }
        }
        descriptor
    }
}

#[cfg(all(test, feature = "bon"))]
mod tests {
    use super::{MTLRenderPassColorAttachmentDescriptor, MTLRenderPassDescriptor};
    use crate::{MTLClearColor, MTLLoadAction, MTLStoreAction};

    #[test]
    fn builder_copies_attachments_with_inherited_and_own_members() {
        let descriptor = MTLRenderPassDescriptor::builder()
            .color_attachments(&[&MTLRenderPassColorAttachmentDescriptor::builder()
                .load_action(MTLLoadAction::CLEAR)
                .store_action(MTLStoreAction::STORE)
                .clear_color(MTLClearColor::new(0.25, 0.5, 0.75, 1.0))
                .build()])
            .build();

        let color_attachment = descriptor.color_attachments().get(0);
        assert_eq!(color_attachment.load_action(), MTLLoadAction::CLEAR);
        assert_eq!(color_attachment.store_action(), MTLStoreAction::STORE);
        assert_eq!(color_attachment.clear_color().blue, 0.75);
    }
}
