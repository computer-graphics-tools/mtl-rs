use objc2::{extern_class, extern_conformance, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::{NSNumber, NSObjectProtocol};

extern_class!(
    /// A helper object for bounds-checked access to the quality samples of a rasterization rate layer.
    ///
    /// Availability: macOS 10.15.4+, Mac Catalyst 13.4+, iOS 13.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlrasterizationratesamplearray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLRasterizationRateSampleArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLRasterizationRateSampleArray {}
);

impl MTLRasterizationRateSampleArray {
    /// Retrieves the sample value at `index`, or `0.0` if the index is out of range.
    pub fn get(
        &self,
        index: usize,
    ) -> f32 {
        let value: Retained<NSNumber> = unsafe { msg_send![self, objectAtIndexedSubscript: index] };
        value.as_f32()
    }

    /// Stores `value` as the sample at `index`.
    pub fn set(
        &self,
        index: usize,
        value: f32,
    ) {
        let value = NSNumber::new_f32(value);
        unsafe {
            let _: () = msg_send![self, setObject: &*value, atIndexedSubscript: index];
        }
    }
}
