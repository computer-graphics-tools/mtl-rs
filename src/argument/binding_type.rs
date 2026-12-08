use objc2::{Encode, Encoding, RefEncode};

/// The type of a resource binding.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbindingtype?language=objc)
///
/// Availability: macOS 11.0+, iOS 14.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLBindingType(pub i64);

impl MTLBindingType {
    /// This binding represents a buffer.
    pub const BUFFER: Self = Self(0);
    /// This binding represents threadgroup memory.
    pub const THREADGROUP_MEMORY: Self = Self(1);
    /// This binding represents a texture.
    pub const TEXTURE: Self = Self(2);
    /// This binding represents a sampler.
    pub const SAMPLER: Self = Self(3);
    /// This binding represents an image block data.
    pub const IMAGEBLOCK_DATA: Self = Self(16);
    /// This binding represents an image block.
    pub const IMAGEBLOCK: Self = Self(17);
    /// This binding represents a visible function table object.
    pub const VISIBLE_FUNCTION_TABLE: Self = Self(24);
    /// This binding represents a primitive acceleration structure object.
    pub const PRIMITIVE_ACCELERATION_STRUCTURE: Self = Self(25);
    /// This binding represents an instance acceleration structure object.
    pub const INSTANCE_ACCELERATION_STRUCTURE: Self = Self(26);
    /// This binding represents an intersection function table object.
    pub const INTERSECTION_FUNCTION_TABLE: Self = Self(27);
    /// This binding represents an object payload.
    pub const OBJECT_PAYLOAD: Self = Self(34);
    /// This binding represents a tensor object.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const TENSOR: Self = Self(37);
}

unsafe impl Encode for MTLBindingType {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLBindingType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
