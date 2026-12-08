use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLTileRenderPipelineColorAttachmentDescriptor;

extern_class!(
    /// The color attachments of a tile render pipeline descriptor.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltilerenderpipelinecolorattachmentdescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTileRenderPipelineColorAttachmentDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTileRenderPipelineColorAttachmentDescriptorArray {}
);

impl MTLTileRenderPipelineColorAttachmentDescriptorArray {
    /// Returns the tile attachment descriptor at `attachment_index` for individual tile attachment state access.
    pub fn get(
        &self,
        attachment_index: usize,
    ) -> Retained<MTLTileRenderPipelineColorAttachmentDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: attachment_index] }
    }

    /// Sets the attachment descriptor at `attachment_index`.
    ///
    /// This always uses copy semantics. Passing `None` at any legal index resets that attachment descriptor's
    /// state to default values.
    pub fn set(
        &self,
        attachment_index: usize,
        attachment: Option<&MTLTileRenderPipelineColorAttachmentDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: attachment, atIndexedSubscript: attachment_index];
        }
    }
}
