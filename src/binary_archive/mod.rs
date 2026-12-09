mod binary_archive;
mod binary_archive_descriptor;
mod error;

pub use binary_archive::{MTLBinaryArchive, MTLBinaryArchiveExt};
pub use binary_archive_descriptor::MTLBinaryArchiveDescriptor;
#[cfg(feature = "bon")]
pub use binary_archive_descriptor::MTLBinaryArchiveDescriptorBuilder;
pub use error::{MTLBinaryArchiveError, binary_archive_error_domain};
