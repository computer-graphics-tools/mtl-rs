use objc2::{Encode, Encoding, RefEncode};

/// An identifier for a top-level Metal function.
///
/// Each place in the API that uses a function requires a function written for that specific usage.
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctiontype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLFunctionType(pub u64);

impl MTLFunctionType {
    /// A vertex shader, usable for a render pipeline state.
    pub const VERTEX: Self = Self(1);
    /// A fragment shader, usable for a render pipeline state.
    pub const FRAGMENT: Self = Self(2);
    /// A compute kernel, usable to create a compute pipeline state.
    pub const KERNEL: Self = Self(3);
    /// A visible function.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub const VISIBLE: Self = Self(5);
    /// An intersection function.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const INTERSECTION: Self = Self(6);
    /// A mesh shader.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub const MESH: Self = Self(7);
    /// An object shader.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub const OBJECT: Self = Self(8);
}

unsafe impl Encode for MTLFunctionType {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLFunctionType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
