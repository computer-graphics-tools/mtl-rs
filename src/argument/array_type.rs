use objc2::{extern_class, extern_methods, rc::Retained, runtime::NSObject};

use crate::{MTLDataType, MTLPointerType, MTLStructType, MTLTensorReferenceType, MTLTextureReferenceType, MTLType};

extern_class!(
    /// Reflection for an array type in a function signature or struct.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlarraytype?language=objc)
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(MTLType, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLArrayType;
);

unsafe impl Send for MTLArrayType {}
unsafe impl Sync for MTLArrayType {}

impl MTLArrayType {
    extern_methods!(
        /// The data type of the array's elements.
        #[unsafe(method(elementType))]
        #[unsafe(method_family = none)]
        pub fn element_type(&self) -> MTLDataType;

        /// The number of elements in the array.
        #[unsafe(method(arrayLength))]
        #[unsafe(method_family = none)]
        pub fn array_length(&self) -> usize;

        /// The stride, in bytes, between consecutive elements.
        #[unsafe(method(stride))]
        #[unsafe(method_family = none)]
        pub fn stride(&self) -> usize;

        /// The stride, in argument buffer indices, between consecutive elements.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(argumentIndexStride))]
        #[unsafe(method_family = none)]
        pub fn argument_index_stride(&self) -> usize;

        /// The struct type of the elements, or `None` if the elements are not structs.
        #[unsafe(method(elementStructType))]
        #[unsafe(method_family = none)]
        pub fn element_struct_type(&self) -> Option<Retained<MTLStructType>>;

        /// The array type of the elements, or `None` if the elements are not arrays.
        #[unsafe(method(elementArrayType))]
        #[unsafe(method_family = none)]
        pub fn element_array_type(&self) -> Option<Retained<MTLArrayType>>;

        /// The texture reference type of the elements, or `None` if the elements are not textures.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(elementTextureReferenceType))]
        #[unsafe(method_family = none)]
        pub fn element_texture_reference_type(&self) -> Option<Retained<MTLTextureReferenceType>>;

        /// The pointer type of the elements, or `None` if the elements are not pointers.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(elementPointerType))]
        #[unsafe(method_family = none)]
        pub fn element_pointer_type(&self) -> Option<Retained<MTLPointerType>>;

        /// A description of the tensor type that this array holds as its elements.
        ///
        /// Returns `None` if the elements are not tensors.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(elementTensorReferenceType))]
        #[unsafe(method_family = none)]
        pub fn element_tensor_reference_type(&self) -> Option<Retained<MTLTensorReferenceType>>;
    );
}
