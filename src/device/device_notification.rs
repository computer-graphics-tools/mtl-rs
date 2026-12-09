use core::ptr::NonNull;

use block2::{Block, RcBlock};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};

use crate::{MTLDevice, abort_on_panic, util::weak_symbol};

/// The name posted when a Metal device is added to the system, or `None` when the running OS
/// predates it.
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
#[deprecated(note = "Metal device notifications do not apply to Apple silicon")]
pub fn device_was_added_notification() -> Option<String> {
    unsafe { weak_symbol::<&&NSString>(c"MTLDeviceWasAddedNotification") }.map(|name| name.to_string())
}

/// The name posted when the user requests that an application stop using a device, or `None` when
/// the running OS predates it.
///
/// Applications should assume the device will be removed imminently; Metal removes it from the
/// device list before posting this notification. Immediately begin releasing all resources created
/// on the device, and any references to the device itself.
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
#[deprecated(note = "Metal device notifications do not apply to Apple silicon")]
pub fn device_removal_requested_notification() -> Option<String> {
    unsafe { weak_symbol::<&&NSString>(c"MTLDeviceRemovalRequestedNotification") }.map(|name| name.to_string())
}

/// The name posted when a Metal device is removed from the system, or `None` when the running OS
/// predates it.
///
/// Metal posts it if the device is removed while references to it remain, after a surprise or
/// forced disconnect. Any later use of the device fails.
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
#[deprecated(note = "Metal device notifications do not apply to Apple silicon")]
pub fn device_was_removed_notification() -> Option<String> {
    unsafe { weak_symbol::<&&NSString>(c"MTLDeviceWasRemovedNotification") }.map(|name| name.to_string())
}

type DeviceNotificationBlock = dyn Fn(NonNull<ProtocolObject<dyn MTLDevice>>, NonNull<NSString>);

/// A sendable handler used by the legacy Metal device-notification APIs.
///
/// Only [`copy_all_devices_with_observer`] consumes it, and that function carries the deprecation.
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLDeviceNotificationHandler(RcBlock<DeviceNotificationBlock>);

unsafe impl Send for MTLDeviceNotificationHandler {}
unsafe impl Sync for MTLDeviceNotificationHandler {}

impl MTLDeviceNotificationHandler {
    /// Creates a handler whose captured state can safely be sent to and shared
    /// with Metal's callback thread.
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtldevicenotificationhandler):
    ///
    /// > `typealias MTLDeviceNotificationHandler = @Sendable (any MTLDevice, MTLDeviceNotificationName) -> Void`
    ///
    /// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
    pub fn new<F>(handler: F) -> Self
    where
        F: Fn(&ProtocolObject<dyn MTLDevice>, &str) + Send + Sync + 'static,
    {
        Self(RcBlock::new(move |device: NonNull<ProtocolObject<dyn MTLDevice>>, name: NonNull<NSString>| {
            let name = unsafe { name.as_ref() }.to_string();
            abort_on_panic(|| handler(unsafe { device.as_ref() }, &name));
        }))
    }
}

/// An opaque token that owns a legacy Metal device-change observer.
///
/// Only [`copy_all_devices_with_observer`] produces it, and that function carries the deprecation.
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
///
/// # Thread safety
///
/// `Send + Sync`: the token exposes no methods; it is only retained, released and passed back to
/// [`remove_device_observer`].
pub struct MTLDeviceObserver(Retained<ProtocolObject<dyn NSObjectProtocol>>);

unsafe impl Send for MTLDeviceObserver {}
unsafe impl Sync for MTLDeviceObserver {}

/// Returns all devices and installs a legacy device-change observer, or `None` when the running OS
/// predates `MTLCopyAllDevicesWithObserver`.
///
/// The returned observer owns the +1 retain count documented by Metal. Pass
/// it to [`remove_device_observer`] to stop notifications.
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
///
/// # Panics
///
/// Panics if Metal violates its documented non-null return contract.
#[deprecated(note = "Metal device notifications do not apply to Apple silicon")]
pub fn copy_all_devices_with_observer(
    handler: &MTLDeviceNotificationHandler
) -> Option<(Box<[Retained<ProtocolObject<dyn MTLDevice>>]>, Option<MTLDeviceObserver>)> {
    let copy_all_devices_with_observer = unsafe {
        weak_symbol::<
            unsafe extern "C" fn(
                *mut *mut ProtocolObject<dyn NSObjectProtocol>,
                &Block<DeviceNotificationBlock>,
            ) -> *mut NSArray<ProtocolObject<dyn MTLDevice>>,
        >(c"MTLCopyAllDevicesWithObserver")
    }?;
    let mut observer = core::ptr::null_mut();
    let devices = unsafe { copy_all_devices_with_observer(&mut observer, &handler.0) };
    let devices = unsafe { Retained::from_raw(devices).expect("MTLCopyAllDevicesWithObserver returned a null array") };
    let observer = unsafe { Retained::from_raw(observer) }.map(MTLDeviceObserver);
    Some((devices.to_vec().into_boxed_slice(), observer))
}

/// Removes a legacy Metal device-change observer.
///
/// `observer` should be the object returned by
/// [`copy_all_devices_with_observer`].
///
/// Availability: macOS 10.13+; deprecated in macOS 27.0; unavailable on iOS
///
/// # Panics
///
/// Panics if `MTLRemoveDeviceObserver` is missing although `MTLCopyAllDevicesWithObserver` exists.
#[deprecated(note = "Metal device notifications do not apply to Apple silicon")]
pub fn remove_device_observer(observer: MTLDeviceObserver) {
    // An observer exists only if `MTLCopyAllDevicesWithObserver` resolved, and both functions ship together.
    let remove_device_observer = unsafe {
        weak_symbol::<unsafe extern "C" fn(&ProtocolObject<dyn NSObjectProtocol>)>(c"MTLRemoveDeviceObserver")
    }
    .expect("MTLRemoveDeviceObserver is missing although MTLCopyAllDevicesWithObserver exists");
    unsafe { remove_device_observer(&observer.0) };
}
