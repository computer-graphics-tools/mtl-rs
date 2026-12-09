use objc2::{
    ClassType, extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

use crate::{MTLRasterizationRateLayerArray, MTLRasterizationRateLayerDescriptor, MTLSize, util::ref_slice_as_ptr};

extern_class!(
    /// Describes a rasterization rate map containing any number of layer descriptors.
    ///
    /// A device compiles this descriptor into an [`MTLRasterizationRateMap`](crate::MTLRasterizationRateMap).
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrasterizationratemapdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRasterizationRateMapDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLRasterizationRateMapDescriptor {}
);

unsafe impl CopyingHelper for MTLRasterizationRateMapDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRasterizationRateMapDescriptor {}
);

impl MTLRasterizationRateMapDescriptor {
    extern_methods!(
        /// Creates a descriptor without layers for a region of `screen_size` screen space pixels.
        ///
        /// The depth component of `screen_size` is ignored.
        #[unsafe(method(rasterizationRateMapDescriptorWithScreenSize:))]
        #[unsafe(method_family = none)]
        pub fn with_screen_size(screen_size: MTLSize) -> Retained<Self>;

        /// Creates a descriptor with a single layer for a region of `screen_size` screen space pixels.
        ///
        /// The depth component of `screen_size` is ignored.
        #[unsafe(method(rasterizationRateMapDescriptorWithScreenSize:layer:))]
        #[unsafe(method_family = none)]
        pub fn with_layer(
            screen_size: MTLSize,
            layer: &MTLRasterizationRateLayerDescriptor,
        ) -> Retained<Self>;

        /// Returns the layer descriptor for `layer_index`, or `None` if no layer has been set for this index.
        ///
        /// Identical to [`MTLRasterizationRateLayerArray::get`] on [`layers`](Self::layers).
        #[unsafe(method(layerAtIndex:))]
        #[unsafe(method_family = none)]
        pub fn layer(
            &self,
            layer_index: usize,
        ) -> Option<Retained<MTLRasterizationRateLayerDescriptor>>;

        /// The modifiable array of layers stored in the descriptor.
        #[unsafe(method(layers))]
        #[unsafe(method_family = none)]
        pub fn layers(&self) -> Retained<MTLRasterizationRateLayerArray>;

        /// The dimensions, in screen space pixels, of the region where variable rasterization is applied.
        ///
        /// The region always has its origin at `[0, 0]`; the depth component is ignored.
        #[unsafe(method(screenSize))]
        #[unsafe(method_family = none)]
        pub fn screen_size(&self) -> MTLSize;

        /// Setter for [`screen_size`][Self::screen_size].
        #[unsafe(method(setScreenSize:))]
        #[unsafe(method_family = none)]
        pub fn set_screen_size(
            &self,
            screen_size: MTLSize,
        );

        /// The number of consecutive non-`None` layers stored in the descriptor, starting at index 0.
        #[unsafe(method(layerCount))]
        #[unsafe(method_family = none)]
        pub fn layer_count(&self) -> usize;
    );

    /// Sets the layer descriptor for `layer_index`, overwriting any previous layer; `None` removes it.
    ///
    /// Identical to [`MTLRasterizationRateLayerArray::set`] on [`layers`](Self::layers).
    pub fn set_layer(
        &self,
        layer_index: usize,
        layer: Option<&MTLRasterizationRateLayerDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLayer: layer, atIndex: layer_index];
        }
    }

    /// Creates a descriptor containing `layers` for a region of `screen_size` screen space pixels.
    ///
    /// The depth component of `screen_size` is ignored.
    pub fn with_layers(
        screen_size: MTLSize,
        layers: &[&MTLRasterizationRateLayerDescriptor],
    ) -> Retained<Self> {
        unsafe {
            msg_send![
                Self::class(),
                rasterizationRateMapDescriptorWithScreenSize: screen_size,
                layerCount: layers.len(),
                layers: ref_slice_as_ptr(layers),
            ]
        }
    }

    /// A string to help identify this object. Defaults to `None`.
    pub fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|s| s.to_string())
    }

    /// Setter for [`label`][Self::label].
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLRasterizationRateMapDescriptor {
    extern_methods!(
        /// Initializes a newly allocated rate map descriptor without layers.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a rate map descriptor without layers.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLRasterizationRateMapDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        screen_size: Option<MTLSize>,
        label: Option<&str>,
        layers: Option<&[&MTLRasterizationRateLayerDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(screen_size) = screen_size {
            descriptor.set_screen_size(screen_size);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(layers) = layers {
            for (layer_index, layer) in layers.iter().enumerate() {
                descriptor.set_layer(layer_index, Some(layer));
            }
        }
        descriptor
    }
}
