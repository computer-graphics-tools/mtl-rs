use objc2::{Encode, Encoding, RefEncode};

/// Options for creating a stitched library.
///
/// Availability: macOS 15.0+, iOS 18.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstitchedlibraryoptions?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStitchedLibraryOptions(pub usize);
bitflags::bitflags! {
    impl MTLStitchedLibraryOptions: usize {
        /// Default usage.
        const None = 0;
        /// Library creation fails (returns `None` or an error) if a lookup binary archive is specified and the
        /// library is not found in the archive.
        const FailOnBinaryArchiveMiss = 1<<0;
        /// Stores and tracks this library in a Metal Pipelines Script.
        ///
        /// Optional, and only supported in the context of binary archives. Required to inspect and consume
        /// binary archives with stitched libraries through the `metal-source` tool; not required for
        /// recompilation or for storing stitched libraries in binary archives.
        const StoreLibraryInMetalPipelinesScript = 1<<1;
    }
}

unsafe impl Encode for MTLStitchedLibraryOptions {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLStitchedLibraryOptions {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
