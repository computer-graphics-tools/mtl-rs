use objc2::{Encode, Encoding, RefEncode};

/// Options for creating a function.
///
/// Availability: macOS 11.0+, iOS 14.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionoptions?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLFunctionOptions(pub usize);
bitflags::bitflags! {
    impl MTLFunctionOptions: usize {
        /// Default usage.
        const None = 0;
        /// Compiles the found function, which enables dynamic linking of this function.
        ///
        /// Only supported for `visible` functions.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
        const CompileToBinary = 1<<0;
        /// Stores and tracks this function in a Metal Pipelines Script.
        ///
        /// Optional, and only supported in the context of binary archives. Required to inspect and consume
        /// binary archives with specialized functions through the `metal-source` tool; not required for
        /// recompilation or for storing functions in binary archives.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        const StoreFunctionInMetalPipelinesScript = 1<<1;
        /// Stores and tracks this function in a Metal Script.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+, tvOS 17.0+; deprecated in macOS 15.0, iOS 18.0, tvOS 18.0
        #[deprecated(note = "use StoreFunctionInMetalPipelinesScript")]
        const StoreFunctionInMetalScript = 1<<1;
        /// Function creation fails (returns `None` or an error) if a lookup binary archive is specified and the
        /// function is not found in the archive.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        const FailOnBinaryArchiveMiss = 1<<2;
        /// Compiles the function so its function handles return a constant
        /// [`MTLResourceID`](crate::MTLResourceID) across all pipeline states.
        ///
        /// The function needs to be linked to the pipeline that uses it. Only valid together with
        /// [`CompileToBinary`](Self::CompileToBinary).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        const PipelineIndependent = 1<<3;
    }
}

unsafe impl Encode for MTLFunctionOptions {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLFunctionOptions {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
