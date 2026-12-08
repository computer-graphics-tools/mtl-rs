use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLVertexBufferLayoutDescriptor;

extern_class!(
    /// The vertex buffer layouts of a vertex descriptor, indexed by buffer argument index.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexbufferlayoutdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLVertexBufferLayoutDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLVertexBufferLayoutDescriptorArray {}
);

impl MTLVertexBufferLayoutDescriptorArray {
    /// Returns the vertex buffer layout descriptor at `index`.
    pub fn get(
        &self,
        index: usize,
    ) -> Retained<MTLVertexBufferLayoutDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: index] }
    }

    /// Sets the vertex buffer layout descriptor at `index`; `None` resets it to default values.
    pub fn set(
        &self,
        index: usize,
        layout: Option<&MTLVertexBufferLayoutDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: layout, atIndexedSubscript: index];
        }
    }
}
