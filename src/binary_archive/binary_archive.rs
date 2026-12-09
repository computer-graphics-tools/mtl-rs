use std::path::Path;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSError, NSObjectProtocol, NSString};

use crate::{
    MTLComputePipelineDescriptor, MTLDevice, MTLFunctionDescriptor, MTLLibrary, MTLMeshRenderPipelineDescriptor,
    MTLRenderPipelineDescriptor, MetalError, MetalErrorBridge, function_stitching::MTLStitchedLibraryDescriptor,
    render_pipeline::MTLTileRenderPipelineDescriptor, util::file_url,
};

extern_protocol!(
    /// A container of pipeline state descriptors and their associated compiled code.
    ///
    /// A binary archive persists compiled pipeline state objects for a device, so a later run of the app can
    /// skip recompilation. Pipeline state descriptors can list archives in which the device looks up compiled
    /// code before compiling. If no archive contains the requested code (for example, because an OS or driver
    /// update made the archive outdated), the pipeline state is compiled as usual.
    ///
    /// Populate an archive by adding the functions of pipeline state descriptors, then write it to disk with
    /// [`MTLBinaryArchiveExt::serialize_to_path`]. The `lipo` tool can combine archives generated for
    /// different devices into one archive to ship with the app.
    ///
    /// Metal also maintains its own per-app cache of compiled code, which accelerates pipeline creation after
    /// the first time a pipeline is created; a binary archive accelerates even the first run. Updating an
    /// archive at runtime in a shipping app is not recommended, as it requires corruption resiliency and
    /// careful storage management; populate archives during development and ship them as assets.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbinaryarchive?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its only settable property, the label, is atomic,
    /// and Metal reads archives from its own compiler threads while it builds pipelines. These bindings declare
    /// `Send + Sync`. Apple documents no thread-safety rule for adding functions or serializing.
    pub unsafe trait MTLBinaryArchive: NSObjectProtocol + Send + Sync {
        /// The device this resource was created against. This resource can only be used with this device.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    }
);

/// Methods of [`MTLBinaryArchive`] that convert Foundation types to Rust types.
///
/// Every `add_*` method silently accepts functions that are referenced multiple times. Their errors may come
/// from the [`binary_archive_error_domain`](crate::binary_archive_error_domain).
pub trait MTLBinaryArchiveExt: MTLBinaryArchive + Message {
    /// A string to help identify this object.
    fn label(&self) -> Option<String>;

    /// Sets [`label`][Self::label].
    fn set_label(
        &self,
        label: Option<&str>,
    );

    /// Adds the functions of a compute pipeline state descriptor to the archive.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the addition fails.
    fn add_compute_pipeline_functions(
        &self,
        descriptor: &MTLComputePipelineDescriptor,
    ) -> Result<(), MetalError>;

    /// Adds the functions of a render pipeline state descriptor to the archive.
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the addition fails.
    fn add_render_pipeline_functions(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
    ) -> Result<(), MetalError>;

    /// Adds the functions of a tile render pipeline state descriptor to the archive.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 14.5+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the addition fails.
    fn add_tile_render_pipeline_functions(
        &self,
        descriptor: &MTLTileRenderPipelineDescriptor,
    ) -> Result<(), MetalError>;

    /// Adds the functions of a mesh render pipeline state descriptor to the archive.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the addition fails.
    fn add_mesh_render_pipeline_functions(
        &self,
        descriptor: &MTLMeshRenderPipelineDescriptor,
    ) -> Result<(), MetalError>;

    /// Adds the functions of a stitched library descriptor to the archive.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the addition fails.
    fn add_library(
        &self,
        descriptor: &MTLStitchedLibraryDescriptor,
    ) -> Result<(), MetalError>;

    /// Adds the `visible` or `intersection` function that `descriptor` describes, from `library`, to the
    /// archive.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    ///
    /// # Errors
    ///
    /// Returns the error Metal reports when the addition fails, including file access or I/O errors.
    fn add_function(
        &self,
        descriptor: &MTLFunctionDescriptor,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<(), MetalError>;

    /// Writes the contents of the archive to the file at `path`.
    ///
    /// A later instance of the app can open the file to use its contents without recompiling.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL, or the error Metal reports when writing
    /// fails, including file access or I/O errors.
    fn serialize_to_path(
        &self,
        path: &Path,
    ) -> Result<(), MetalError>;
}

impl MTLBinaryArchiveExt for ProtocolObject<dyn MTLBinaryArchive> {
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

    fn add_compute_pipeline_functions(
        &self,
        descriptor: &MTLComputePipelineDescriptor,
    ) -> Result<(), MetalError> {
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![self, addComputePipelineFunctionsWithDescriptor: descriptor, error: _] };
        result.map_err(MetalError::from_nserror)
    }

    fn add_render_pipeline_functions(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
    ) -> Result<(), MetalError> {
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![self, addRenderPipelineFunctionsWithDescriptor: descriptor, error: _] };
        result.map_err(MetalError::from_nserror)
    }

    fn add_tile_render_pipeline_functions(
        &self,
        descriptor: &MTLTileRenderPipelineDescriptor,
    ) -> Result<(), MetalError> {
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![self, addTileRenderPipelineFunctionsWithDescriptor: descriptor, error: _] };
        result.map_err(MetalError::from_nserror)
    }

    fn add_mesh_render_pipeline_functions(
        &self,
        descriptor: &MTLMeshRenderPipelineDescriptor,
    ) -> Result<(), MetalError> {
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![self, addMeshRenderPipelineFunctionsWithDescriptor: descriptor, error: _] };
        result.map_err(MetalError::from_nserror)
    }

    fn add_library(
        &self,
        descriptor: &MTLStitchedLibraryDescriptor,
    ) -> Result<(), MetalError> {
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![self, addLibraryWithDescriptor: descriptor, error: _] };
        result.map_err(MetalError::from_nserror)
    }

    fn add_function(
        &self,
        descriptor: &MTLFunctionDescriptor,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<(), MetalError> {
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![self, addFunctionWithDescriptor: descriptor, library: library, error: _] };
        result.map_err(MetalError::from_nserror)
    }

    fn serialize_to_path(
        &self,
        path: &Path,
    ) -> Result<(), MetalError> {
        let url = file_url(path, "serializeToURL:error:")?;
        let result: Result<(), Retained<NSError>> = unsafe { msg_send![self, serializeToURL: &*url, error: _] };
        result.map_err(MetalError::from_nserror)
    }
}
