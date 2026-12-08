use objc2::{extern_protocol, rc::Retained, runtime::ProtocolObject};

use crate::{
    MTLCommandEncoder,
    render_command_encoder::MTLRenderCommandEncoder,
    render_pass::{MTLStoreAction, MTLStoreActionOptions},
};

extern_protocol!(
    /// An encoder that splits a single render-to-texture pass across multiple threads.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlparallelrendercommandencoder?language=objc)
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLParallelRenderCommandEncoder` protocol.
    pub unsafe trait MTLParallelRenderCommandEncoder: MTLCommandEncoder {
        /// Returns a new render command encoder that may encode on a different thread, or `None`.
        #[unsafe(method(renderCommandEncoder))]
        #[unsafe(method_family = none)]
        fn render_command_encoder(&self) -> Option<Retained<ProtocolObject<dyn MTLRenderCommandEncoder>>>;

        /// Finalizes the store action of the color attachment at `color_attachment_index`.
        ///
        /// If that attachment's store action was [`MTLStoreAction::UNKNOWN`] when the render
        /// command encoder was created, call this before ending encoding. `store_action` can be
        /// any value other than [`MTLStoreAction::UNKNOWN`].
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setColorStoreAction:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_color_store_action(
            &self,
            store_action: MTLStoreAction,
            color_attachment_index: usize,
        );

        /// Finalizes the store action of the depth attachment.
        ///
        /// If the depth attachment's store action was [`MTLStoreAction::UNKNOWN`] when the render
        /// command encoder was created, call this before ending encoding.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setDepthStoreAction:))]
        #[unsafe(method_family = none)]
        fn set_depth_store_action(
            &self,
            store_action: MTLStoreAction,
        );

        /// Finalizes the store action of the stencil attachment.
        ///
        /// If the stencil attachment's store action was [`MTLStoreAction::UNKNOWN`] when the
        /// render command encoder was created, call this before ending encoding.
        ///
        /// Availability: macOS 10.12+, iOS 10.0+
        #[unsafe(method(setStencilStoreAction:))]
        #[unsafe(method_family = none)]
        fn set_stencil_store_action(
            &self,
            store_action: MTLStoreAction,
        );

        /// Finalizes the store action options of the color attachment at `color_attachment_index`.
        ///
        /// If that attachment's store action was [`MTLStoreAction::UNKNOWN`] when the render
        /// command encoder was created, this may be called before ending encoding.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
        #[deprecated(note = "store action options have no effect on Apple Silicon")]
        #[unsafe(method(setColorStoreActionOptions:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_color_store_action_options(
            &self,
            store_action_options: MTLStoreActionOptions,
            color_attachment_index: usize,
        );

        /// Finalizes the store action options of the depth attachment.
        ///
        /// If the depth attachment's store action was [`MTLStoreAction::UNKNOWN`] when the render
        /// command encoder was created, this may be called before ending encoding.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
        #[deprecated(note = "store action options have no effect on Apple Silicon")]
        #[unsafe(method(setDepthStoreActionOptions:))]
        #[unsafe(method_family = none)]
        fn set_depth_store_action_options(
            &self,
            store_action_options: MTLStoreActionOptions,
        );

        /// Finalizes the store action options of the stencil attachment.
        ///
        /// If the stencil attachment's store action was [`MTLStoreAction::UNKNOWN`] when the
        /// render command encoder was created, this may be called before ending encoding.
        ///
        /// Availability: macOS 10.13+, iOS 11.0+; deprecated in macOS 27.0, iOS 27.0
        #[deprecated(note = "store action options have no effect on Apple Silicon")]
        #[unsafe(method(setStencilStoreActionOptions:))]
        #[unsafe(method_family = none)]
        fn set_stencil_store_action_options(
            &self,
            store_action_options: MTLStoreActionOptions,
        );
    }
);
