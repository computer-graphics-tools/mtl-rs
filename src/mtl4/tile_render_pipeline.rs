use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::*;

extern_class!(
    /// Groups together properties you use to create a tile render pipeline state object.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4tilerenderpipelinedescriptor?language=objc)
    #[unsafe(super(MTL4PipelineDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4TileRenderPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4TileRenderPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTL4TileRenderPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4TileRenderPipelineDescriptor {}
);

impl MTL4TileRenderPipelineDescriptor {
    extern_methods!(
        /// Configures the tile function that the render pipeline executes for each tile in the tile shader stage.
        #[unsafe(method(tileFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn tile_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`tile_function_descriptor`][Self::tile_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setTileFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_tile_function_descriptor(
            &self,
            tile_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Configures the number of samples per pixel used for multisampling.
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

        /// Access an array of descriptors that configure the properties of each color attachment in the tile render
        /// pipeline.
        #[unsafe(method(colorAttachments))]
        #[unsafe(method_family = none)]
        pub fn color_attachments(&self) -> Retained<MTLTileRenderPipelineColorAttachmentDescriptorArray>;

        /// Indicating whether the size of the threadgroup matches the size of a tile in the render pipeline.
        #[unsafe(method(threadgroupSizeMatchesTileSize))]
        #[unsafe(method_family = none)]
        pub fn threadgroup_size_matches_tile_size(&self) -> bool;

        /// Setter for [`threadgroup_size_matches_tile_size`][Self::threadgroup_size_matches_tile_size].
        #[unsafe(method(setThreadgroupSizeMatchesTileSize:))]
        #[unsafe(method_family = none)]
        pub fn set_threadgroup_size_matches_tile_size(
            &self,
            threadgroup_size_matches_tile_size: bool,
        );

        /// Sets the maximum number of threads that the GPU can execute simultaneously within a single threadgroup in
        /// the tile render pipeline.
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_threadgroup`][Self::max_total_threads_per_threadgroup].
        #[unsafe(method(setMaxTotalThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_threadgroup(
            &self,
            max_total_threads_per_threadgroup: usize,
        );

        /// Sets the required number of threads per threadgroup for tile dispatches.
        ///
        /// This value is typically optional, except in the cases where the tile function that [`tile_function_descriptor`][Self::tile_function_descriptor]
        /// references uses `CooperativeTensors`. In this case, you need to provide a non-zero value to this property.
        ///
        /// Additionally, when you set this value, the `threads_per_tile` argument of any tile dispatch needs to match it.
        ///
        /// Setting this value to a size of 0 in every dimension disables this property.
        #[unsafe(method(requiredThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_threadgroup`][Self::required_threads_per_threadgroup].
        #[unsafe(method(setRequiredThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_threadgroup(
            &self,
            required_threads_per_threadgroup: MTLSize,
        );

        /// Configures an object that contains information about functions to link to the tile render pipeline
        /// when Metal builds it.
        #[unsafe(method(staticLinkingDescriptor))]
        #[unsafe(method_family = none)]
        pub fn static_linking_descriptor(&self) -> Retained<MTL4StaticLinkingDescriptor>;

        /// Setter for [`static_linking_descriptor`][Self::static_linking_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        /// Passing `None` resets it to a default descriptor.
        #[unsafe(method(setStaticLinkingDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_static_linking_descriptor(
            &self,
            static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        );

        /// Indicates whether the pipeline supports linking binary functions.
        #[unsafe(method(supportBinaryLinking))]
        #[unsafe(method_family = none)]
        pub fn support_binary_linking(&self) -> bool;

        /// Setter for [`support_binary_linking`][Self::support_binary_linking].
        #[unsafe(method(setSupportBinaryLinking:))]
        #[unsafe(method_family = none)]
        pub fn set_support_binary_linking(
            &self,
            support_binary_linking: bool,
        );

        /// Resets the descriptor to the default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4TileRenderPipelineDescriptor {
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
impl MTL4TileRenderPipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<&MTL4PipelineOptions>,
        label: Option<&str>,
        tile_function_descriptor: Option<&MTL4FunctionDescriptor>,
        raster_sample_count: Option<usize>,
        threadgroup_size_matches_tile_size: Option<bool>,
        max_total_threads_per_threadgroup: Option<usize>,
        required_threads_per_threadgroup: Option<MTLSize>,
        static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        support_binary_linking: Option<bool>,
        color_attachments: Option<&[&MTLTileRenderPipelineColorAttachmentDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(options) = options {
            descriptor.set_options(Some(options));
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(tile_function_descriptor) = tile_function_descriptor {
            descriptor.set_tile_function_descriptor(Some(tile_function_descriptor));
        }
        if let Some(raster_sample_count) = raster_sample_count {
            descriptor.set_raster_sample_count(raster_sample_count);
        }
        if let Some(threadgroup_size_matches_tile_size) = threadgroup_size_matches_tile_size {
            descriptor.set_threadgroup_size_matches_tile_size(threadgroup_size_matches_tile_size);
        }
        if let Some(max_total_threads_per_threadgroup) = max_total_threads_per_threadgroup {
            descriptor.set_max_total_threads_per_threadgroup(max_total_threads_per_threadgroup);
        }
        if let Some(required_threads_per_threadgroup) = required_threads_per_threadgroup {
            descriptor.set_required_threads_per_threadgroup(required_threads_per_threadgroup);
        }
        if let Some(static_linking_descriptor) = static_linking_descriptor {
            descriptor.set_static_linking_descriptor(Some(static_linking_descriptor));
        }
        if let Some(support_binary_linking) = support_binary_linking {
            descriptor.set_support_binary_linking(support_binary_linking);
        }
        if let Some(color_attachments) = color_attachments {
            for (index, color_attachment) in color_attachments.iter().enumerate() {
                descriptor.color_attachments().set(index, Some(color_attachment));
            }
        }
        descriptor
    }
}
