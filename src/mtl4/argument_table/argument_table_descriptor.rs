use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol, NSString};

extern_class!(
    /// Groups parameters for the creation of a Metal argument table.
    ///
    /// Argument tables provide resource bindings to your Metal pipeline states.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4argumenttabledescriptor?language=objc)
    ///
    /// # Thread safety
    ///
    /// This mutable descriptor has no documented `Sendable` conformance, so these
    /// bindings do not implement `Send` or `Sync`.
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4ArgumentTableDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4ArgumentTableDescriptor {}
);

unsafe impl CopyingHelper for MTL4ArgumentTableDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4ArgumentTableDescriptor {}
);

impl MTL4ArgumentTableDescriptor {
    extern_methods!(
        /// The number of buffer binding slots for the argument table.
        ///
        /// The maximum value is 31.
        #[unsafe(method(maxBufferBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_buffer_bind_count(&self) -> usize;

        /// Sets [`max_buffer_bind_count`](Self::max_buffer_bind_count).
        #[unsafe(method(setMaxBufferBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_buffer_bind_count(
            &self,
            max_buffer_bind_count: usize,
        );

        /// The number of texture binding slots for the argument table.
        ///
        /// The maximum value is 128.
        #[unsafe(method(maxTextureBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_texture_bind_count(&self) -> usize;

        /// Sets [`max_texture_bind_count`](Self::max_texture_bind_count).
        #[unsafe(method(setMaxTextureBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_texture_bind_count(
            &self,
            max_texture_bind_count: usize,
        );

        /// The number of sampler state binding slots for the argument table.
        ///
        /// The maximum value is 16.
        #[unsafe(method(maxSamplerStateBindCount))]
        #[unsafe(method_family = none)]
        pub fn max_sampler_state_bind_count(&self) -> usize;

        /// Sets [`max_sampler_state_bind_count`](Self::max_sampler_state_bind_count).
        #[unsafe(method(setMaxSamplerStateBindCount:))]
        #[unsafe(method_family = none)]
        pub fn set_max_sampler_state_bind_count(
            &self,
            max_sampler_state_bind_count: usize,
        );

        /// Whether Metal initializes the bindings to null values when it creates the argument table.
        ///
        /// The default value is `false`.
        #[unsafe(method(initializeBindings))]
        #[unsafe(method_family = none)]
        pub fn initialize_bindings(&self) -> bool;

        /// Sets [`initialize_bindings`](Self::initialize_bindings).
        #[unsafe(method(setInitializeBindings:))]
        #[unsafe(method_family = none)]
        pub fn set_initialize_bindings(
            &self,
            initialize_bindings: bool,
        );

        /// Whether Metal reserves memory for attribute strides in the argument table.
        ///
        /// Set this to `true` if you intend to bind vertex array buffers with dynamic attribute strides through
        /// [`MTL4ArgumentTableExt::set_address_with_attribute_stride`](crate::MTL4ArgumentTableExt::set_address_with_attribute_stride). The default value is `false`.
        #[unsafe(method(supportAttributeStrides))]
        #[unsafe(method_family = none)]
        pub fn support_attribute_strides(&self) -> bool;

        /// Sets [`support_attribute_strides`](Self::support_attribute_strides).
        #[unsafe(method(setSupportAttributeStrides:))]
        #[unsafe(method_family = none)]
        pub fn set_support_attribute_strides(
            &self,
            support_attribute_strides: bool,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4ArgumentTableDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

impl MTL4ArgumentTableDescriptor {
    /// The optional label of the argument table, for debugging purposes.
    pub fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    /// Sets [`label`](Self::label); `None` clears it.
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
impl MTL4ArgumentTableDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        max_buffer_bind_count: Option<usize>,
        max_texture_bind_count: Option<usize>,
        max_sampler_state_bind_count: Option<usize>,
        initialize_bindings: Option<bool>,
        support_attribute_strides: Option<bool>,
        label: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(max_buffer_bind_count) = max_buffer_bind_count {
            descriptor.set_max_buffer_bind_count(max_buffer_bind_count);
        }
        if let Some(max_texture_bind_count) = max_texture_bind_count {
            descriptor.set_max_texture_bind_count(max_texture_bind_count);
        }
        if let Some(max_sampler_state_bind_count) = max_sampler_state_bind_count {
            descriptor.set_max_sampler_state_bind_count(max_sampler_state_bind_count);
        }
        if let Some(initialize_bindings) = initialize_bindings {
            descriptor.set_initialize_bindings(initialize_bindings);
        }
        if let Some(support_attribute_strides) = support_attribute_strides {
            descriptor.set_support_attribute_strides(support_attribute_strides);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        descriptor
    }
}
