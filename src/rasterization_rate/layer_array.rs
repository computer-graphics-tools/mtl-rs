use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::NSObjectProtocol;

use crate::MTLRasterizationRateLayerDescriptor;

extern_class!(
    /// A mutable array of rasterization rate layer descriptors.
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrasterizationratelayerarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRasterizationRateLayerArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRasterizationRateLayerArray {}
);

impl MTLRasterizationRateLayerArray {
    /// Returns the layer descriptor for `layer_index`, or `None` if no layer has been set for this index.
    ///
    /// Use [`set`](Self::set) to set the layer.
    pub fn get(
        &self,
        layer_index: usize,
    ) -> Option<Retained<MTLRasterizationRateLayerDescriptor>> {
        unsafe { msg_send![self, objectAtIndexedSubscript: layer_index] }
    }

    /// Sets `layer` as the layer descriptor for `layer_index`.
    ///
    /// The previous layer at this index is overwritten; `None` removes it.
    pub fn set(
        &self,
        layer_index: usize,
        layer: Option<&MTLRasterizationRateLayerDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: layer, atIndexedSubscript: layer_index];
        }
    }
}
