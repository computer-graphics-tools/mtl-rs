use objc2::{Encode, Encoding, RefEncode};

/// The type for an input to a render or compute pipeline state.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlargumenttype?language=objc)
///
/// Use [`MTLBindingType`](crate::MTLBindingType) instead.
///
/// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLArgumentType(pub u64);

impl MTLArgumentType {
    /// This input is a [`MTLBuffer`](crate::MTLBuffer).
    pub const BUFFER: Self = Self(0);
    /// This input is a pointer to the threadgroup memory.
    pub const THREADGROUP_MEMORY: Self = Self(1);
    /// This input is a [`MTLTexture`](crate::MTLTexture).
    pub const TEXTURE: Self = Self(2);
    /// This input is a sampler.
    pub const SAMPLER: Self = Self(3);
    /// This input is image block data.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const IMAGEBLOCK_DATA: Self = Self(16);
    /// This input is an image block.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const IMAGEBLOCK: Self = Self(17);
    /// This input is a visible function table.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const VISIBLE_FUNCTION_TABLE: Self = Self(24);
    /// This input is a primitive acceleration structure.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const PRIMITIVE_ACCELERATION_STRUCTURE: Self = Self(25);
    /// This input is an instance acceleration structure.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const INSTANCE_ACCELERATION_STRUCTURE: Self = Self(26);
    /// This input is an intersection function table.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const INTERSECTION_FUNCTION_TABLE: Self = Self(27);
}

unsafe impl Encode for MTLArgumentType {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLArgumentType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
