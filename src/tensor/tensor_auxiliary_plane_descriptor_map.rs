use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use super::{MTLTensorAuxiliaryPlaneDescriptor, MTLTensorPlaneType};

extern_class!(
    /// A map of auxiliary plane descriptors keyed by plane type.
    ///
    /// Use this collection to associate [`MTLTensorPlaneType`] values with
    /// [`MTLTensorAuxiliaryPlaneDescriptor`] configurations, then attach it to a
    /// [`MTLTensorDescriptor`](crate::MTLTensorDescriptor) to create a multi-plane tensor.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorauxiliaryplanedescriptormap?language=objc)
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTensorAuxiliaryPlaneDescriptorMap;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTensorAuxiliaryPlaneDescriptorMap {}
);

unsafe impl CopyingHelper for MTLTensorAuxiliaryPlaneDescriptorMap {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTensorAuxiliaryPlaneDescriptorMap {}
);

impl MTLTensorAuxiliaryPlaneDescriptorMap {
    extern_methods!(
        /// Sets the auxiliary plane descriptor for the given plane type.
        ///
        /// [`MTLTensorPlaneType::DATA`] is not a valid plane type for this method: the data plane is
        /// always present, and you configure it directly on [`MTLTensorDescriptor`](crate::MTLTensorDescriptor).
        ///
        /// [`MTLTensorPlaneType::SCALES`] auxiliary planes only support
        /// [`MTLTensorDataType::METAL_FLOAT8_UE8M0`](crate::MTLTensorDataType::METAL_FLOAT8_UE8M0) as a data type.
        #[unsafe(method(setDescriptor:forPlane:))]
        #[unsafe(method_family = none)]
        pub fn set_descriptor(
            &self,
            descriptor: &MTLTensorAuxiliaryPlaneDescriptor,
            plane: MTLTensorPlaneType,
        );

        /// Returns the auxiliary plane descriptor for the given plane type, or `None` if none has been set.
        #[unsafe(method(descriptorForPlane:))]
        #[unsafe(method_family = none)]
        pub fn descriptor(
            &self,
            plane: MTLTensorPlaneType,
        ) -> Option<Retained<MTLTensorAuxiliaryPlaneDescriptor>>;

        /// Empties the map of all its elements.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLTensorAuxiliaryPlaneDescriptorMap {
    extern_methods!(
        /// Initializes an allocated, empty auxiliary plane descriptor map.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an empty auxiliary plane descriptor map.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
