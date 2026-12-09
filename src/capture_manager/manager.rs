use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::Retained,
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::NSObjectProtocol;

use crate::{
    MTLCaptureScope, MetalError, MetalErrorBridge,
    capture_manager::{MTLCaptureDescriptor, MTLCaptureDestination},
    command_queue::MTLCommandQueue,
    device::MTLDevice,
};

extern_class!(
    /// Retrieves the shared capture manager and provides APIs to create capture scopes and trigger captures from code.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Thread safety
    ///
    /// `Send + Sync`: [`shared`](Self::shared) returns one process-wide instance to every thread, and its only
    /// settable property, the default capture scope, is atomic.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLCaptureManager;
);

// SAFETY (Send + Sync): `+sharedCaptureManager` hands the same instance to every thread, and the header
// declares `defaultCaptureScope` `strong, atomic`; every other property is read-only.
unsafe impl Send for MTLCaptureManager {}
unsafe impl Sync for MTLCaptureManager {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLCaptureManager {}
);

impl MTLCaptureManager {
    extern_methods!(
        /// Retrieves the shared capture manager for this process.
        ///
        /// There is only one capture manager per process. It lets you create capture scopes and trigger
        /// captures from code. When a capture completes, Xcode displays it and pauses the application.
        /// Only command buffers created after starting a capture and committed before stopping it are
        /// captured.
        #[unsafe(method(sharedCaptureManager))]
        #[unsafe(method_family = none)]
        pub fn shared() -> Retained<MTLCaptureManager>;

        /// Creates a new capture scope for `device`.
        #[unsafe(method(newCaptureScopeWithDevice:))]
        #[unsafe(method_family = new)]
        pub fn new_capture_scope_with_device(
            &self,
            device: &ProtocolObject<dyn MTLDevice>,
        ) -> Retained<ProtocolObject<dyn MTLCaptureScope>>;

        /// Creates a new capture scope for `command_queue`.
        #[unsafe(method(newCaptureScopeWithCommandQueue:))]
        #[unsafe(method_family = new)]
        pub fn new_capture_scope_with_command_queue(
            &self,
            command_queue: &ProtocolObject<dyn MTLCommandQueue>,
        ) -> Retained<ProtocolObject<dyn MTLCaptureScope>>;

        /// Creates a new capture scope for the Metal 4 `command_queue`.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+ (inferred from MTL4CommandQueue; the header leaves this member unannotated)
        #[unsafe(method(newCaptureScopeWithMTL4CommandQueue:))]
        #[unsafe(method_family = new)]
        pub fn new_capture_scope_with_mtl4_command_queue(
            &self,
            command_queue: &ProtocolObject<dyn crate::MTL4CommandQueue>,
        ) -> Retained<ProtocolObject<dyn MTLCaptureScope>>;

        /// Returns whether `destination` is supported.
        ///
        /// Availability: macOS 10.15+, iOS 13.0+
        #[unsafe(method(supportsDestination:))]
        #[unsafe(method_family = none)]
        pub fn supports_destination(
            &self,
            destination: MTLCaptureDestination,
        ) -> bool;

        /// Starts capturing new command buffers for all queues of `device` until
        /// [`stop_capture`](Self::stop_capture) is called or Xcode's stop capture button is pressed.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 10.15, iOS 13.0
        #[deprecated(note = "use start_capture_with_descriptor instead")]
        #[unsafe(method(startCaptureWithDevice:))]
        #[unsafe(method_family = none)]
        pub fn start_capture_with_device(
            &self,
            device: &ProtocolObject<dyn MTLDevice>,
        );

        /// Starts capturing command buffers of `command_queue` that are created after this call and
        /// committed before [`stop_capture`](Self::stop_capture) is called or Xcode's stop capture
        /// button is clicked.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 10.15, iOS 13.0
        #[deprecated(note = "use start_capture_with_descriptor instead")]
        #[unsafe(method(startCaptureWithCommandQueue:))]
        #[unsafe(method_family = none)]
        pub fn start_capture_with_command_queue(
            &self,
            command_queue: &ProtocolObject<dyn MTLCommandQueue>,
        );

        /// Starts a capture with `capture_scope`, from the scope's beginning until its end.
        ///
        /// The capture is restricted to the scope's device and, if selected, the scope's command queue.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 10.15, iOS 13.0
        #[deprecated(note = "use start_capture_with_descriptor instead")]
        #[unsafe(method(startCaptureWithScope:))]
        #[unsafe(method_family = none)]
        pub fn start_capture_with_scope(
            &self,
            capture_scope: &ProtocolObject<dyn MTLCaptureScope>,
        );

        /// Stops a capture started from code or from Xcode's capture button.
        #[unsafe(method(stopCapture))]
        #[unsafe(method_family = none)]
        pub fn stop_capture(&self);

        /// The default scope to capture when a capture is initiated from Xcode's capture button.
        ///
        /// When `None`, the capture falls back to the drawable present methods of
        /// [`MTLCommandBuffer`](crate::MTLCommandBuffer) and [`MTLDrawable`](crate::MTLDrawable).
        #[unsafe(method(defaultCaptureScope))]
        #[unsafe(method_family = none)]
        pub fn default_capture_scope(&self) -> Option<Retained<ProtocolObject<dyn MTLCaptureScope>>>;

        /// Sets the default scope to capture when a capture is initiated from Xcode's capture button.
        #[unsafe(method(setDefaultCaptureScope:))]
        #[unsafe(method_family = none)]
        pub fn set_default_capture_scope(
            &self,
            scope: Option<&ProtocolObject<dyn MTLCaptureScope>>,
        );

        /// Whether a capture is currently in progress.
        #[unsafe(method(isCapturing))]
        #[unsafe(method_family = none)]
        pub fn is_capturing(&self) -> bool;
    );

    /// Starts capturing until [`stop_capture`](Self::stop_capture) is called.
    ///
    /// Only command buffers created after starting and committed before stopping are captured.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+
    ///
    /// # Errors
    ///
    /// Returns the [`MTLCaptureError`](crate::MTLCaptureError) reason when the capture could not be
    /// started.
    pub fn start_capture_with_descriptor(
        &self,
        descriptor: &MTLCaptureDescriptor,
    ) -> Result<(), MetalError> {
        unsafe { msg_send![self, startCaptureWithDescriptor: descriptor, error: _] }.map_err(MetalError::from_nserror)
    }
}
