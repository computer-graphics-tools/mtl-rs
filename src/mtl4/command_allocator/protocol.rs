use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{util::lock_object, *};

extern_protocol!(
    /// Manages the memory backing the encoding of GPU commands into command buffers.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandallocator?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4commandallocator):
    ///
    /// > `protocol MTL4CommandAllocator : NSObjectProtocol`
    ///
    /// Apple does not declare this mutable protocol `Sendable`. These bindings
    /// declare `Send + Sync`, so an allocator can be moved to and shared with
    /// other threads. Metal still requires one thread at a time, and an allocator
    /// serves one command buffer at a time: using it from two threads concurrently
    /// is a documented gap that the type system does not prevent.
    pub unsafe trait MTL4CommandAllocator: NSObjectProtocol + Send + Sync {
        /// Returns the GPU device that this command allocator belongs to.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Queries the size in bytes of the internal memory heaps of this command allocator that support
        /// encoding commands into command buffers.
        #[unsafe(method(allocatedSize))]
        #[unsafe(method_family = none)]
        fn allocated_size(&self) -> u64;
    }
);

/// The label and the serialized [`reset`](Self::reset) of an [`MTL4CommandAllocator`].
pub trait MTL4CommandAllocatorExt: MTL4CommandAllocator + Message {
    /// Provides the optional label you specify at creation time for debug purposes.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|s| s.to_string())
    }

    /// Marks the command allocator's heaps for reuse.
    ///
    /// Calling this method allows a new [`MTL4CommandBuffer`] to reuse the allocator's existing internal
    /// memory heaps to encode new GPU commands. Call it only after every command buffer with memory from this
    /// allocator has completed on the GPU; otherwise the GPU reads commands that new encoding overwrites.
    fn reset(&self) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, reset] };
    }
}

impl<T: MTL4CommandAllocator + Message> MTL4CommandAllocatorExt for T {}
