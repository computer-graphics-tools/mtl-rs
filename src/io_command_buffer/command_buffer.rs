use core::ffi::c_void;
use std::sync::{Mutex, PoisonError};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSError, NSObjectProtocol, NSString};

use crate::{
    CallbackBlock, MTLBuffer, MTLIOCommandBufferHandler, MTLIOFileHandle, MTLIOStatus, MTLOrigin, MTLSharedEvent,
    MTLSize, MTLTexture, MetalError, MetalErrorBridge,
};

extern_protocol!(
    /// A list of IO commands for a queue to execute.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocommandbuffer?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`. These bindings declare `Send + Sync`, so an IO command
    /// buffer can be moved to and shared with other threads, for example to commit or wait on it there. Like a
    /// [`MTLCommandBuffer`](crate::MTLCommandBuffer), it should be used by one thread at a time: using it from two
    /// threads concurrently is a documented gap that the type system does not prevent.
    pub unsafe trait MTLIOCommandBuffer: NSObjectProtocol + Send + Sync {
        /// Encodes a command that loads from a handle and offset into a buffer and an offset.
        ///
        /// Reads `size` bytes from `source_handle` starting at `source_handle_offset`
        /// and writes them to `buffer` starting at `offset`.
        #[unsafe(method(loadBuffer:offset:size:sourceHandle:sourceHandleOffset:))]
        #[unsafe(method_family = none)]
        fn load_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            size: usize,
            source_handle: &ProtocolObject<dyn MTLIOFileHandle>,
            source_handle_offset: usize,
        );

        /// Encodes a command that loads a region from a handle and offset into a
        /// texture at a given slice, level and origin.
        #[unsafe(method(loadTexture:slice:level:size:sourceBytesPerRow:sourceBytesPerImage:destinationOrigin:sourceHandle:sourceHandleOffset:))]
        #[unsafe(method_family = none)]
        fn load_texture(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            slice: usize,
            level: usize,
            size: MTLSize,
            source_bytes_per_row: usize,
            source_bytes_per_image: usize,
            destination_origin: MTLOrigin,
            source_handle: &ProtocolObject<dyn MTLIOFileHandle>,
            source_handle_offset: usize,
        );

        /// Encodes a command that writes the status of this command buffer upon
        /// completion to `buffer` at `offset`.
        #[unsafe(method(copyStatusToBuffer:offset:))]
        #[unsafe(method_family = none)]
        fn copy_status(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
        );

        /// Commits the command buffer so it can be executed as soon as possible.
        #[unsafe(method(commit))]
        #[unsafe(method_family = none)]
        fn commit(&self);

        /// Synchronously waits for this command buffer to complete.
        #[unsafe(method(waitUntilCompleted))]
        #[unsafe(method_family = none)]
        fn wait_until_completed(&self);

        /// Requests cancellation of an in-flight command buffer.
        #[unsafe(method(tryCancel))]
        #[unsafe(method_family = none)]
        fn try_cancel(&self);

        /// Adds a barrier that starts subsequent commands after all the
        /// previously encoded commands have completed.
        #[unsafe(method(addBarrier))]
        #[unsafe(method_family = none)]
        fn add_barrier(&self);

        /// Pops the latest named string off of the debug group stack.
        #[unsafe(method(popDebugGroup))]
        #[unsafe(method_family = none)]
        fn pop_debug_group(&self);

        /// The completion status of the command buffer: one of
        /// [`MTLIOStatus::PENDING`], [`MTLIOStatus::CANCELLED`],
        /// [`MTLIOStatus::ERROR`] or [`MTLIOStatus::COMPLETE`].
        #[unsafe(method(status))]
        #[unsafe(method_family = none)]
        fn status(&self) -> MTLIOStatus;

        /// Appends this command buffer to the end of its command queue.
        #[unsafe(method(enqueue))]
        #[unsafe(method_family = none)]
        fn enqueue(&self);

        /// Encodes a command that pauses execution of this command buffer until
        /// `event` reaches `value`.
        #[unsafe(method(waitForEvent:value:))]
        #[unsafe(method_family = none)]
        fn wait_for_event(
            &self,
            event: &ProtocolObject<dyn MTLSharedEvent>,
            value: u64,
        );

        /// Encodes a command that signals `event` with `value`.
        #[unsafe(method(signalEvent:value:))]
        #[unsafe(method_family = none)]
        fn signal_event(
            &self,
            event: &ProtocolObject<dyn MTLSharedEvent>,
            value: u64,
        );
    }
);

/// Rust-native wrappers for [`MTLIOCommandBuffer`] methods that take strings,
/// blocks or return errors.
pub trait MTLIOCommandBufferExt: MTLIOCommandBuffer + Message {
    /// The error that occurred during execution, or `None` if there was none.
    fn error(&self) -> Option<MetalError>;

    /// Pushes a new named string onto a stack of string labels.
    fn push_debug_group(
        &self,
        name: &str,
    );

    /// An optional label for this command buffer.
    fn label(&self) -> Option<String>;

    /// Sets the [`label`][Self::label]; `None` clears it.
    fn set_label(
        &self,
        label: Option<&str>,
    );

    /// Adds a handler to be called when this command buffer has completed execution.
    fn add_completed_handler(
        &self,
        handler: &MTLIOCommandBufferHandler,
    );

    /// Encodes a command that reads `destination.len()` bytes from `source_handle` at
    /// `source_handle_offset` into `destination`, then hands `destination` to `completion` once
    /// this command buffer completes.
    ///
    /// The command buffer owns `destination` while Metal may write it, so the bytes are reachable
    /// only after the load. Check [`status`](MTLIOCommandBuffer::status) to learn whether it
    /// succeeded. If the command buffer is never committed, `destination` is freed with it and
    /// `completion` never runs. Call this before [`commit`](MTLIOCommandBuffer::commit).
    ///
    /// # Panics
    ///
    /// Panics if `destination` is empty.
    fn load_bytes(
        &self,
        destination: Vec<u8>,
        source_handle: &ProtocolObject<dyn MTLIOFileHandle>,
        source_handle_offset: usize,
        completion: impl FnOnce(Vec<u8>) + Send + 'static,
    );
}

impl MTLIOCommandBufferExt for ProtocolObject<dyn MTLIOCommandBuffer> {
    fn error(&self) -> Option<MetalError> {
        let error: Option<Retained<NSError>> = unsafe { msg_send![self, error] };
        error.map(MetalError::from_nserror)
    }

    fn push_debug_group(
        &self,
        name: &str,
    ) {
        unsafe {
            let _: () = msg_send![self, pushDebugGroup: &*NSString::from_str(name)];
        }
    }

    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    fn add_completed_handler(
        &self,
        handler: &MTLIOCommandBufferHandler,
    ) {
        unsafe {
            let _: () = msg_send![self, addCompletedHandler: handler.as_block()];
        }
    }

    fn load_bytes(
        &self,
        mut destination: Vec<u8>,
        source_handle: &ProtocolObject<dyn MTLIOFileHandle>,
        source_handle_offset: usize,
        completion: impl FnOnce(Vec<u8>) + Send + 'static,
    ) {
        assert!(!destination.is_empty(), "load_bytes needs a nonempty destination");
        let pointer = destination.as_mut_ptr().cast::<c_void>();
        let size = destination.len();
        // Moving the `Vec` leaves its heap allocation in place. The handler is registered first and
        // keeps `destination` until completion, after which Metal no longer writes it.
        let pending = Mutex::new(Some((destination, completion)));
        self.add_completed_handler(&MTLIOCommandBufferHandler::new(move |_| {
            let Some((destination, completion)) = pending.lock().unwrap_or_else(PoisonError::into_inner).take() else {
                return;
            };
            completion(destination);
        }));
        unsafe {
            let _: () = msg_send![
                self,
                loadBytes: pointer,
                size: size,
                sourceHandle: source_handle,
                sourceHandleOffset: source_handle_offset
            ];
        }
    }
}
