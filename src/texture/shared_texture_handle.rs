use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::Retained,
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{NSCoding, NSObjectProtocol, NSSecureCoding, NSString};

use crate::MTLDevice;

extern_class!(
    /// A texture handle that can be shared across process address space boundaries.
    ///
    /// Create one with [`MTLTexture::new_shared_texture_handle`](crate::MTLTexture::new_shared_texture_handle).
    ///
    /// Availability: macOS 10.14+, iOS 13.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsharedtexturehandle?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLSharedTextureHandle;
);

unsafe impl Send for MTLSharedTextureHandle {}
unsafe impl Sync for MTLSharedTextureHandle {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLSharedTextureHandle {}
);

extern_conformance!(
    unsafe impl NSCoding for MTLSharedTextureHandle {}
);

extern_conformance!(
    unsafe impl NSSecureCoding for MTLSharedTextureHandle {}
);

impl MTLSharedTextureHandle {
    extern_methods!(
        /// The device this texture was created against.
        ///
        /// This shared texture handle can only be used with this device.
        ///
        /// Availability: macOS 10.14+, iOS 13.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        pub fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    );

    /// A copy of the original texture's label, if any.
    ///
    /// Availability: macOS 10.14+, iOS 13.0+
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }
}
