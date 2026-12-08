use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLAttributeDescriptor;

extern_class!(
    /// The attributes of a stage input/output descriptor, indexed by attribute index.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlattributedescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAttributeDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAttributeDescriptorArray {}
);

impl MTLAttributeDescriptorArray {
    /// Returns the attribute descriptor at `index`.
    pub fn get(
        &self,
        index: usize,
    ) -> Retained<MTLAttributeDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: index] }
    }

    /// Sets the attribute descriptor at `index`; `None` resets it to default values.
    pub fn set(
        &self,
        index: usize,
        attribute: Option<&MTLAttributeDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: attribute, atIndexedSubscript: index];
        }
    }
}
