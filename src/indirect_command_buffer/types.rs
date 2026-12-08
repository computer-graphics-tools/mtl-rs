use objc2::{Encode, Encoding, RefEncode};

/// A bit field of the commands an indirect command buffer may perform.
///
/// Availability: macOS 10.14+, iOS 12.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectcommandtype?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIndirectCommandType(pub usize);
bitflags::bitflags! {
    impl MTLIndirectCommandType: usize {
        /// Draws primitives.
        const DRAW = 1<<0;
        /// Draws indexed primitives.
        const DRAW_INDEXED = 1<<1;
        /// Draws tessellated patches.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
        const DRAW_PATCHES = 1<<2;
        /// Draws tessellated indexed patches.
        ///
        /// Availability: macOS 10.14+, iOS 12.0+, tvOS 14.5+
        const DRAW_INDEXED_PATCHES = 1<<3;
        /// Dispatches threadgroups with concurrent execution.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        const CONCURRENT_DISPATCH = 1<<5;
        /// Dispatches threads with concurrent execution.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
        const CONCURRENT_DISPATCH_THREADS = 1<<6;
        /// Draws mesh threadgroups.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        const DRAW_MESH_THREADGROUPS = 1<<7;
        /// Draws mesh threads.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 18.1+, visionOS 2.1+
        const DRAW_MESH_THREADS = 1<<8;
    }
}

unsafe impl Encode for MTLIndirectCommandType {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLIndirectCommandType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// The data layout for specifying an indirect command buffer execution range.
///
/// Availability: macOS 10.14+, Mac Catalyst 13.0+, iOS 13.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectcommandbufferexecutionrange?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLIndirectCommandBufferExecutionRange {
    /// The index of the first command to execute.
    pub location: u32,
    /// The number of commands to execute.
    pub length: u32,
}

impl MTLIndirectCommandBufferExecutionRange {
    /// Creates an indirect command buffer execution range.
    ///
    /// This is the Rust equivalent of Metal's
    /// `MTLIndirectCommandBufferExecutionRangeMake` inline helper.
    pub const fn new(
        location: u32,
        length: u32,
    ) -> Self {
        Self {
            location,
            length,
        }
    }
}

unsafe impl Encode for MTLIndirectCommandBufferExecutionRange {
    const ENCODING: Encoding = Encoding::Struct("?", &[u32::ENCODING, u32::ENCODING]);
}

unsafe impl RefEncode for MTLIndirectCommandBufferExecutionRange {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

#[cfg(test)]
mod tests {
    use core::mem::{align_of, size_of};

    use crate::MTLIndirectCommandBufferExecutionRange;

    #[test]
    fn execution_range_matches_metal_layout() {
        assert_eq!(
            MTLIndirectCommandBufferExecutionRange::new(3, 7),
            MTLIndirectCommandBufferExecutionRange {
                location: 3,
                length: 7,
            }
        );
        assert_eq!(size_of::<MTLIndirectCommandBufferExecutionRange>(), 2 * size_of::<u32>());
        assert_eq!(align_of::<MTLIndirectCommandBufferExecutionRange>(), align_of::<u32>());
    }
}
