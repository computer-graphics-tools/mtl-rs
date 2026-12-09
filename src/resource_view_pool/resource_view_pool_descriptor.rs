use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

extern_class!(
    /// Provides parameters for creating a resource view pool.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourceviewpooldescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLResourceViewPoolDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLResourceViewPoolDescriptor {}
);

unsafe impl CopyingHelper for MTLResourceViewPoolDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLResourceViewPoolDescriptor {}
);

impl MTLResourceViewPoolDescriptor {
    extern_methods!(
        /// Configures the number of resource views with which Metal creates the resource view pool.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(resourceViewCount))]
        #[unsafe(method_family = none)]
        pub fn resource_view_count(&self) -> usize;

        /// Setter for [`resource_view_count`](Self::resource_view_count).
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setResourceViewCount:))]
        #[unsafe(method_family = none)]
        pub fn set_resource_view_count(
            &self,
            resource_view_count: usize,
        );
    );

    /// An optional label for the resource view pool, for debugging purposes.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Setter for [`label`](Self::label); `None` clears it.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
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
impl MTLResourceViewPoolDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLResourceViewPoolDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        resource_view_count: Option<usize>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(resource_view_count) = resource_view_count {
            descriptor.set_resource_view_count(resource_view_count);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        descriptor
    }
}
