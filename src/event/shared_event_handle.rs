use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::{NSCoding, NSObjectProtocol, NSSecureCoding, NSString};

extern_class!(
    /// A handle that can be passed between processes via XPC and then used to recreate an
    /// [`MTLSharedEvent`](crate::MTLSharedEvent) through an existing device.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLSharedEventHandle;
);

// SAFETY (Send + Sync): [Apple lists this class's conformances](https://developer.apple.com/documentation/metal/mtlsharedeventhandle):
//
// > `Sendable`
//
// This permits transferring and concurrently sharing instances of this reference type.
unsafe impl Send for MTLSharedEventHandle {}
unsafe impl Sync for MTLSharedEventHandle {}

extern_conformance!(
    unsafe impl NSCoding for MTLSharedEventHandle {}
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLSharedEventHandle {}
);

extern_conformance!(
    unsafe impl NSSecureCoding for MTLSharedEventHandle {}
);

impl MTLSharedEventHandle {
    /// A string to help identify the shared event.
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }
}
