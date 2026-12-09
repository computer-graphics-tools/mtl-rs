use objc2::{extern_class, extern_conformance, extern_methods, rc::Retained, runtime::NSObject};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLBindingAccess, MTLDataType, MTLTextureType};

extern_class!(
    /// A member of an argument buffer.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlargumentdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLArgumentDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLArgumentDescriptor {}
);

unsafe impl CopyingHelper for MTLArgumentDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLArgumentDescriptor {}
);

impl MTLArgumentDescriptor {
    extern_methods!(
        /// Creates a default argument descriptor.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(argumentDescriptor))]
        pub fn new() -> Retained<Self>;

        /// For constants, the data type; otherwise [`MTLDataType::TEXTURE`], [`MTLDataType::SAMPLER`], or
        /// [`MTLDataType::POINTER`].
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        pub fn data_type(&self) -> MTLDataType;

        /// Sets [`data_type`](Self::data_type).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setDataType:))]
        pub fn set_data_type(
            &self,
            value: MTLDataType,
        );

        /// The binding point index of the argument.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(index))]
        #[unsafe(method_family = none)]
        pub fn index(&self) -> usize;

        /// Sets [`index`](Self::index).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setIndex:))]
        pub fn set_index(
            &self,
            value: usize,
        );

        /// The length of an array of constants, textures, or samplers, or 0 for non-array arguments.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(arrayLength))]
        #[unsafe(method_family = none)]
        pub fn array_length(&self) -> usize;

        /// Sets [`array_length`](Self::array_length).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setArrayLength:))]
        pub fn set_array_length(
            &self,
            value: usize,
        );

        /// Access flags for the argument.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(access))]
        #[unsafe(method_family = none)]
        pub fn access(&self) -> MTLBindingAccess;

        /// Sets [`access`](Self::access).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setAccess:))]
        pub fn set_access(
            &self,
            value: MTLBindingAccess,
        );

        /// For texture arguments, the texture type.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(textureType))]
        #[unsafe(method_family = none)]
        pub fn texture_type(&self) -> MTLTextureType;

        /// Sets [`texture_type`](Self::texture_type).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setTextureType:))]
        pub fn set_texture_type(
            &self,
            value: MTLTextureType,
        );

        /// If set, forces the constant block to be aligned to the given alignment.
        ///
        /// Set it only on the first constant of the block. It is only valid if the constant in the
        /// Metal shading language has a corresponding explicit `alignas`.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(constantBlockAlignment))]
        #[unsafe(method_family = none)]
        pub fn constant_block_alignment(&self) -> usize;

        /// Sets [`constant_block_alignment`](Self::constant_block_alignment).
        ///
        /// Availability: macOS 10.13+, iOS 11.0+
        #[unsafe(method(setConstantBlockAlignment:))]
        pub fn set_constant_block_alignment(
            &self,
            value: usize,
        );
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLArgumentDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        data_type: Option<MTLDataType>,
        index: Option<usize>,
        array_length: Option<usize>,
        access: Option<MTLBindingAccess>,
        texture_type: Option<MTLTextureType>,
        constant_block_alignment: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(data_type) = data_type {
            descriptor.set_data_type(data_type);
        }
        if let Some(index) = index {
            descriptor.set_index(index);
        }
        if let Some(array_length) = array_length {
            descriptor.set_array_length(array_length);
        }
        if let Some(access) = access {
            descriptor.set_access(access);
        }
        if let Some(texture_type) = texture_type {
            descriptor.set_texture_type(texture_type);
        }
        if let Some(constant_block_alignment) = constant_block_alignment {
            descriptor.set_constant_block_alignment(constant_block_alignment);
        }
        descriptor
    }
}
