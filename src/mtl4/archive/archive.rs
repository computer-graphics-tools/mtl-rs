use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{
    MTL4BinaryFunction, MTL4BinaryFunctionDescriptor, MTL4ComputePipelineDescriptor, MTL4PipelineDescriptor,
    MTL4PipelineStageDynamicLinkingDescriptor, MTL4RenderPipelineDynamicLinkingDescriptor, MTLComputePipelineState,
    MTLRenderPipelineState, MetalError, MetalErrorBridge,
};

extern_protocol!(
    /// A read-only container that stores pipeline states from a shader compiler.
    ///
    /// The pipeline states can have intermediate representation (IR) binaries, GPU- and system-specific
    /// binaries, or a combination.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4archive?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4archive):
    ///
    /// > `protocol MTL4Archive : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTL4Archive: NSObjectProtocol + Send + Sync {}
);

/// Rust-native methods of [`MTL4Archive`].
pub trait MTL4ArchiveExt: MTL4Archive + Message {
    /// Creates a compute pipeline state from the archive.
    ///
    /// # Arguments
    ///
    /// * `descriptor` - A compute pipeline descriptor.
    /// * `dynamic_linking_descriptor` - Optional additional properties to link other functions with the
    ///   pipeline.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the pipeline state.
    fn new_compute_pipeline_state(
        &self,
        descriptor: &MTL4ComputePipelineDescriptor,
        dynamic_linking_descriptor: Option<&MTL4PipelineStageDynamicLinkingDescriptor>,
    ) -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, MetalError>
    where
        Self: Sized,
    {
        match dynamic_linking_descriptor {
            Some(dynamic_linking_descriptor) => unsafe {
                msg_send![
                    self,
                    newComputePipelineStateWithDescriptor: descriptor,
                    dynamicLinkingDescriptor: dynamic_linking_descriptor,
                    error: _
                ]
            },
            None => unsafe { msg_send![self, newComputePipelineStateWithDescriptor: descriptor, error: _] },
        }
        .map_err(MetalError::from_nserror)
    }

    /// Creates a render pipeline state from the archive.
    ///
    /// You create any kind of render pipeline state with this method, including traditional, mesh, and tile
    /// render pipelines.
    ///
    /// # Arguments
    ///
    /// * `descriptor` - A render pipeline descriptor.
    /// * `dynamic_linking_descriptor` - Optional additional properties to link other functions with the
    ///   pipeline.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the pipeline state.
    fn new_render_pipeline_state(
        &self,
        descriptor: &MTL4PipelineDescriptor,
        dynamic_linking_descriptor: Option<&MTL4RenderPipelineDynamicLinkingDescriptor>,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, MetalError>
    where
        Self: Sized,
    {
        match dynamic_linking_descriptor {
            Some(dynamic_linking_descriptor) => unsafe {
                msg_send![
                    self,
                    newRenderPipelineStateWithDescriptor: descriptor,
                    dynamicLinkingDescriptor: dynamic_linking_descriptor,
                    error: _
                ]
            },
            None => unsafe { msg_send![self, newRenderPipelineStateWithDescriptor: descriptor, error: _] },
        }
        .map_err(MetalError::from_nserror)
    }

    /// Synchronously creates a binary version of a GPU visible function or GPU intersection function.
    ///
    /// `descriptor` tells the method which GPU function to make into a binary function and which options to
    /// apply when compiling it.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when it can't create the binary function.
    fn new_binary_function(
        &self,
        descriptor: &MTL4BinaryFunctionDescriptor,
    ) -> Result<Retained<ProtocolObject<dyn MTL4BinaryFunction>>, MetalError>
    where
        Self: Sized,
    {
        unsafe { msg_send![self, newBinaryFunctionWithDescriptor: descriptor, error: _] }
            .map_err(MetalError::from_nserror)
    }

    /// A label that you can associate with this archive.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    /// Setter for [`label`][Self::label].
    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

impl<T: MTL4Archive + Message> MTL4ArchiveExt for T {}
