use std::path::Path;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MetalError, MetalErrorBridge, device::MTLDevice, util::file_url};

extern_protocol!(
    /// A container for the binary representation of code compiled for a device.
    ///
    /// A dynamic library is created either by compiling a library whose type is
    /// [`MTLLibraryType::DYNAMIC`](crate::MTLLibraryType::DYNAMIC) for the current device, or by loading a
    /// previously serialized dynamic library from a file. When a file has no compiled code for the current
    /// device (or the driver has become incompatible with it), Metal compiles the library contents it holds
    /// instead. Either way, a successfully created dynamic library contains compiled code for the current
    /// device.
    ///
    /// Use it through [`MTLComputePipelineDescriptor::preloaded_libraries`](crate::MTLComputePipelineDescriptor::preloaded_libraries)
    /// to load its code into a compute pipeline state, or through
    /// [`MTLCompileOptions::libraries`](crate::MTLCompileOptions::libraries) to link another library against
    /// it, which embeds its install name in the resulting library. Creating a compute pipeline state from a
    /// function in that library loads dynamic libraries from the embedded install names, and fails if one
    /// cannot be loaded or if unresolved symbols remain after searching the implicitly loaded and preloaded
    /// libraries. On success, the pipeline state retains the dynamic libraries it used.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldynamiclibrary?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtldynamiclibrary):
    ///
    /// > `protocol MTLDynamicLibrary : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLDynamicLibrary: NSObjectProtocol + Send + Sync {
        /// The device this resource was created against. This resource can only be used with this device.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    }
);

/// Methods of [`MTLDynamicLibrary`] that convert Foundation types to Rust types.
pub trait MTLDynamicLibraryExt: MTLDynamicLibrary + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>;

    /// Sets [`label`][Self::label].
    fn set_label(
        &self,
        label: Option<&str>,
    );

    /// The install name of this dynamic library.
    fn install_name(&self) -> String;

    /// Writes the contents of the dynamic library to the file at `path`.
    ///
    /// On success, the file contains the library the dynamic library was created from, and the compiled code
    /// for the current device. Offline tools can combine such files to hold compiled code for multiple
    /// devices. If this dynamic library was loaded from a file with compiled code for multiple devices, only
    /// the code for the current device is written.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports when writing
    /// fails. Metal errors may come from the [`dynamic_library_error_domain`](crate::dynamic_library_error_domain)
    /// or relate to file access and I/O.
    fn serialize_to_path(
        &self,
        path: &Path,
    ) -> Result<(), MetalError>;
}

impl MTLDynamicLibraryExt for ProtocolObject<dyn MTLDynamicLibrary> {
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|s| s.to_string())
    }

    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    fn install_name(&self) -> String {
        let s: Retained<NSString> = unsafe { msg_send![self, installName] };
        s.to_string()
    }

    fn serialize_to_path(
        &self,
        path: &Path,
    ) -> Result<(), MetalError> {
        let url = file_url(path, "serializeToURL:error:")?;
        unsafe { msg_send![self, serializeToURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }
}
