use objc2::{extern_class, extern_conformance, extern_methods, msg_send, rc::Retained, runtime::NSObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::MTLDataType;

macro_rules! impl_attribute {
    ($attribute:ident $(, $(#[$attribute_type_doc:meta])*)?) => {
        extern_conformance!(
            unsafe impl NSObjectProtocol for $attribute {}
        );

        impl $attribute {
            extern_methods!(
                /// The attribute's index.
                #[unsafe(method(attributeIndex))]
                #[unsafe(method_family = none)]
                pub fn attribute_index(&self) -> usize;

                /// The attribute's data type.
                $($(#[$attribute_type_doc])*)?
                #[unsafe(method(attributeType))]
                #[unsafe(method_family = none)]
                pub fn attribute_type(&self) -> MTLDataType;

                /// Whether the function uses the attribute.
                #[unsafe(method(isActive))]
                #[unsafe(method_family = none)]
                pub fn is_active(&self) -> bool;

                /// Whether the attribute holds per-patch data.
                ///
                /// Availability: macOS 10.12+, iOS 10.0+
                #[unsafe(method(isPatchData))]
                #[unsafe(method_family = none)]
                pub fn is_patch_data(&self) -> bool;

                /// Whether the attribute holds per-patch-control-point data.
                ///
                /// Availability: macOS 10.12+, iOS 10.0+
                #[unsafe(method(isPatchControlPointData))]
                #[unsafe(method_family = none)]
                pub fn is_patch_control_point_data(&self) -> bool;
            );

            /// The attribute's name.
            pub fn name(&self) -> String {
                let name: Retained<NSString> = unsafe { msg_send![self, name] };
                name.to_string()
            }
        }
    };
}

extern_class!(
    /// Reflection information for a vertex function's input attribute.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexattribute?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLVertexAttribute;
);

unsafe impl Send for MTLVertexAttribute {}
unsafe impl Sync for MTLVertexAttribute {}

impl_attribute!(MTLVertexAttribute, #[doc = ""] #[doc = "Availability: macOS 10.11+, iOS 8.3+"]);

extern_class!(
    /// Reflection information for a function's stage-input attribute.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlattribute?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this class `Sendable`, but its interface is read-only, so these
    /// bindings implement `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAttribute;
);

unsafe impl Send for MTLAttribute {}
unsafe impl Sync for MTLAttribute {}

impl_attribute!(MTLAttribute);
