use objc2::{Encode, Encoding, RefEncode};

/// The location of the GPU relative to the host computer on macOS.
///
/// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldevicelocation?language=objc)
#[deprecated(note = "device location is not applicable on Apple Silicon")]
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLDeviceLocation {
    /// The GPU is built into the computer.
    BuiltIn = 0,
    /// The GPU is inserted into a slot internal to the computer.
    Slot = 1,
    /// The GPU is external to the computer.
    External = 2,
    /// The GPU's location is unspecified.
    Unspecified = u64::MAX,
}

#[expect(deprecated, reason = "implements the deprecated MTLDeviceLocation")]
unsafe impl Encode for MTLDeviceLocation {
    const ENCODING: Encoding = u64::ENCODING;
}

#[expect(deprecated, reason = "implements the deprecated MTLDeviceLocation")]
unsafe impl RefEncode for MTLDeviceLocation {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
