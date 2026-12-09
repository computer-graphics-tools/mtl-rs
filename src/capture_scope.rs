use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MTL4CommandQueue, MTLCommandQueue, MTLDevice};

extern_protocol!(
    /// A scope that brackets GPU work for a debugging capture.
    ///
    /// Only command buffers created after [`begin_scope`](MTLCaptureScope::begin_scope) and committed
    /// before [`end_scope`](MTLCaptureScope::end_scope) are captured.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its label is atomic and its other properties are
    /// read-only. These bindings declare `Send + Sync`, so a scope can be begun and ended on a render thread
    /// and installed as the default scope from another.
    pub unsafe trait MTLCaptureScope: NSObjectProtocol + Send + Sync {
        /// Marks the beginning of the capture scope.
        ///
        /// Call this repeatedly per frame.
        #[unsafe(method(beginScope))]
        #[unsafe(method_family = none)]
        fn begin_scope(&self);

        /// Marks the end of the capture scope.
        ///
        /// Call this repeatedly per frame.
        #[unsafe(method(endScope))]
        #[unsafe(method_family = none)]
        fn end_scope(&self);

        /// The associated device; this scope captures Metal commands from it.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// The command queue this scope is restricted to.
        ///
        /// If set, this scope only captures Metal commands from this queue. Defaults to `None`, which
        /// captures all command queues of the associated device.
        #[unsafe(method(commandQueue))]
        #[unsafe(method_family = none)]
        fn command_queue(&self) -> Option<Retained<ProtocolObject<dyn MTLCommandQueue>>>;

        /// The Metal 4 command queue this scope is restricted to.
        ///
        /// If set, this scope only captures Metal commands from this queue. Defaults to `None`, which
        /// captures all command queues of the associated device.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+ (inferred from MTL4CommandQueue; the header leaves this member unannotated)
        #[unsafe(method(mtl4CommandQueue))]
        #[unsafe(method_family = none)]
        fn mtl4_command_queue(&self) -> Option<Retained<ProtocolObject<dyn MTL4CommandQueue>>>;
    }
);

/// Rust-native label access for [`MTLCaptureScope`].
pub trait MTLCaptureScopeExt: MTLCaptureScope + Message {
    /// The scope label.
    ///
    /// Xcode lists created capture scopes when you long-press the capture button, and captures over
    /// the selected scope.
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Sets the scope label.
    fn set_label(
        &self,
        label: Option<&str>,
    ) where
        Self: Sized,
    {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

impl<T: MTLCaptureScope + Message> MTLCaptureScopeExt for T {}
