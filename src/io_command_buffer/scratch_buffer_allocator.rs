use objc2::{extern_protocol, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLIOScratchBuffer;

extern_protocol!(
    /// An extendible protocol for a custom scratch buffer allocator passed to
    /// [`MTLIOCommandQueueDescriptor::set_scratch_buffer_allocator`](crate::MTLIOCommandQueueDescriptor::set_scratch_buffer_allocator).
    ///
    /// The queue calls [`new_scratch_buffer`](Self::new_scratch_buffer) when it
    /// needs scratch storage for IO commands. When the commands that use the
    /// memory complete, they release the [`MTLIOScratchBuffer`] objects, at which
    /// point the application can pool the memory for future commands.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlioscratchbufferallocator?language=objc)
    ///
    /// # Thread safety
    ///
    /// Metal calls the allocator from its own threads, so these bindings require `Send + Sync`
    /// from implementing classes, for example rejecting `define_class!` ivars such as `Cell`.
    pub unsafe trait MTLIOScratchBufferAllocator: NSObjectProtocol + Send + Sync {
        /// Returns a new scratch buffer of at least `minimum_size` bytes; called
        /// when a load command requires additional scratch memory.
        ///
        /// Scratch memory is needed when a texture is the destination.
        /// `minimum_size` is the smallest buffer that lets the command execute; a
        /// larger buffer lets subsequent commands reuse it and avoid another call.
        /// Returning `None` skips the load command and cancels the command buffer.
        #[unsafe(method(newScratchBufferWithMinimumSize:))]
        #[unsafe(method_family = new)]
        fn new_scratch_buffer(
            &self,
            minimum_size: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLIOScratchBuffer>>>;
    }
);
