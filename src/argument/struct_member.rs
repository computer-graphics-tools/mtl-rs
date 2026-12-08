use objc2::{extern_class, extern_methods, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSString;

use crate::{
    MTLArrayType, MTLDataType, MTLPointerType, MTLStructType, MTLTensorReferenceType, MTLTextureReferenceType,
};

extern_class!(
    /// Reflection for a member of a struct type.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstructmember?language=objc)
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLStructMember;
);

unsafe impl Send for MTLStructMember {}
unsafe impl Sync for MTLStructMember {}

impl MTLStructMember {
    extern_methods!(
        /// The byte offset of the member within the struct.
        #[unsafe(method(offset))]
        #[unsafe(method_family = none)]
        pub fn offset(&self) -> usize;

        /// The data type of the member.
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        pub fn data_type(&self) -> MTLDataType;

        /// The struct type of the member, or `None` if the member is not a struct.
        #[unsafe(method(structType))]
        #[unsafe(method_family = none)]
        pub fn struct_type(&self) -> Option<Retained<MTLStructType>>;

        /// The array type of the member, or `None` if the member is not an array.
        #[unsafe(method(arrayType))]
        #[unsafe(method_family = none)]
        pub fn array_type(&self) -> Option<Retained<MTLArrayType>>;

        /// The texture reference type of the member, or `None` if the member is not a texture.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(textureReferenceType))]
        #[unsafe(method_family = none)]
        pub fn texture_reference_type(&self) -> Option<Retained<MTLTextureReferenceType>>;

        /// The pointer type of the member, or `None` if the member is not a pointer.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(pointerType))]
        #[unsafe(method_family = none)]
        pub fn pointer_type(&self) -> Option<Retained<MTLPointerType>>;

        /// A description of the tensor type that this struct member holds.
        ///
        /// Returns `None` if this struct member doesn't hold a tensor.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(tensorReferenceType))]
        #[unsafe(method_family = none)]
        pub fn tensor_reference_type(&self) -> Option<Retained<MTLTensorReferenceType>>;

        /// The argument buffer index of the member.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(argumentIndex))]
        #[unsafe(method_family = none)]
        pub fn argument_index(&self) -> usize;
    );

    /// The name of the member.
    pub fn name(&self) -> String {
        let ns: Retained<NSString> = unsafe { msg_send![self, name] };
        ns.to_string()
    }
}
