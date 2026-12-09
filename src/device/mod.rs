mod architecture;
mod argument_buffers_tier;
mod counter_sampling_point;
mod device;
mod device_certification;
mod device_error;
#[cfg(target_os = "macos")]
mod device_location;
#[cfg(target_os = "macos")]
mod device_notification;
#[cfg(not(target_abi = "macabi"))]
mod feature_set;
mod gpu_family;
mod io_compression_method;
mod read_write_texture_tier;
mod size_and_align;
mod sparse_texture_region_alignment_mode;

pub use architecture::MTLArchitecture;
pub use argument_buffers_tier::MTLArgumentBuffersTier;
pub use counter_sampling_point::MTLCounterSamplingPoint;
pub use device::{MTLDevice, MTLDeviceExt, MTLTimestamp, NoCopyBufferError};
pub use device_certification::{
    DeviceCertification, ProcessPerformanceProfile, has_performance_profile, is_device_certified_for,
    process_info_performance_profile_did_change_notification,
};
pub use device_error::{MTLDeviceError, device_error_domain};
#[cfg(target_os = "macos")]
#[expect(deprecated, reason = "re-exports the deprecated MTLDeviceLocation")]
pub use device_location::MTLDeviceLocation;
#[cfg(target_os = "macos")]
pub use device_notification::{MTLDeviceNotificationHandler, MTLDeviceObserver};
#[cfg(target_os = "macos")]
#[expect(deprecated, reason = "re-exports the deprecated device-notification functions")]
pub use device_notification::{
    copy_all_devices_with_observer, device_removal_requested_notification, device_was_added_notification,
    device_was_removed_notification, remove_device_observer,
};
#[cfg(not(target_abi = "macabi"))]
#[expect(deprecated, reason = "re-exports the deprecated MTLFeatureSet")]
pub use feature_set::MTLFeatureSet;
pub use gpu_family::MTLGPUFamily;
pub use io_compression_method::MTLIOCompressionMethod;
pub use read_write_texture_tier::MTLReadWriteTextureTier;
pub use size_and_align::MTLSizeAndAlign;
pub use sparse_texture_region_alignment_mode::MTLSparseTextureRegionAlignmentMode;
