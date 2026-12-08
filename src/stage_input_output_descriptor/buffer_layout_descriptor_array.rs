use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLBufferLayoutDescriptor;

extern_class!(
    /// The buffer layouts of a stage input/output descriptor, indexed by buffer index.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbufferlayoutdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLBufferLayoutDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLBufferLayoutDescriptorArray {}
);

impl MTLBufferLayoutDescriptorArray {
    /// Returns the buffer layout descriptor at `index`.
    pub fn get(
        &self,
        index: usize,
    ) -> Retained<MTLBufferLayoutDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: index] }
    }

    /// Sets the buffer layout descriptor at `index`; `None` resets it to default values.
    pub fn set(
        &self,
        index: usize,
        layout: Option<&MTLBufferLayoutDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: layout, atIndexedSubscript: index];
        }
    }
}
