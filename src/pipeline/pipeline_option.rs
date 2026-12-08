use bitflags::bitflags;
use objc2::{Encode, Encoding, RefEncode};

bitflags! {
    /// Options that control the creation of a pipeline.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlpipelineoption?language=objc)
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct MTLPipelineOption: usize {
        /// No options.
        const NONE = 0;
        /// Requests binding reflection information.
        const BINDING_INFO = 1 << 0;
        /// Requests argument reflection information.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 13.0, iOS 16.0
        #[deprecated(note = "use BINDING_INFO")]
        const ARGUMENT_INFO = 1 << 0;
        /// Requests buffer type reflection information.
        const BUFFER_TYPE_INFO = 1 << 1;
        /// Fails pipeline creation if the pipeline is not found in the binary archives.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        const FAIL_ON_BINARY_ARCHIVE_MISS = 1 << 2;
    }
}

unsafe impl Encode for MTLPipelineOption {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLPipelineOption {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
