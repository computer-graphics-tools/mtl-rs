use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol, NSString};

use crate::{
    MTLBinaryArchive, MTLDynamicLibrary, MTLFunction, MTLLinkedFunctions, MTLPipelineBufferDescriptorArray,
    MTLShaderValidation, MTLSize, MTLTileRenderPipelineColorAttachmentDescriptorArray,
};
#[cfg(feature = "bon")]
use crate::{MTLPipelineBufferDescriptor, MTLTileRenderPipelineColorAttachmentDescriptor};

extern_class!(
    /// The configuration used to create a tile shader [`MTLRenderPipelineState`](crate::MTLRenderPipelineState).
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltilerenderpipelinedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTileRenderPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTileRenderPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTLTileRenderPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTileRenderPipelineDescriptor {}
);

impl MTLTileRenderPipelineDescriptor {
    extern_methods!(
        /// The kernel or fragment function that serves as the tile shader for this pipeline.
        ///
        /// Both kernel-based and fragment-based tile pipeline dispatches barrier against previous draws and
        /// other dispatches. Kernel-based pipelines wait until all prior access to the tile completes;
        /// fragment-based pipelines only wait until all prior access to the fragment's location completes.
        #[unsafe(method(tileFunction))]
        #[unsafe(method_family = none)]
        pub fn tile_function(&self) -> Option<Retained<ProtocolObject<dyn MTLFunction>>>;

        /// Setter for [`tile_function`][Self::tile_function].
        #[unsafe(method(setTileFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_tile_function(
            &self,
            tile_function: &ProtocolObject<dyn MTLFunction>,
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

        /// The color attachments of the render pass in which this pipeline is used.
        #[unsafe(method(colorAttachments))]
        #[unsafe(method_family = none)]
        pub fn color_attachments(&self) -> Retained<MTLTileRenderPipelineColorAttachmentDescriptorArray>;

        /// Whether all threadgroups associated with this pipeline cover tiles entirely.
        ///
        /// Metal can optimize code generation for this case.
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

        /// The mutability of the buffers the tile function uses.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+
        #[unsafe(method(tileBuffers))]
        #[unsafe(method_family = none)]
        pub fn tile_buffers(&self) -> Retained<MTLPipelineBufferDescriptorArray>;

        /// The maximum total number of threads in a threadgroup, or zero if not set.
        ///
        /// Availability: macOS 10.15+, iOS 12.0+
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_threadgroup(&self) -> usize;

        /// Setter for [`max_total_threads_per_threadgroup`][Self::max_total_threads_per_threadgroup].
        ///
        /// Availability: macOS 10.15+, iOS 12.0+
        #[unsafe(method(setMaxTotalThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_threadgroup(
            &self,
            max_total_threads_per_threadgroup: usize,
        );

        /// The set of functions linked with the pipeline state and accessed from the tile function.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(linkedFunctions))]
        #[unsafe(method_family = none)]
        pub fn linked_functions(&self) -> Retained<MTLLinkedFunctions>;

        /// Setter for [`linked_functions`][Self::linked_functions].
        ///
        /// The value is copied; `None` resets it to an empty set.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+
        #[unsafe(method(setLinkedFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_linked_functions(
            &self,
            linked_functions: Option<&MTLLinkedFunctions>,
        );

        /// Whether the pipeline supports creating a new pipeline by adding binary functions.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(supportAddingBinaryFunctions))]
        #[unsafe(method_family = none)]
        pub fn support_adding_binary_functions(&self) -> bool;

        /// Setter for [`support_adding_binary_functions`][Self::support_adding_binary_functions].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setSupportAddingBinaryFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_support_adding_binary_functions(
            &self,
            support_adding_binary_functions: bool,
        );

        /// The maximum call stack depth, in stack frames, of the tile function. Defaults to 1 additional frame.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(maxCallStackDepth))]
        #[unsafe(method_family = none)]
        pub fn max_call_stack_depth(&self) -> usize;

        /// Setter for [`max_call_stack_depth`][Self::max_call_stack_depth].
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        #[unsafe(method(setMaxCallStackDepth:))]
        #[unsafe(method_family = none)]
        pub fn set_max_call_stack_depth(
            &self,
            max_call_stack_depth: usize,
        );

        /// Restores all tile pipeline descriptor properties to their default values.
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

        /// The required threads per threadgroup during tile dispatches.
        ///
        /// When set, the `threads_per_tile` argument of every tile dispatch must match this value. A size of 0
        /// in every dimension disables the requirement.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_threadgroup(&self) -> MTLSize;

        /// Setter for [`required_threads_per_threadgroup`][Self::required_threads_per_threadgroup].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setRequiredThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_threadgroup(
            &self,
            required_threads_per_threadgroup: MTLSize,
        );
    );
}

impl MTLTileRenderPipelineDescriptor {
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

    /// The dynamic libraries used to resolve external symbols before the dependent libraries.
    ///
    /// Typical workflows record dependent libraries at compile time through the compile options instead. Use this
    /// to override symbols from dependent libraries, or to provide dynamically created libraries that have no
    /// stable install name to load from the file system.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn preloaded_libraries(&self) -> Box<[Retained<ProtocolObject<dyn MTLDynamicLibrary>>]> {
        let libraries: Retained<NSArray<ProtocolObject<dyn MTLDynamicLibrary>>> =
            unsafe { msg_send![self, preloadedLibraries] };
        libraries.to_vec().into_boxed_slice()
    }

    /// Setter for [`preloaded_libraries`][Self::preloaded_libraries].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn set_preloaded_libraries(
        &self,
        libraries: &[&ProtocolObject<dyn MTLDynamicLibrary>],
    ) {
        let libraries = NSArray::from_slice(libraries);
        unsafe {
            let _: () = msg_send![self, setPreloadedLibraries: &*libraries];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLTileRenderPipelineDescriptor {
    extern_methods!(
        /// Initializes a newly allocated tile render pipeline descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a tile render pipeline descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLTileRenderPipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        tile_function: Option<&ProtocolObject<dyn MTLFunction>>,
        raster_sample_count: Option<usize>,
        threadgroup_size_matches_tile_size: Option<bool>,
        max_total_threads_per_threadgroup: Option<usize>,
        linked_functions: Option<&MTLLinkedFunctions>,
        support_adding_binary_functions: Option<bool>,
        max_call_stack_depth: Option<usize>,
        shader_validation: Option<MTLShaderValidation>,
        required_threads_per_threadgroup: Option<MTLSize>,
        label: Option<&str>,
        binary_archives: Option<&[&ProtocolObject<dyn MTLBinaryArchive>]>,
        preloaded_libraries: Option<&[&ProtocolObject<dyn MTLDynamicLibrary>]>,
        color_attachments: Option<&[&MTLTileRenderPipelineColorAttachmentDescriptor]>,
        tile_buffers: Option<&[&MTLPipelineBufferDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(tile_function) = tile_function {
            descriptor.set_tile_function(tile_function);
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
        if let Some(linked_functions) = linked_functions {
            descriptor.set_linked_functions(Some(linked_functions));
        }
        if let Some(support_adding_binary_functions) = support_adding_binary_functions {
            descriptor.set_support_adding_binary_functions(support_adding_binary_functions);
        }
        if let Some(max_call_stack_depth) = max_call_stack_depth {
            descriptor.set_max_call_stack_depth(max_call_stack_depth);
        }
        if let Some(shader_validation) = shader_validation {
            descriptor.set_shader_validation(shader_validation);
        }
        if let Some(required_threads_per_threadgroup) = required_threads_per_threadgroup {
            descriptor.set_required_threads_per_threadgroup(required_threads_per_threadgroup);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(binary_archives) = binary_archives {
            descriptor.set_binary_archives(Some(binary_archives));
        }
        if let Some(preloaded_libraries) = preloaded_libraries {
            descriptor.set_preloaded_libraries(preloaded_libraries);
        }
        if let Some(color_attachments) = color_attachments {
            for (index, color_attachment) in color_attachments.iter().enumerate() {
                descriptor.color_attachments().set(index, Some(color_attachment));
            }
        }
        if let Some(tile_buffers) = tile_buffers {
            for (index, tile_buffer) in tile_buffers.iter().enumerate() {
                descriptor.tile_buffers().set(index, Some(tile_buffer));
            }
        }
        descriptor
    }
}
