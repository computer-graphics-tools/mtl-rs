use objc2::{extern_class, extern_methods, rc::Retained, runtime::NSObject};

use crate::{MTLArrayType, MTLBindingAccess, MTLDataType, MTLStructType, MTLType};

extern_class!(
    /// Reflection for a pointer type in a function signature or struct.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlpointertype?language=objc)
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(MTLType, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLPointerType;
);

unsafe impl Send for MTLPointerType {}
unsafe impl Sync for MTLPointerType {}

impl MTLPointerType {
    extern_methods!(
        /// The pointed-to data type, such as [`MTLDataType::FLOAT`], [`MTLDataType::FLOAT4`],
        /// or [`MTLDataType::STRUCT`].
        #[unsafe(method(elementType))]
        #[unsafe(method_family = none)]
        pub fn element_type(&self) -> MTLDataType;

        /// The read/write permissions of the pointed-to data.
        #[unsafe(method(access))]
        #[unsafe(method_family = none)]
        pub fn access(&self) -> MTLBindingAccess;

        /// The minimum alignment of the pointed-to data.
        #[unsafe(method(alignment))]
        #[unsafe(method_family = none)]
        pub fn alignment(&self) -> usize;

        /// The size in bytes of the pointed-to type (`sizeof(T)` for `T *arg`).
        #[unsafe(method(dataSize))]
        #[unsafe(method_family = none)]
        pub fn data_size(&self) -> usize;

        /// Whether the pointed-to data is an argument buffer.
        #[unsafe(method(elementIsArgumentBuffer))]
        #[unsafe(method_family = none)]
        pub fn element_is_argument_buffer(&self) -> bool;

        /// The struct type of the pointed-to data, or `None` if it is not a struct.
        #[unsafe(method(elementStructType))]
        #[unsafe(method_family = none)]
        pub fn element_struct_type(&self) -> Option<Retained<MTLStructType>>;

        /// The array type of the pointed-to data, or `None` if it is not an array.
        #[unsafe(method(elementArrayType))]
        #[unsafe(method_family = none)]
        pub fn element_array_type(&self) -> Option<Retained<MTLArrayType>>;
    );
}
