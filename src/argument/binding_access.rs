use objc2::{Encode, Encoding, RefEncode};

/// The read/write permissions of a binding.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbindingaccess?language=objc)
///
/// Availability: macOS 10.11+, iOS 8.0+
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLBindingAccess {
    /// The function only reads the binding.
    ReadOnly = 0,
    /// The function reads and writes the binding.
    ReadWrite = 1,
    /// The function only writes the binding.
    WriteOnly = 2,
}

unsafe impl Encode for MTLBindingAccess {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLBindingAccess {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Deprecated alias for [`MTLBindingAccess`].
///
/// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 14.0, iOS 17.0
#[deprecated(note = "use MTLBindingAccess")]
pub type MTLArgumentAccess = MTLBindingAccess;
