use objc2::{Encode, Encoding, RefEncode, msg_send, sel};
use objc2_foundation::{NSNotificationName, NSObjectProtocol, NSProcessInfo};

use crate::util::weak_symbol;

/// A performance tier the current device can be certified for, such as iPhone performance gaming.
///
/// Check certification with [`is_device_certified_for`](crate::is_device_certified_for).
///
/// Availability: macOS 15.0+, iOS 18.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceCertification(pub i64);

unsafe impl Encode for DeviceCertification {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for DeviceCertification {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

impl DeviceCertification {
    /// The iPhone performance gaming tier, or `None` when the running OS predates it.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn iphone_performance_gaming() -> Option<Self> {
        unsafe { weak_symbol::<&i64>(c"NSDeviceCertificationiPhonePerformanceGaming") }.map(|tier| Self(*tier))
    }
}

/// A performance profile the process can run under, such as default or sustained.
///
/// Check support with [`has_performance_profile`].
///
/// Availability: macOS 15.0+, iOS 18.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProcessPerformanceProfile(pub i64);

unsafe impl Encode for ProcessPerformanceProfile {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for ProcessPerformanceProfile {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

impl ProcessPerformanceProfile {
    /// The default process performance profile, or `None` when the running OS predates it.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn default_profile() -> Option<Self> {
        unsafe { weak_symbol::<&i64>(c"NSProcessPerformanceProfileDefault") }.map(|profile| Self(*profile))
    }

    /// The sustained process performance profile, or `None` when the running OS predates it.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn sustained() -> Option<Self> {
        unsafe { weak_symbol::<&i64>(c"NSProcessPerformanceProfileSustained") }.map(|profile| Self(*profile))
    }
}

/// Notification sent when the process performance profile changes, or `None` when the running OS
/// predates it.
///
/// Availability: macOS 15.0+, iOS 18.0+
pub fn process_info_performance_profile_did_change_notification() -> Option<String> {
    unsafe { weak_symbol::<&&NSNotificationName>(c"NSProcessInfoPerformanceProfileDidChangeNotification") }
        .map(|name| name.to_string())
}

/// Returns whether the current device is certified for `performance_tier`, or `None` when the
/// running OS predates the query.
///
/// Availability: macOS 15.0+, iOS 18.0+
pub fn is_device_certified_for(performance_tier: DeviceCertification) -> Option<bool> {
    let process_info = NSProcessInfo::processInfo();
    process_info
        .respondsToSelector(sel!(isDeviceCertifiedFor:))
        .then(|| unsafe { msg_send![&*process_info, isDeviceCertifiedFor: performance_tier] })
}

/// Returns whether the current process supports `performance_profile`, or `None` when the running
/// OS predates the query.
///
/// Availability: macOS 15.0+, iOS 18.0+
pub fn has_performance_profile(performance_profile: ProcessPerformanceProfile) -> Option<bool> {
    let process_info = NSProcessInfo::processInfo();
    process_info
        .respondsToSelector(sel!(hasPerformanceProfile:))
        .then(|| unsafe { msg_send![&*process_info, hasPerformanceProfile: performance_profile] })
}
