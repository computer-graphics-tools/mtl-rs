use std::path::{Path, PathBuf};

use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSURL};

use crate::{MetalError, util::file_url};

extern_class!(
    /// Describes how to create a binary archive.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlbinaryarchivedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLBinaryArchiveDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLBinaryArchiveDescriptor {}
);

unsafe impl CopyingHelper for MTLBinaryArchiveDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLBinaryArchiveDescriptor {}
);

impl MTLBinaryArchiveDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );

    /// The file from which to open a binary archive, or `None` to create an empty archive.
    pub fn path(&self) -> Option<PathBuf> {
        let url: Option<Retained<NSURL>> = unsafe { msg_send![self, url] };
        url.and_then(|url| url.to_file_path())
    }

    /// Sets [`path`][Self::path].
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be represented as a file URL.
    pub fn set_path(
        &self,
        path: Option<&Path>,
    ) -> Result<(), MetalError> {
        let url = path.map(|path| file_url(path, "MTLBinaryArchiveDescriptor::set_path")).transpose()?;
        unsafe {
            let _: () = msg_send![self, setUrl: url.as_deref()];
        }
        Ok(())
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLBinaryArchiveDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    ///
    /// # Errors
    ///
    /// Returns an error if a provided path cannot be represented as a file URL.
    #[builder]
    pub fn builder(path: Option<&Path>) -> Result<Retained<Self>, MetalError> {
        let descriptor = Self::new();
        if let Some(path) = path {
            descriptor.set_path(Some(path))?;
        }
        Ok(descriptor)
    }
}
