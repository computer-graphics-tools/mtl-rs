use objc2::{extern_class, extern_methods, runtime::NSObject};

use crate::MTLDataType;

extern_class!(
    /// The base class for reflected types in function signatures, structs, and arrays.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltype?language=objc)
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLType;
);

unsafe impl Send for MTLType {}
unsafe impl Sync for MTLType {}

impl MTLType {
    extern_methods!(
        /// The data type of the reflected type.
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        pub fn data_type(&self) -> MTLDataType;
    );
}
