use objc2::{extern_protocol, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSObjectProtocol;

use crate::*;

extern_protocol!(
    /// A command queue that you use to commit and synchronize command buffers and to perform other GPU
    /// operations.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandqueue?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4commandqueue):
    ///
    /// > `protocol MTL4CommandQueue : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTL4CommandQueue: NSObjectProtocol + Send + Sync {
        /// Returns the GPU device that the command queue belongs to.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Schedules an operation to signal `event` with `value` after all GPU work prior to this point
        /// is complete.
        #[unsafe(method(signalEvent:value:))]
        #[unsafe(method_family = none)]
        fn signal_event(
            &self,
            event: &ProtocolObject<dyn MTLEvent>,
            value: u64,
        );

        /// Schedules an operation to wait for `event` to reach `value` before continuing to execute any
        /// future GPU work.
        #[unsafe(method(waitForEvent:value:))]
        #[unsafe(method_family = none)]
        fn wait_for_event(
            &self,
            event: &ProtocolObject<dyn MTLEvent>,
            value: u64,
        );

        /// Schedules a signal operation on the command queue to indicate when rendering to a Metal
        /// drawable is complete.
        ///
        /// Signaling when rendering to `drawable` is complete indicates that it's safe to present it to
        /// the display.
        ///
        /// You are responsible for calling this method after committing all command buffers that contain
        /// commands targeting this drawable, and before calling [`MTLDrawable::present`],
        /// [`MTLDrawable::present_at_time`], or [`MTLDrawable::present_after_minimum_duration`].
        ///
        /// This method doesn't trigger the presentation of the drawable, and fails if you call it after
        /// any of the present methods, or if you call it multiple times.
        ///
        /// Metal doesn't guarantee that command buffers you commit to the command queue after calling
        /// this method execute before presentation.
        #[unsafe(method(signalDrawable:))]
        #[unsafe(method_family = none)]
        fn signal_drawable(
            &self,
            drawable: &ProtocolObject<dyn MTLDrawable>,
        );

        /// Schedules a wait operation on the command queue to ensure the display is no longer using a
        /// specific Metal drawable.
        ///
        /// Use this method to ensure the display is no longer using `drawable` before executing any
        /// subsequent commands.
        ///
        /// This method returns immediately and doesn't perform any synchronization on the current thread.
        /// You are responsible for calling this method before committing any command buffers containing
        /// commands that target this drawable.
        ///
        /// Call this method multiple times if you commit your command buffers to multiple command queues.
        #[unsafe(method(waitForDrawable:))]
        #[unsafe(method_family = none)]
        fn wait_for_drawable(
            &self,
            drawable: &ProtocolObject<dyn MTLDrawable>,
        );

        /// Marks a residency set as part of this command queue.
        ///
        /// Ensures that Metal makes `residency_set` resident during the execution of all command buffers
        /// you commit to this command queue.
        ///
        /// Each command queue supports up to 32 unique residency set instances.
        #[unsafe(method(addResidencySet:))]
        #[unsafe(method_family = none)]
        fn add_residency_set(
            &self,
            residency_set: &ProtocolObject<dyn MTLResidencySet>,
        );

        /// Removes a residency set from the command queue.
        ///
        /// After calling this method, only the remaining residency sets remain resident during the
        /// execution of the command buffers you commit to this command queue.
        #[unsafe(method(removeResidencySet:))]
        #[unsafe(method_family = none)]
        fn remove_residency_set(
            &self,
            residency_set: &ProtocolObject<dyn MTLResidencySet>,
        );
    }
);
