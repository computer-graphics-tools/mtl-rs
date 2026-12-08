use objc2::{extern_protocol, runtime::ProtocolObject};

use crate::*;

extern_protocol!(
    /// Encodes commands for dispatching machine learning networks on Apple silicon.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4machinelearningcommandencoder?language=objc)
    pub unsafe trait MTL4MachineLearningCommandEncoder: MTL4CommandEncoder {
        /// Configures the encoder with a machine learning pipeline state that applies to all subsequent machine
        /// learning commands.
        #[unsafe(method(setPipelineState:))]
        #[unsafe(method_family = none)]
        fn set_pipeline_state(
            &self,
            pipeline_state: &ProtocolObject<dyn MTL4MachineLearningPipelineState>,
        );

        /// Sets the argument table for the machine learning stage, or clears it with `None`.
        ///
        /// The argument table provides inputs to all subsequent machine learning dispatches.
        #[unsafe(method(setArgumentTable:))]
        #[unsafe(method_family = none)]
        fn set_argument_table(
            &self,
            argument_table: Option<&ProtocolObject<dyn MTL4ArgumentTable>>,
        );

        /// Dispatches a machine learning network using the current pipeline state and argument table.
        ///
        /// Metal allocates intermediate tensors from `heap`. Query the minimum heap size with
        /// [`MTL4MachineLearningPipelineState::intermediates_heap_size`].
        #[unsafe(method(dispatchNetworkWithIntermediatesHeap:))]
        #[unsafe(method_family = none)]
        fn dispatch_network(
            &self,
            heap: &ProtocolObject<dyn MTLHeap>,
        );
    }
);
