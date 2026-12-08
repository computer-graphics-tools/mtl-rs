use objc2::{Encode, Encoding, RefEncode};

/// The error states for a Metal command encoder after command buffer execution.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcommandencodererrorstate?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLCommandEncoderErrorState(pub isize);

impl MTLCommandEncoderErrorState {
    /// The state of the encoder's commands is unknown (the error information was likely not requested).
    pub const UNKNOWN: Self = Self(0);
    /// The encoder's commands completed.
    pub const COMPLETED: Self = Self(1);
    /// The encoder's commands were affected by an error, which may or may not have been caused by the
    /// commands themselves, and failed to execute in full.
    pub const AFFECTED: Self = Self(2);
    /// The encoder's commands never started execution.
    pub const PENDING: Self = Self(3);
    /// The encoder's commands caused an error.
    pub const FAULTED: Self = Self(4);
}

unsafe impl Encode for MTLCommandEncoderErrorState {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLCommandEncoderErrorState {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
