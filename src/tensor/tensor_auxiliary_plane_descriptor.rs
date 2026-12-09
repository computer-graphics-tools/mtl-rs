use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use super::{MTLTensorDataType, MTLTensorExtents};

extern_class!(
    /// A configuration for an auxiliary plane in a multi-plane tensor.
    ///
    /// Use this descriptor to configure an auxiliary plane's data type and block factors before
    /// attaching it to a [`MTLTensorDescriptor`](crate::MTLTensorDescriptor) through a
    /// [`MTLTensorAuxiliaryPlaneDescriptorMap`](crate::MTLTensorAuxiliaryPlaneDescriptorMap).
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorauxiliaryplanedescriptor?language=objc)
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTensorAuxiliaryPlaneDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTensorAuxiliaryPlaneDescriptor {}
);

unsafe impl CopyingHelper for MTLTensorAuxiliaryPlaneDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTensorAuxiliaryPlaneDescriptor {}
);

impl MTLTensorAuxiliaryPlaneDescriptor {
    extern_methods!(
        /// The data format of all elements in the plane.
        ///
        /// The default value is [`MTLTensorDataType::METAL_FLOAT8_UE8M0`].
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        pub fn data_type(&self) -> MTLTensorDataType;

        /// Sets [`data_type`](Self::data_type).
        #[unsafe(method(setDataType:))]
        #[unsafe(method_family = none)]
        pub fn set_data_type(
            &self,
            data_type: MTLTensorDataType,
        );

        /// The number of data plane elements that correspond to one element in a plane you create with this descriptor.
        ///
        /// The rank needs to match the tensor's rank. The first block factor needs to be `32`
        /// and all remaining ones `1`. The default value is a rank one extents of width `32`.
        #[unsafe(method(blockFactors))]
        #[unsafe(method_family = none)]
        pub fn block_factors(&self) -> Retained<MTLTensorExtents>;

        /// Sets [`block_factors`](Self::block_factors); the descriptor copies the extents.
        #[unsafe(method(setBlockFactors:))]
        #[unsafe(method_family = none)]
        pub fn set_block_factors(
            &self,
            block_factors: &MTLTensorExtents,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLTensorAuxiliaryPlaneDescriptor {
    extern_methods!(
        /// Initializes an allocated auxiliary plane descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an auxiliary plane descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLTensorAuxiliaryPlaneDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        data_type: Option<MTLTensorDataType>,
        block_factors: Option<&MTLTensorExtents>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(data_type) = data_type {
            descriptor.set_data_type(data_type);
        }
        if let Some(block_factors) = block_factors {
            descriptor.set_block_factors(block_factors);
        }
        descriptor
    }
}
