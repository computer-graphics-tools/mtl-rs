use objc2::{Encode, Encoding, RefEncode};

/// The possible tensor plane types.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorplanetype?language=objc)
///
/// Availability: macOS 27.0+, iOS 27.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTensorPlaneType(pub i64);

impl MTLTensorPlaneType {
    /// The main data plane, which every tensor has.
    pub const DATA: Self = Self(0);
    /// The auxiliary plane that stores scale factors for elements in the data plane.
    pub const SCALES: Self = Self(1);
}

unsafe impl Encode for MTLTensorPlaneType {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLTensorPlaneType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
