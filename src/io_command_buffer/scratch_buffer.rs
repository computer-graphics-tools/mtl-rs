use objc2::{extern_protocol, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLBuffer;

extern_protocol!(
    /// An extendible protocol that wraps the buffers vended by a custom
    /// [`MTLIOScratchBufferAllocator`](crate::MTLIOScratchBufferAllocator).
    ///
    /// The underlying buffer is used as scratch space for IO commands that need it.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlioscratchbuffer?language=objc)
    ///
    /// # Thread safety
    ///
    /// Metal releases scratch buffers on its own threads, so these bindings require `Send + Sync`
    /// from implementing classes, for example rejecting `define_class!` ivars such as `Cell`.
    pub unsafe trait MTLIOScratchBuffer: NSObjectProtocol + Send + Sync {
        /// The underlying buffer used as scratch space for IO commands.
        #[unsafe(method(buffer))]
        #[unsafe(method_family = none)]
        fn buffer(&self) -> Retained<ProtocolObject<dyn MTLBuffer>>;
    }
);
