use objc2::{
    encode::{Encode, Encoding, RefEncode},
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::ProtocolObject,
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObject, NSObjectProtocol};

use crate::*;

/// Enumerates possible behaviors of how a pipeline maps its logical outputs to its color attachments.
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4logicaltophysicalcolorattachmentmappingstate?language=objc)
// NS_ENUM
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4LogicalToPhysicalColorAttachmentMappingState(pub isize);
impl MTL4LogicalToPhysicalColorAttachmentMappingState {
    /// Treats the logical color attachment descriptor array for render and tile render pipelines to match the physical one.
    ///
    /// This is the default behavior, which produces an identity mapping.
    #[doc(alias = "MTL4LogicalToPhysicalColorAttachmentMappingStateIdentity")]
    pub const IDENTITY: Self = Self(0);
    /// Deduces the color attachment mapping by inheriting it from the color attachment map of the current encoder.
    ///
    /// This setting instructs the pipeline state to inherit the color attachment map of the current
    /// render encoder:
    /// - For an [`MTL4RenderCommandEncoder`], call its [`MTL4RenderCommandEncoder::set_color_attachment_map`] method.
    /// - For an [`MTLRenderCommandEncoder`], call its [`MTLRenderCommandEncoder::set_color_attachment_map`] method.
    #[doc(alias = "MTL4LogicalToPhysicalColorAttachmentMappingStateInherited")]
    pub const INHERITED: Self = Self(1);
}

unsafe impl Encode for MTL4LogicalToPhysicalColorAttachmentMappingState {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTL4LogicalToPhysicalColorAttachmentMappingState {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_class!(
    /// Groups together properties of a color attachment for an MTL4 render pipeline.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4renderpipelinecolorattachmentdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4RenderPipelineColorAttachmentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4RenderPipelineColorAttachmentDescriptor {}
);

unsafe impl CopyingHelper for MTL4RenderPipelineColorAttachmentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4RenderPipelineColorAttachmentDescriptor {}
);

impl MTL4RenderPipelineColorAttachmentDescriptor {
    extern_methods!(
        /// Configures the pixel format.
        ///
        /// This property defaults to [`MTLPixelFormat::INVALID`].
        #[unsafe(method(pixelFormat))]
        #[unsafe(method_family = none)]
        pub fn pixel_format(&self) -> MTLPixelFormat;

        /// Setter for [`pixel_format`][Self::pixel_format].
        #[unsafe(method(setPixelFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_pixel_format(
            &self,
            pixel_format: MTLPixelFormat,
        );

        /// Configure the blend state for color attachments the pipeline state uses.
        ///
        /// This property's default value is [`MTL4BlendState::DISABLED`].
        #[unsafe(method(blendingState))]
        #[unsafe(method_family = none)]
        pub fn blending_state(&self) -> MTL4BlendState;

        /// Setter for [`blending_state`][Self::blending_state].
        #[unsafe(method(setBlendingState:))]
        #[unsafe(method_family = none)]
        pub fn set_blending_state(
            &self,
            blending_state: MTL4BlendState,
        );

        /// Configures the source RGB blend factor.
        ///
        /// This property defaults to [`MTLBlendFactor::ONE`].
        #[unsafe(method(sourceRGBBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn source_rgb_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`source_rgb_blend_factor`][Self::source_rgb_blend_factor].
        #[unsafe(method(setSourceRGBBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_source_rgb_blend_factor(
            &self,
            source_rgb_blend_factor: MTLBlendFactor,
        );

        /// Configures the destination RGB blend factor.
        ///
        /// This property defaults to [`MTLBlendFactor::ZERO`].
        #[unsafe(method(destinationRGBBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn destination_rgb_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`destination_rgb_blend_factor`][Self::destination_rgb_blend_factor].
        #[unsafe(method(setDestinationRGBBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_destination_rgb_blend_factor(
            &self,
            destination_rgb_blend_factor: MTLBlendFactor,
        );

        /// Configures the RGB blend operation.
        ///
        /// This property defaults to [`MTLBlendOperation::ADD`].
        #[unsafe(method(rgbBlendOperation))]
        #[unsafe(method_family = none)]
        pub fn rgb_blend_operation(&self) -> MTLBlendOperation;

        /// Setter for [`rgb_blend_operation`][Self::rgb_blend_operation].
        #[unsafe(method(setRgbBlendOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_rgb_blend_operation(
            &self,
            rgb_blend_operation: MTLBlendOperation,
        );

        /// Configures the source-alpha blend factor.
        ///
        /// This property defaults to [`MTLBlendFactor::ONE`].
        #[unsafe(method(sourceAlphaBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn source_alpha_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`source_alpha_blend_factor`][Self::source_alpha_blend_factor].
        #[unsafe(method(setSourceAlphaBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_source_alpha_blend_factor(
            &self,
            source_alpha_blend_factor: MTLBlendFactor,
        );

        /// Configures the destination-alpha blend factor.
        ///
        /// This property defaults to [`MTLBlendFactor::ZERO`].
        #[unsafe(method(destinationAlphaBlendFactor))]
        #[unsafe(method_family = none)]
        pub fn destination_alpha_blend_factor(&self) -> MTLBlendFactor;

        /// Setter for [`destination_alpha_blend_factor`][Self::destination_alpha_blend_factor].
        #[unsafe(method(setDestinationAlphaBlendFactor:))]
        #[unsafe(method_family = none)]
        pub fn set_destination_alpha_blend_factor(
            &self,
            destination_alpha_blend_factor: MTLBlendFactor,
        );

        /// Configures the alpha blending operation.
        ///
        /// This property defaults to [`MTLBlendOperation::ADD`].
        #[unsafe(method(alphaBlendOperation))]
        #[unsafe(method_family = none)]
        pub fn alpha_blend_operation(&self) -> MTLBlendOperation;

        /// Setter for [`alpha_blend_operation`][Self::alpha_blend_operation].
        #[unsafe(method(setAlphaBlendOperation:))]
        #[unsafe(method_family = none)]
        pub fn set_alpha_blend_operation(
            &self,
            alpha_blend_operation: MTLBlendOperation,
        );

        /// Configures the color write mask.
        ///
        /// This property defaults to [`MTLColorWriteMask::All`].
        #[unsafe(method(writeMask))]
        #[unsafe(method_family = none)]
        pub fn write_mask(&self) -> MTLColorWriteMask;

        /// Setter for [`write_mask`][Self::write_mask].
        #[unsafe(method(setWriteMask:))]
        #[unsafe(method_family = none)]
        pub fn set_write_mask(
            &self,
            write_mask: MTLColorWriteMask,
        );

        /// Resets this descriptor to its default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4RenderPipelineColorAttachmentDescriptor {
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
impl MTL4RenderPipelineColorAttachmentDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        pixel_format: Option<MTLPixelFormat>,
        blending_state: Option<MTL4BlendState>,
        source_rgb_blend_factor: Option<MTLBlendFactor>,
        destination_rgb_blend_factor: Option<MTLBlendFactor>,
        rgb_blend_operation: Option<MTLBlendOperation>,
        source_alpha_blend_factor: Option<MTLBlendFactor>,
        destination_alpha_blend_factor: Option<MTLBlendFactor>,
        alpha_blend_operation: Option<MTLBlendOperation>,
        write_mask: Option<MTLColorWriteMask>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(pixel_format) = pixel_format {
            descriptor.set_pixel_format(pixel_format);
        }
        if let Some(blending_state) = blending_state {
            descriptor.set_blending_state(blending_state);
        }
        if let Some(source_rgb_blend_factor) = source_rgb_blend_factor {
            descriptor.set_source_rgb_blend_factor(source_rgb_blend_factor);
        }
        if let Some(destination_rgb_blend_factor) = destination_rgb_blend_factor {
            descriptor.set_destination_rgb_blend_factor(destination_rgb_blend_factor);
        }
        if let Some(rgb_blend_operation) = rgb_blend_operation {
            descriptor.set_rgb_blend_operation(rgb_blend_operation);
        }
        if let Some(source_alpha_blend_factor) = source_alpha_blend_factor {
            descriptor.set_source_alpha_blend_factor(source_alpha_blend_factor);
        }
        if let Some(destination_alpha_blend_factor) = destination_alpha_blend_factor {
            descriptor.set_destination_alpha_blend_factor(destination_alpha_blend_factor);
        }
        if let Some(alpha_blend_operation) = alpha_blend_operation {
            descriptor.set_alpha_blend_operation(alpha_blend_operation);
        }
        if let Some(write_mask) = write_mask {
            descriptor.set_write_mask(write_mask);
        }
        descriptor
    }
}

extern_class!(
    /// An array of color attachment descriptions for a render pipeline.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4renderpipelinecolorattachmentdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4RenderPipelineColorAttachmentDescriptorArray;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4RenderPipelineColorAttachmentDescriptorArray {}
);

unsafe impl CopyingHelper for MTL4RenderPipelineColorAttachmentDescriptorArray {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4RenderPipelineColorAttachmentDescriptorArray {}
);

impl MTL4RenderPipelineColorAttachmentDescriptorArray {
    extern_methods!(
        /// Resets the elements of the descriptor array
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );

    /// Accesses the color attachment at `attachment_index`.
    pub fn get(
        &self,
        attachment_index: usize,
    ) -> Retained<MTL4RenderPipelineColorAttachmentDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: attachment_index] }
    }

    /// Sets `attachment` as the descriptor of the attachment at `attachment_index` within the array.
    ///
    /// This method offers copy semantics. You can safely pass `None` at any legal index, which resets that
    /// attachment descriptor's state to its default values.
    pub fn set(
        &self,
        attachment_index: usize,
        attachment: Option<&MTL4RenderPipelineColorAttachmentDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: attachment, atIndexedSubscript: attachment_index];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4RenderPipelineColorAttachmentDescriptorArray {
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

extern_class!(
    /// Allows you to specify additional binary functions to link to each stage of a render pipeline.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4renderpipelinebinaryfunctionsdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4RenderPipelineBinaryFunctionsDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4RenderPipelineBinaryFunctionsDescriptor {}
);

unsafe impl CopyingHelper for MTL4RenderPipelineBinaryFunctionsDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4RenderPipelineBinaryFunctionsDescriptor {}
);

impl MTL4RenderPipelineBinaryFunctionsDescriptor {
    extern_methods!(
        /// Resets this descriptor to its default state.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );

    /// Provides an array of binary functions representing additional binary vertex shader functions.
    pub fn vertex_additional_binary_functions(
        &self
    ) -> Option<Box<[Retained<ProtocolObject<dyn MTL4BinaryFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTL4BinaryFunction>>>> =
            unsafe { msg_send![self, vertexAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`vertex_additional_binary_functions`][Self::vertex_additional_binary_functions].
    ///
    /// The array is copied when set.
    pub fn set_vertex_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setVertexAdditionalBinaryFunctions: functions.as_deref()];
        }
    }

    /// Provides an array of binary functions representing additional binary fragment shader functions.
    pub fn fragment_additional_binary_functions(
        &self
    ) -> Option<Box<[Retained<ProtocolObject<dyn MTL4BinaryFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTL4BinaryFunction>>>> =
            unsafe { msg_send![self, fragmentAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`fragment_additional_binary_functions`][Self::fragment_additional_binary_functions].
    ///
    /// The array is copied when set.
    pub fn set_fragment_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setFragmentAdditionalBinaryFunctions: functions.as_deref()];
        }
    }

    /// Provides an array of binary functions representing additional binary tile shader functions.
    pub fn tile_additional_binary_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTL4BinaryFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTL4BinaryFunction>>>> =
            unsafe { msg_send![self, tileAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`tile_additional_binary_functions`][Self::tile_additional_binary_functions].
    ///
    /// The array is copied when set.
    pub fn set_tile_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setTileAdditionalBinaryFunctions: functions.as_deref()];
        }
    }

    /// Provides an array of binary functions representing additional binary object shader functions.
    pub fn object_additional_binary_functions(
        &self
    ) -> Option<Box<[Retained<ProtocolObject<dyn MTL4BinaryFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTL4BinaryFunction>>>> =
            unsafe { msg_send![self, objectAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`object_additional_binary_functions`][Self::object_additional_binary_functions].
    ///
    /// The array is copied when set.
    pub fn set_object_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setObjectAdditionalBinaryFunctions: functions.as_deref()];
        }
    }

    /// Provides an array of binary functions representing additional binary mesh shader functions.
    pub fn mesh_additional_binary_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTL4BinaryFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTL4BinaryFunction>>>> =
            unsafe { msg_send![self, meshAdditionalBinaryFunctions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Setter for [`mesh_additional_binary_functions`][Self::mesh_additional_binary_functions].
    ///
    /// The array is copied when set.
    pub fn set_mesh_additional_binary_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setMeshAdditionalBinaryFunctions: functions.as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTL4RenderPipelineBinaryFunctionsDescriptor {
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
impl MTL4RenderPipelineBinaryFunctionsDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        vertex_additional_binary_functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
        fragment_additional_binary_functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
        tile_additional_binary_functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
        object_additional_binary_functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
        mesh_additional_binary_functions: Option<&[&ProtocolObject<dyn MTL4BinaryFunction>]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(vertex_additional_binary_functions) = vertex_additional_binary_functions {
            descriptor.set_vertex_additional_binary_functions(Some(vertex_additional_binary_functions));
        }
        if let Some(fragment_additional_binary_functions) = fragment_additional_binary_functions {
            descriptor.set_fragment_additional_binary_functions(Some(fragment_additional_binary_functions));
        }
        if let Some(tile_additional_binary_functions) = tile_additional_binary_functions {
            descriptor.set_tile_additional_binary_functions(Some(tile_additional_binary_functions));
        }
        if let Some(object_additional_binary_functions) = object_additional_binary_functions {
            descriptor.set_object_additional_binary_functions(Some(object_additional_binary_functions));
        }
        if let Some(mesh_additional_binary_functions) = mesh_additional_binary_functions {
            descriptor.set_mesh_additional_binary_functions(Some(mesh_additional_binary_functions));
        }
        descriptor
    }
}

extern_class!(
    /// Groups together properties to create a render pipeline state object.
    ///
    /// Compared to [`MTLRenderPipelineDescriptor`], this interface doesn't offer a mechanism to hint to Metal mutability of
    /// vertex and fragment buffers. Additionally, using this descriptor, you don't specify binary archives.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4renderpipelinedescriptor?language=objc)
    #[unsafe(super(MTL4PipelineDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4RenderPipelineDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4RenderPipelineDescriptor {}
);

unsafe impl CopyingHelper for MTL4RenderPipelineDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4RenderPipelineDescriptor {}
);

impl MTL4RenderPipelineDescriptor {
    extern_methods!(
        /// Assigns the shader function that this pipeline executes for each vertex.
        #[unsafe(method(vertexFunctionDescriptor))]
        #[unsafe(method_family = none)]
        pub fn vertex_function_descriptor(&self) -> Option<Retained<MTL4FunctionDescriptor>>;

        /// Setter for [`vertex_function_descriptor`][Self::vertex_function_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setVertexFunctionDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_function_descriptor(
            &self,
            vertex_function_descriptor: Option<&MTL4FunctionDescriptor>,
        );

        /// Assigns the shader function that this pipeline executes for each fragment.
        ///
        /// When you don't specify a fragment function, you need to disable rasterization by calling
        /// [`set_rasterization_enabled(false)`][Self::set_rasterization_enabled].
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

        /// Configures an optional vertex descriptor for the vertex input.
        ///
        /// A vertex descriptor specifies the layout of your vertex data, allowing your vertex shaders to access the content
        /// in your vertex arrays via the `[[stage_in]]` attribute in Metal Shading Language.
        #[unsafe(method(vertexDescriptor))]
        #[unsafe(method_family = none)]
        pub fn vertex_descriptor(&self) -> Option<Retained<MTLVertexDescriptor>>;

        /// Setter for [`vertex_descriptor`][Self::vertex_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        #[unsafe(method(setVertexDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_descriptor(
            &self,
            vertex_descriptor: Option<&MTLVertexDescriptor>,
        );

        /// Controls the number of samples this pipeline applies for each fragment.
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

        /// Assigns type of primitive topology this pipeline renders.
        #[unsafe(method(inputPrimitiveTopology))]
        #[unsafe(method_family = none)]
        pub fn input_primitive_topology(&self) -> MTLPrimitiveTopologyClass;

        /// Setter for [`input_primitive_topology`][Self::input_primitive_topology].
        #[unsafe(method(setInputPrimitiveTopology:))]
        #[unsafe(method_family = none)]
        pub fn set_input_primitive_topology(
            &self,
            input_primitive_topology: MTLPrimitiveTopologyClass,
        );

        /// Provides static linking information for the vertex stage of the render pipeline.
        ///
        /// Use this property to link extra shader functions to the vertex stage of the render pipeline.
        #[unsafe(method(vertexStaticLinkingDescriptor))]
        #[unsafe(method_family = none)]
        pub fn vertex_static_linking_descriptor(&self) -> Retained<MTL4StaticLinkingDescriptor>;

        /// Setter for [`vertex_static_linking_descriptor`][Self::vertex_static_linking_descriptor].
        ///
        /// This is [copied][objc2_foundation::NSCopying::copy] when set.
        /// Passing `None` resets it to a default descriptor.
        #[unsafe(method(setVertexStaticLinkingDescriptor:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_static_linking_descriptor(
            &self,
            vertex_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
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

        /// Indicates whether you can use the render pipeline to create new pipelines by
        /// adding binary functions to the vertex shader function’s callable functions list.
        #[unsafe(method(supportVertexBinaryLinking))]
        #[unsafe(method_family = none)]
        pub fn support_vertex_binary_linking(&self) -> bool;

        /// Setter for [`support_vertex_binary_linking`][Self::support_vertex_binary_linking].
        #[unsafe(method(setSupportVertexBinaryLinking:))]
        #[unsafe(method_family = none)]
        pub fn set_support_vertex_binary_linking(
            &self,
            support_vertex_binary_linking: bool,
        );

        /// Indicates whether you can use the pipeline to create new pipelines by
        /// adding binary functions to the fragment shader function’s callable functions list.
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

        /// Configures a logical-to-physical rendering remap state.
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
impl MTL4RenderPipelineDescriptor {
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
impl MTL4RenderPipelineDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        options: Option<&MTL4PipelineOptions>,
        label: Option<&str>,
        vertex_function_descriptor: Option<&MTL4FunctionDescriptor>,
        fragment_function_descriptor: Option<&MTL4FunctionDescriptor>,
        vertex_descriptor: Option<&MTLVertexDescriptor>,
        raster_sample_count: Option<usize>,
        alpha_to_coverage_state: Option<MTL4AlphaToCoverageState>,
        alpha_to_one_state: Option<MTL4AlphaToOneState>,
        rasterization_enabled: Option<bool>,
        max_vertex_amplification_count: Option<usize>,
        input_primitive_topology: Option<MTLPrimitiveTopologyClass>,
        vertex_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        fragment_static_linking_descriptor: Option<&MTL4StaticLinkingDescriptor>,
        support_vertex_binary_linking: Option<bool>,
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
        if let Some(vertex_function_descriptor) = vertex_function_descriptor {
            descriptor.set_vertex_function_descriptor(Some(vertex_function_descriptor));
        }
        if let Some(fragment_function_descriptor) = fragment_function_descriptor {
            descriptor.set_fragment_function_descriptor(Some(fragment_function_descriptor));
        }
        if let Some(vertex_descriptor) = vertex_descriptor {
            descriptor.set_vertex_descriptor(Some(vertex_descriptor));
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
        if let Some(input_primitive_topology) = input_primitive_topology {
            descriptor.set_input_primitive_topology(input_primitive_topology);
        }
        if let Some(vertex_static_linking_descriptor) = vertex_static_linking_descriptor {
            descriptor.set_vertex_static_linking_descriptor(Some(vertex_static_linking_descriptor));
        }
        if let Some(fragment_static_linking_descriptor) = fragment_static_linking_descriptor {
            descriptor.set_fragment_static_linking_descriptor(Some(fragment_static_linking_descriptor));
        }
        if let Some(support_vertex_binary_linking) = support_vertex_binary_linking {
            descriptor.set_support_vertex_binary_linking(support_vertex_binary_linking);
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
