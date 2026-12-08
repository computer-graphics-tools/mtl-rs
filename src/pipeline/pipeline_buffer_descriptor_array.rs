use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSObjectProtocol;

use super::MTLPipelineBufferDescriptor;

extern_class!(
    /// An array of pipeline buffer descriptors, indexed by buffer binding.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlpipelinebufferdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLPipelineBufferDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLPipelineBufferDescriptorArray {}
);

impl MTLPipelineBufferDescriptorArray {
    /// Returns the buffer descriptor at `buffer_index`.
    pub fn get(
        &self,
        buffer_index: usize,
    ) -> Retained<MTLPipelineBufferDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: buffer_index] }
    }

    /// Sets the buffer descriptor at `buffer_index`.
    ///
    /// This always copies `buffer`. Passing `None` at any legal index resets that buffer descriptor to default
    /// values.
    pub fn set(
        &self,
        buffer_index: usize,
        buffer: Option<&MTLPipelineBufferDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: buffer, atIndexedSubscript: buffer_index];
        }
    }
}
