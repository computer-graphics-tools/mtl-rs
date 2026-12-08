use core::ffi::{c_char, c_void};
use std::{ffi::CString, io, os::unix::ffi::OsStrExt, path::Path};

use crate::{device::MTLIOCompressionMethod, io_compressor::MTLIOCompressionStatus, util::weak_symbol};

/// A context that writes a stream of data to a compressed pack file that
/// [`MTLIOFileHandle`](crate::MTLIOFileHandle) can read.
///
/// Intended for offline tools that process and generate assets.
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtliocompressioncontext?language=objc)
///
/// # Panics
///
/// Dropping a context without calling
/// [`flush_and_destroy`](Self::flush_and_destroy) panics if writing the pack
/// file fails; call `flush_and_destroy` to handle
/// [`MTLIOCompressionStatus::ERROR`] instead.
///
/// # Thread safety
///
/// `Send` but not `Sync`: the context has a single owner and appends through `&mut self`, and
/// Metal documents no thread affinity for it.
pub struct MTLIOCompressionContext {
    raw: *mut c_void,
    append_data_fn: unsafe extern "C-unwind" fn(*mut c_void, *const c_void, usize),
    flush_and_destroy_fn: unsafe extern "C-unwind" fn(*mut c_void) -> MTLIOCompressionStatus,
}

unsafe impl Send for MTLIOCompressionContext {}

impl MTLIOCompressionContext {
    /// The default chunk size to use for a compression context, or `None` when
    /// the running OS predates it.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn default_chunk_size() -> Option<usize> {
        unsafe { weak_symbol::<unsafe extern "C-unwind" fn() -> usize>(c"MTLIOCompressionContextDefaultChunkSize") }
            .map(|default_chunk_size| unsafe { default_chunk_size() })
    }

    /// Creates a context that writes a stream of data to `path` using `method`
    /// and `chunk_size`.
    ///
    /// # Errors
    ///
    /// Returns [`io::ErrorKind::InvalidInput`] when `path` contains a NUL byte,
    /// the OS error (`errno`) when the file cannot be opened, and
    /// [`io::ErrorKind::Unsupported`] when the running OS predates the API.
    /// An unsupported `method` also returns an error, but Metal does not set
    /// `errno` for it, so the reported OS error may be meaningless.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn new(
        path: &Path,
        method: MTLIOCompressionMethod,
        chunk_size: usize,
    ) -> io::Result<Self> {
        let (Some(create_fn), Some(append_data_fn), Some(flush_and_destroy_fn)) = (unsafe {
            (
                weak_symbol::<unsafe extern "C-unwind" fn(*const c_char, MTLIOCompressionMethod, usize) -> *mut c_void>(
                    c"MTLIOCreateCompressionContext",
                ),
                weak_symbol(c"MTLIOCompressionContextAppendData"),
                weak_symbol(c"MTLIOFlushAndDestroyCompressionContext"),
            )
        }) else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        let path = CString::new(path.as_os_str().as_bytes())?;
        let raw = unsafe { create_fn(path.as_ptr(), method, chunk_size) };
        if raw.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self {
                raw,
                append_data_fn,
                flush_and_destroy_fn,
            })
        }
    }

    /// Appends data to the compression stream.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn append_data(
        &mut self,
        data: &[u8],
    ) {
        unsafe { (self.append_data_fn)(self.raw, data.as_ptr().cast(), data.len()) };
    }

    /// Closes the context and writes the pack file.
    ///
    /// Availability: macOS 13.0+, iOS 16.0+
    pub fn flush_and_destroy(self) -> MTLIOCompressionStatus {
        let status = unsafe { (self.flush_and_destroy_fn)(self.raw) };
        core::mem::forget(self);
        status
    }
}

impl Drop for MTLIOCompressionContext {
    /// Flushes and destroys a context that was not consumed by
    /// [`flush_and_destroy`][Self::flush_and_destroy]; panics if writing the pack file fails.
    fn drop(&mut self) {
        let status = unsafe { (self.flush_and_destroy_fn)(self.raw) };
        // A second panic during unwinding would abort the process.
        if !std::thread::panicking() {
            assert_eq!(status, MTLIOCompressionStatus::COMPLETE, "MTLIOFlushAndDestroyCompressionContext failed");
        }
    }
}
