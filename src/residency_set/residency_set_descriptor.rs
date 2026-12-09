use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

extern_class!(
    /// Specifies the parameters for [`MTLResidencySet`](crate::MTLResidencySet) creation.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresidencysetdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLResidencySetDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLResidencySetDescriptor {}
);

unsafe impl CopyingHelper for MTLResidencySetDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLResidencySetDescriptor {}
);

impl MTLResidencySetDescriptor {
    extern_methods!(
        /// If non-zero, defines the number of allocations for which to initialize the internal arrays.
        ///
        /// Defaults to zero.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(initialCapacity))]
        #[unsafe(method_family = none)]
        pub fn initial_capacity(&self) -> usize;

        /// Setter for [`initial_capacity`](Self::initial_capacity).
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setInitialCapacity:))]
        #[unsafe(method_family = none)]
        pub fn set_initial_capacity(
            &self,
            initial_capacity: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLResidencySetDescriptor {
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

impl MTLResidencySetDescriptor {
    /// An optional label for the residency set.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|s| s.to_string())
    }

    /// Setter for [`label`](Self::label); `None` clears it.
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLResidencySetDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        initial_capacity: Option<usize>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(initial_capacity) = initial_capacity {
            descriptor.set_initial_capacity(initial_capacity);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        descriptor
    }
}
