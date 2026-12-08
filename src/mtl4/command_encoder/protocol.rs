use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::*;

extern_protocol!(
    /// An encoder that writes GPU commands into a command buffer.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandencoder?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4commandencoder):
    ///
    /// > `protocol MTL4CommandEncoder : NSObjectProtocol`
    ///
    /// Apple does not declare this mutable protocol `Sendable`. These bindings
    /// therefore do not promise `Send` or `Sync`.
    pub unsafe trait MTL4CommandEncoder: NSObjectProtocol {
        /// Returns the command buffer that is currently encoding commands.
        ///
        /// This property may return undefined results if you call it after calling
        /// [`end_encoding`](Self::end_encoding).
        #[unsafe(method(commandBuffer))]
        #[unsafe(method_family = none)]
        fn command_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTL4CommandBuffer>>>;

        /// Encodes a consumer barrier on work you commit to the same command queue.
        ///
        /// The barrier guarantees that any subsequent work you encode in the current command encoder that
        /// corresponds to `before_stages` doesn't proceed until Metal completes all work prior to the
        /// current command encoder corresponding to `after_queue_stages`.
        ///
        /// Metal can reorder the exact point where it applies the barrier, so encode the barrier as close
        /// to the command that consumes the resource as possible. Don't use this method for synchronizing
        /// resource access within the same pass.
        ///
        /// If you need to synchronize work within a pass that you encode with an instance of a subclass of
        /// [`MTLCommandEncoder`], use memory barriers instead. For subclasses of [`MTL4CommandEncoder`], use
        /// encoder barriers.
        ///
        /// You can specify `after_queue_stages` and `before_stages` that contain [`MTLStages`] unrelated to
        /// the current command encoder.
        ///
        /// # Arguments
        ///
        /// * `after_queue_stages` - The stages of work to wait for. This applies to work corresponding to
        ///   these stages you encode in prior command encoders, not the current encoder.
        /// * `before_stages` - The stages of work that wait. This applies to work you encode in the
        ///   current command encoder.
        /// * `visibility_options` - The memory visibility of the barrier.
        #[unsafe(method(barrierAfterQueueStages:beforeStages:visibilityOptions:))]
        #[unsafe(method_family = none)]
        fn barrier_after_queue_stages_before_stages(
            &self,
            after_queue_stages: MTLStages,
            before_stages: MTLStages,
            visibility_options: MTL4VisibilityOptions,
        );

        /// Encodes a producer barrier on work committed to the same command queue.
        ///
        /// The barrier guarantees that any work you encode using subsequent command encoders,
        /// corresponding to `before_queue_stages`, doesn't begin until all commands you previously encode
        /// in the current encoder (and prior encoders), corresponding to `after_stages`, complete.
        ///
        /// You can pass any [`MTLStages`] to `after_stages` and `before_queue_stages`, even stages that
        /// don't relate to the current or prior command encoders.
        ///
        /// # Arguments
        ///
        /// * `after_stages` - The stages of work to wait for. This applies to work corresponding to these
        ///   stages you encode in the current command encoder prior to this barrier command.
        /// * `before_queue_stages` - The stages of work that need to wait. This applies to subsequent
        ///   encoders and not to work in the current command encoder.
        /// * `visibility_options` - The memory visibility of the barrier, controlling cache flush behavior.
        #[unsafe(method(barrierAfterStages:beforeQueueStages:visibilityOptions:))]
        #[unsafe(method_family = none)]
        fn barrier_after_stages_before_queue_stages(
            &self,
            after_stages: MTLStages,
            before_queue_stages: MTLStages,
            visibility_options: MTL4VisibilityOptions,
        );

        /// Encodes an intra-pass barrier that makes the GPU pause before running stages of subsequent
        /// commands until stages of previous commands complete.
        ///
        /// The barrier guarantees that any subsequent work you encode in the current command encoder,
        /// corresponding to `before_encoder_stages`, doesn't begin until all prior commands in this
        /// command encoder, corresponding to `after_encoder_stages`, complete.
        ///
        /// You are responsible for ensuring `after_encoder_stages` and `before_encoder_stages` contain a
        /// combination of [`MTLStages`] for which this encoder can encode commands. For example, for a
        /// [`MTL4ComputeCommandEncoder`] you can provide any combination of [`MTLStages::Dispatch`],
        /// [`MTLStages::Blit`] and [`MTLStages::AccelerationStructure`].
        ///
        /// # Arguments
        ///
        /// * `after_encoder_stages` - The stages of previous commands of this pass that need to complete
        ///   before the stages in `before_encoder_stages` start for subsequent commands in this pass.
        /// * `before_encoder_stages` - The stages of subsequent commands in this pass that wait for the
        ///   stages in `after_encoder_stages`, within this pass, to complete.
        /// * `visibility_options` - The memory visibility of the barrier, controlling cache flush behavior.
        #[unsafe(method(barrierAfterEncoderStages:beforeEncoderStages:visibilityOptions:))]
        #[unsafe(method_family = none)]
        fn barrier_after_encoder_stages_before_encoder_stages(
            &self,
            after_encoder_stages: MTLStages,
            before_encoder_stages: MTLStages,
            visibility_options: MTL4VisibilityOptions,
        );

        /// Encodes a command to update a GPU fence.
        ///
        /// The command updates `fence` after all previously encoded commands in the current command
        /// encoder, corresponding to `after_encoder_stages`, complete. `after_encoder_stages` only applies
        /// to work encoded in the current command encoder.
        ///
        /// Pass a combination of [`MTLStages`] for which this encoder can encode work in
        /// `after_encoder_stages`. For example, for a [`MTL4ComputeCommandEncoder`] you can provide any
        /// combination of [`MTLStages::Dispatch`], [`MTLStages::Blit`] and
        /// [`MTLStages::AccelerationStructure`].
        #[unsafe(method(updateFence:afterEncoderStages:))]
        #[unsafe(method_family = none)]
        fn update_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
            after_encoder_stages: MTLStages,
        );

        /// Encodes a command to wait on a GPU fence.
        ///
        /// The command guarantees that any subsequent work you encode via the current command encoder,
        /// corresponding to `before_encoder_stages`, doesn't begin until all prior updates to `fence`
        /// complete. `before_encoder_stages` only applies to work you encode in the current command
        /// encoder.
        ///
        /// To successfully wait for a fence update, schedule update and wait operations on the same
        /// command queue.
        ///
        /// Pass a combination of [`MTLStages`] for which this encoder can encode work in
        /// `before_encoder_stages`. For example, for a [`MTL4ComputeCommandEncoder`] you can provide any
        /// combination of [`MTLStages::Dispatch`], [`MTLStages::Blit`] and
        /// [`MTLStages::AccelerationStructure`].
        #[unsafe(method(waitForFence:beforeEncoderStages:))]
        #[unsafe(method_family = none)]
        fn wait_for_fence(
            &self,
            fence: &ProtocolObject<dyn MTLFence>,
            before_encoder_stages: MTLStages,
        );

        /// Pops the latest debug group string from this encoder's stack of debug groups.
        #[unsafe(method(popDebugGroup))]
        #[unsafe(method_family = none)]
        fn pop_debug_group(&self);

        /// Declares that all command generation from this encoder is complete.
        #[unsafe(method(endEncoding))]
        #[unsafe(method_family = none)]
        fn end_encoding(&self);
    }
);

/// Rust-native wrappers for [`MTL4CommandEncoder`] methods that take Foundation strings.
pub trait MTL4CommandEncoderExt: MTL4CommandEncoder + Message {
    /// Provides an optional label to assign to the command encoder for debug purposes.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    /// Sets the [`label`][Self::label].
    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    /// Inserts a debug string into the frame data to aid debugging.
    ///
    /// Calling this method doesn't change any behaviors, but can be useful for debugging purposes.
    fn insert_debug_signpost(
        &self,
        string: &str,
    ) {
        unsafe {
            let _: () = msg_send![self, insertDebugSignpost: &*NSString::from_str(string)];
        }
    }

    /// Pushes a string onto this encoder's stack of debug groups.
    fn push_debug_group(
        &self,
        string: &str,
    ) {
        unsafe {
            let _: () = msg_send![self, pushDebugGroup: &*NSString::from_str(string)];
        }
    }
}

impl<T: ?Sized + MTL4CommandEncoder + Message> MTL4CommandEncoderExt for T {}
