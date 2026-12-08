use objc2::{extern_class, extern_methods, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSArray;

use crate::{MTLBindingAccess, MTLDataType, MTLTensorAuxiliaryPlaneType, MTLTensorDataType, MTLTensorExtents, MTLType};

extern_class!(
    /// An object that represents a tensor in the shading language in a struct or array.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorreferencetype?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(MTLType, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTensorReferenceType;
);

unsafe impl Send for MTLTensorReferenceType {}
unsafe impl Sync for MTLTensorReferenceType {}

impl MTLTensorReferenceType {
    extern_methods!(
        /// The underlying data format of the tensor.
        #[unsafe(method(tensorDataType))]
        #[unsafe(method_family = none)]
        pub fn tensor_data_type(&self) -> MTLTensorDataType;

        /// The data format you use for indexing into the tensor.
        #[unsafe(method(indexType))]
        #[unsafe(method_family = none)]
        pub fn index_type(&self) -> MTLDataType;

        /// The array of sizes, in elements, one for each dimension of this tensor.
        ///
        /// For shader-bound tensors with dynamic extents, the [`rank`](MTLTensorExtents::rank) of
        /// the dimensions corresponds to the rank the shader function specifies, and
        /// [`extent`](MTLTensorExtents::extent) always returns `-1`.
        ///
        /// Returns `None` if Metal does not report dimensions for this tensor.
        #[unsafe(method(dimensions))]
        #[unsafe(method_family = none)]
        pub fn dimensions(&self) -> Option<Retained<MTLTensorExtents>>;

        /// A value that represents the read/write permissions of the tensor.
        #[unsafe(method(access))]
        #[unsafe(method_family = none)]
        pub fn access(&self) -> MTLBindingAccess;
    );

    /// The auxiliary planes that this tensor reference requires.
    ///
    /// Each [`MTLTensorAuxiliaryPlaneType`] describes an auxiliary plane the shader expects.
    /// The slice is empty if the tensor has no auxiliary planes.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub fn auxiliary_planes(&self) -> Box<[Retained<MTLTensorAuxiliaryPlaneType>]> {
        let planes: Retained<NSArray<MTLTensorAuxiliaryPlaneType>> = unsafe { msg_send![self, auxiliaryPlanes] };
        planes.to_vec().into_boxed_slice()
    }
}
