use objc2::{extern_class, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::{NSArray, NSString};

use crate::argument::{MTLStructMember, MTLType};

extern_class!(
    /// Reflection for a struct type in a function signature or argument buffer.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstructtype?language=objc)
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(MTLType, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLStructType;
);

unsafe impl Send for MTLStructType {}
unsafe impl Sync for MTLStructType {}

impl MTLStructType {
    /// Returns the member with the given name, or `None` if the struct has no such member.
    pub fn member_by_name(
        &self,
        name: &str,
    ) -> Option<Retained<MTLStructMember>> {
        let ns = NSString::from_str(name);
        unsafe { msg_send![self, memberByName: &*ns] }
    }

    /// The members of the struct.
    pub fn members(&self) -> Box<[Retained<MTLStructMember>]> {
        let array: Retained<NSArray<MTLStructMember>> = unsafe { msg_send![self, members] };
        array.to_vec().into_boxed_slice()
    }
}
