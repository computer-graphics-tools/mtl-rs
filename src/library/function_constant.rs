use objc2::{extern_class, extern_conformance, extern_methods, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::MTLDataType;

extern_class!(
    /// Describes a function constant (an uber-shader constant) used by a function.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionconstant?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLFunctionConstant;
);

unsafe impl Send for MTLFunctionConstant {}
unsafe impl Sync for MTLFunctionConstant {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLFunctionConstant {}
);

impl MTLFunctionConstant {
    extern_methods!(
        /// The function constant's data type.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        pub fn data_type(&self) -> MTLDataType;

        /// The function constant's index.
        #[unsafe(method(index))]
        #[unsafe(method_family = none)]
        pub fn index(&self) -> usize;

        /// Whether a value must be provided for this function constant.
        #[unsafe(method(required))]
        #[unsafe(method_family = none)]
        pub fn required(&self) -> bool;
    );

    /// The function constant's name.
    pub fn name(&self) -> String {
        let name: Retained<NSString> = unsafe { msg_send![self, name] };
        name.to_string()
    }
}
