use objc2::{Message, extern_protocol, msg_send};
use objc2_foundation::NSObjectProtocol;

use crate::{CallbackBlock, MTLDrawablePresentedHandler};

extern_protocol!(
    /// The protocol that all drawable objects, such as those coming from `CAMetalLayer`, conform to.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but Metal itself presents drawables from a command
    /// buffer's scheduled handler (see
    /// [`present(_:atTime:)`](https://developer.apple.com/documentation/metal/mtlcommandbuffer/present(_:attime:))).
    /// These bindings declare `Send + Sync`, so a drawable can be presented from another thread. Apple documents
    /// no rule for concurrent [`add_presented_handler`](MTLDrawableExt::add_presented_handler) calls.
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLDrawable` protocol.
    pub unsafe trait MTLDrawable: NSObjectProtocol + Send + Sync {
        /// Presents this drawable as soon as possible.
        #[unsafe(method(present))]
        #[unsafe(method_family = none)]
        fn present(&self);

        /// Presents this drawable at the given host time, in seconds.
        #[unsafe(method(presentAtTime:))]
        #[unsafe(method_family = none)]
        fn present_at_time(
            &self,
            presentation_time: f64,
        );

        /// Presents this drawable while setting a minimum duration, in seconds, before allowing this
        /// drawable to appear on the display.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 10.3+
        #[unsafe(method(presentAfterMinimumDuration:))]
        #[unsafe(method_family = none)]
        fn present_after_minimum_duration(
            &self,
            duration: f64,
        );

        /// The host time, in seconds, that this drawable was presented on screen.
        ///
        /// Returns zero if a frame has not been presented or has been skipped.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 10.3+
        #[unsafe(method(presentedTime))]
        #[unsafe(method_family = none)]
        fn presented_time(&self) -> f64;

        /// The monotonically incremented ID for all drawable objects created from the same
        /// `CAMetalLayer` object.
        ///
        /// The value starts from 0.
        ///
        /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 10.3+
        #[unsafe(method(drawableID))]
        #[unsafe(method_family = none)]
        fn drawable_id(&self) -> usize;
    }
);

/// Rust-native handler registration for [`MTLDrawable`].
pub trait MTLDrawableExt: MTLDrawable + Message {
    /// Adds a handler to be called when this drawable is presented on screen.
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 10.3+
    fn add_presented_handler(
        &self,
        handler: &MTLDrawablePresentedHandler,
    );
}

impl<T> MTLDrawableExt for T
where
    T: MTLDrawable + Message,
{
    fn add_presented_handler(
        &self,
        handler: &MTLDrawablePresentedHandler,
    ) {
        unsafe {
            let _: () = msg_send![self, addPresentedHandler: handler.as_block()];
        }
    }
}
