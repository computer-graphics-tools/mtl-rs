use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

use crate::{MTLCompareFunction, MTLStencilDescriptor};

extern_class!(
    /// The depth and stencil test configuration used to create an [`MTLDepthStencilState`](crate::MTLDepthStencilState).
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldepthstencildescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLDepthStencilDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLDepthStencilDescriptor {}
);

unsafe impl CopyingHelper for MTLDepthStencilDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLDepthStencilDescriptor {}
);

impl MTLDepthStencilDescriptor {
    extern_methods!(
        /// The depth comparison function.
        ///
        /// Defaults to [`MTLCompareFunction::ALWAYS`], which effectively skips the depth test.
        #[unsafe(method(depthCompareFunction))]
        #[unsafe(method_family = none)]
        pub fn depth_compare_function(&self) -> MTLCompareFunction;

        /// Setter for [`depth_compare_function`][Self::depth_compare_function].
        #[unsafe(method(setDepthCompareFunction:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_compare_function(
            &self,
            value: MTLCompareFunction,
        );

        /// Whether depth writes are performed. Defaults to `false`.
        #[unsafe(method(isDepthWriteEnabled))]
        #[unsafe(method_family = none)]
        pub fn is_depth_write_enabled(&self) -> bool;

        /// Setter for [`is_depth_write_enabled`][Self::is_depth_write_enabled].
        #[unsafe(method(setDepthWriteEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_depth_write_enabled(
            &self,
            value: bool,
        );

        /// The stencil state for front-facing primitives.
        ///
        /// Front and back can track the same state by assigning the same [`MTLStencilDescriptor`] to both.
        #[unsafe(method(frontFaceStencil))]
        #[unsafe(method_family = none)]
        pub fn front_face_stencil(&self) -> Retained<MTLStencilDescriptor>;

        /// Setter for [`front_face_stencil`][Self::front_face_stencil].
        ///
        /// The descriptor is copied; `None` resets it to default values.
        #[unsafe(method(setFrontFaceStencil:))]
        #[unsafe(method_family = none)]
        pub fn set_front_face_stencil(
            &self,
            value: Option<&MTLStencilDescriptor>,
        );

        /// The stencil state for back-facing primitives.
        ///
        /// Front and back can track the same state by assigning the same [`MTLStencilDescriptor`] to both.
        #[unsafe(method(backFaceStencil))]
        #[unsafe(method_family = none)]
        pub fn back_face_stencil(&self) -> Retained<MTLStencilDescriptor>;

        /// Setter for [`back_face_stencil`][Self::back_face_stencil].
        ///
        /// The descriptor is copied; `None` resets it to default values.
        #[unsafe(method(setBackFaceStencil:))]
        #[unsafe(method_family = none)]
        pub fn set_back_face_stencil(
            &self,
            value: Option<&MTLStencilDescriptor>,
        );
    );

    /// A string to help identify the created object.
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|s| s.to_string())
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
impl MTLDepthStencilDescriptor {
    extern_methods!(
        /// Initializes a newly allocated depth and stencil descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a depth and stencil descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
