use std::{ops::Range, os::raw::c_void};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSError, NSRange, NSString};

#[cfg(target_os = "macos")]
use crate::MTLDevice;
use crate::{
    MTLBufferSparseTier, MTLGPUAddress, MTLResource, MTLTensor, MTLTensorDescriptor, MTLTexture, MTLTextureDescriptor,
    MetalError, MetalErrorBridge, util::lock_object,
};

extern_protocol!(
    /// A typeless allocation accessible by both the CPU and the GPU ([`MTLDevice`](crate::MTLDevice)) or by only the
    /// GPU when the storage mode is [`MTLResourceOptions::STORAGE_MODE_PRIVATE`](crate::MTLResourceOptions::STORAGE_MODE_PRIVATE).
    ///
    /// Unlike in OpenGL and OpenCL, access to buffers is not synchronized. The caller may use the CPU to modify the
    /// data at any time but is also responsible for ensuring synchronization and coherency.
    ///
    /// The contents become undefined if both the CPU and GPU write to the same buffer without a synchronizing action
    /// between those writes. This is true even when the regions written do not overlap.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbuffer?language=objc)
    ///
    /// # Thread safety
    ///
    /// `Send + Sync` through [`MTLAllocation`](crate::MTLAllocation). The debug marker methods in
    /// [`MTLBufferExt`] take a lock, because the Metal validation layer keeps the markers in an unsynchronized array.
    pub unsafe trait MTLBuffer: MTLResource {
        /// The length of the buffer in bytes.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(length))]
        #[unsafe(method_family = none)]
        fn length(&self) -> usize;

        /// Returns the data pointer of this buffer's shared copy.
        ///
        /// The buffer owns this pointer; callers must not deallocate it. The
        /// pointer is usable only while the buffer remains alive and its
        /// storage mode permits CPU access. Dereferencing it requires the
        /// caller to uphold Metal's CPU/GPU synchronization rules. Null for
        /// [`MTLStorageMode::PRIVATE`](crate::MTLStorageMode::PRIVATE) buffers.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(contents))]
        #[unsafe(method_family = none)]
        fn contents(&self) -> *mut c_void;

        /// Creates a 2D texture or texture buffer that shares storage with this buffer.
        ///
        /// Returns `None` if Metal cannot create the texture.
        ///
        /// Availability: macOS 10.13+, iOS 8.0+
        #[unsafe(method(newTextureWithDescriptor:offset:bytesPerRow:))]
        #[unsafe(method_family = new)]
        fn new_texture(
            &self,
            descriptor: &MTLTextureDescriptor,
            offset: usize,
            bytes_per_row: usize,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>;

        /// For Metal buffer objects that are remote views, returns the buffer associated with the storage on the
        /// originating device; otherwise `None`.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(remoteStorageBuffer))]
        #[unsafe(method_family = none)]
        fn remote_storage_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Creates a remote buffer view on another device within the peer group, on Metal devices that support peer
        /// to peer transfers.
        ///
        /// The receiver must use [`MTLStorageMode::PRIVATE`](crate::MTLStorageMode::PRIVATE) or be backed by an
        /// IOSurface. Returns `None` if Metal cannot create the view.
        ///
        /// Availability: macOS 10.15+; deprecated in macOS 27.0; unavailable on iOS
        #[cfg(target_os = "macos")]
        #[deprecated(note = "not applicable on Apple Silicon")]
        #[unsafe(method(newRemoteBufferViewForDevice:))]
        #[unsafe(method_family = new)]
        fn new_remote_buffer_view(
            &self,
            device: &ProtocolObject<dyn MTLDevice>,
        ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// The GPU virtual address of the buffer resource.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuAddress))]
        #[unsafe(method_family = none)]
        fn gpu_address(&self) -> MTLGPUAddress;

        /// Queries the support tier for sparse buffers.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(sparseBufferTier))]
        #[unsafe(method_family = none)]
        fn sparse_buffer_tier(&self) -> MTLBufferSparseTier;
    }
);

/// Rust-native wrappers for [`MTLBuffer`] methods that take Foundation types, and the serialized debug-marker methods.
///
/// Availability: macOS 10.11+, iOS 8.0+
pub trait MTLBufferExt: MTLBuffer + Message {
    /// Creates a single-plane tensor with the specified descriptor that shares storage with this buffer.
    ///
    /// This method validates the constraints documented on [`MTLTensorDescriptor`], and additionally requires:
    /// - `offset` is 0 when [`MTLTensorDescriptor::usage`] contains
    ///   [`MTLTensorUsage::MACHINE_LEARNING`](crate::MTLTensorUsage::MACHINE_LEARNING).
    /// - `offset` is aligned to 128 bytes if the data plane uses a format
    ///   [`MTLTensorDataType`](crate::MTLTensorDataType).
    /// - `offset` is aligned to the size of the data type in bytes otherwise.
    ///
    /// This method doesn't create tensors that contain auxiliary planes. Use
    /// [`MTLDeviceExt::new_tensor_with_descriptor_attachments`](crate::MTLDeviceExt::new_tensor_with_descriptor_attachments)
    /// instead to create a multi-plane tensor with per-plane buffer backing storage.
    ///
    /// `descriptor` configures the data plane; `offset` is the byte offset into the buffer where tensor data begins.
    ///
    /// # Errors
    ///
    /// Returns the Metal validation error when the descriptor or offset is invalid.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn new_tensor(
        &self,
        descriptor: &MTLTensorDescriptor,
        offset: usize,
    ) -> Result<Retained<ProtocolObject<dyn MTLTensor>>, MetalError>;

    /// Informs the device of the range of a buffer that the CPU has modified, allowing the implementation to
    /// invalidate its caches of the buffer's content.
    ///
    /// When the application writes to a buffer's sysmem copy via [`MTLBuffer::contents`], that range of the buffer
    /// immediately becomes undefined for any accesses by the GPU ([`MTLDevice`](crate::MTLDevice)). To restore
    /// coherency, the buffer modification must be followed by `did_modify_range`, and then followed by a commit of
    /// the [`MTLCommandBuffer`](crate::MTLCommandBuffer) that will access the buffer. `did_modify_range` does not make
    /// the contents coherent for any previously committed command buffers.
    ///
    /// This method is only required if the buffer is created with a storage mode of
    /// [`MTLResourceOptions::STORAGE_MODE_MANAGED`](crate::MTLResourceOptions::STORAGE_MODE_MANAGED). It is not valid
    /// to invoke this method on buffers of other storage modes.
    ///
    /// `range` is the range of bytes that have been modified.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
    #[cfg(any(target_os = "macos", target_abi = "macabi"))]
    #[deprecated(note = "managed storage has no effect on Apple Silicon; use shared storage")]
    fn did_modify_range(
        &self,
        range: Range<usize>,
    );

    /// Adds a marker to a specific range in the buffer.
    ///
    /// When inspecting a buffer in the GPU debugging tools the marker will be shown. `marker` is a label used for the
    /// marker; `range` is the range of bytes the marker is using.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn add_debug_marker(
        &self,
        marker: &str,
        range: Range<usize>,
    );

    /// Removes all debug markers from a buffer.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    fn remove_all_debug_markers(&self);
}

impl MTLBufferExt for ProtocolObject<dyn MTLBuffer> {
    fn new_tensor(
        &self,
        descriptor: &MTLTensorDescriptor,
        offset: usize,
    ) -> Result<Retained<ProtocolObject<dyn MTLTensor>>, MetalError> {
        let mut error: *mut NSError = std::ptr::null_mut();
        let tensor = unsafe { msg_send![self, newTensorWithDescriptor: descriptor, offset: offset, error: &mut error] };
        unsafe { MetalError::result_from_nullable(tensor, error, "newTensorWithDescriptor:offset:error:") }
    }

    #[cfg(any(target_os = "macos", target_abi = "macabi"))]
    fn did_modify_range(
        &self,
        range: Range<usize>,
    ) {
        let _: () = unsafe { msg_send![self, didModifyRange: NSRange::from(range)] };
    }

    fn add_debug_marker(
        &self,
        marker: &str,
        range: Range<usize>,
    ) {
        let _guard = lock_object(self);
        let _: () = unsafe {
            msg_send![
                self,
                addDebugMarker: &*NSString::from_str(marker),
                range: NSRange::from(range),
            ]
        };
    }

    fn remove_all_debug_markers(&self) {
        let _guard = lock_object(self);
        let _: () = unsafe { msg_send![self, removeAllDebugMarkers] };
    }
}
