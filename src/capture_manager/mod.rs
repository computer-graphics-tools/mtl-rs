mod capture_destination;
mod capture_error;
mod descriptor;
mod manager;

pub use capture_destination::MTLCaptureDestination;
pub use capture_error::{MTLCaptureError, capture_error_domain};
#[cfg(feature = "bon")]
pub use descriptor::MTLCaptureDescriptorBuilder;
pub use descriptor::{MTLCaptureDescriptor, MTLCaptureTarget, UnknownMTLCaptureTarget};
pub use manager::MTLCaptureManager;
