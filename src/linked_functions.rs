use std::collections::HashMap;

use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, DefaultRetained, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSDictionary, NSObjectProtocol, NSString};

use crate::library::MTLFunction;

extern_class!(
    /// The functions to link into a pipeline state.
    ///
    /// All functions set on this object must have unique names.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllinkedfunctions?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLLinkedFunctions;
);

extern_conformance!(
    unsafe impl NSCopying for MTLLinkedFunctions {}
);

unsafe impl CopyingHelper for MTLLinkedFunctions {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLLinkedFunctions {}
);

impl MTLLinkedFunctions {
    extern_methods!(
        /// Initializes an allocated, empty set of linked functions.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an empty set of linked functions.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );

    /// The functions to AIR link.
    pub fn functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLFunction>>]>> {
        let functions: Option<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
            unsafe { msg_send![self, functions] };
        functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Sets [`functions`][Self::functions].
    pub fn set_functions(
        &self,
        functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) {
        let functions = functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setFunctions: functions.as_deref()];
        }
    }

    /// The functions compiled to binary to link.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub fn binary_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLFunction>>]>> {
        let binary_functions: Option<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
            unsafe { msg_send![self, binaryFunctions] };
        binary_functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Sets [`binary_functions`][Self::binary_functions].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub fn set_binary_functions(
        &self,
        binary_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) {
        let binary_functions = binary_functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setBinaryFunctions: binary_functions.as_deref()];
        }
    }

    /// Groups of functions, keyed by group name, matching call sites in the shader code.
    pub fn groups(&self) -> Option<HashMap<String, Box<[Retained<ProtocolObject<dyn MTLFunction>>]>>> {
        let groups: Option<Retained<NSDictionary<NSString, NSArray<ProtocolObject<dyn MTLFunction>>>>> =
            unsafe { msg_send![self, groups] };
        groups.map(|groups| {
            let (group_names, group_functions) = groups.to_vecs();
            group_names
                .into_iter()
                .map(|name| name.to_string())
                .zip(group_functions.into_iter().map(|functions| functions.to_vec().into_boxed_slice()))
                .collect()
        })
    }

    /// Sets [`groups`][Self::groups].
    pub fn set_groups(
        &self,
        groups: Option<&HashMap<&str, &[&ProtocolObject<dyn MTLFunction>]>>,
    ) {
        let groups = groups.map(|groups| {
            let group_names: Vec<Retained<NSString>> = groups.keys().map(|name| NSString::from_str(name)).collect();
            let group_name_refs: Vec<&NSString> = group_names.iter().map(|name| &**name).collect();
            let group_functions: Vec<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
                groups.values().map(|functions| NSArray::from_slice(functions)).collect();
            let group_function_refs: Vec<&NSArray<ProtocolObject<dyn MTLFunction>>> =
                group_functions.iter().map(|functions| &**functions).collect();
            NSDictionary::from_slices(&group_name_refs, &group_function_refs)
        });
        unsafe {
            let _: () = msg_send![self, setGroups: groups.as_deref()];
        }
    }

    /// The functions to AIR link without exporting them as [`MTLFunctionHandle`](crate::MTLFunctionHandle)s.
    ///
    /// Linking private functions does not require function pointer support.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn private_functions(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLFunction>>]>> {
        let private_functions: Option<Retained<NSArray<ProtocolObject<dyn MTLFunction>>>> =
            unsafe { msg_send![self, privateFunctions] };
        private_functions.map(|functions| functions.to_vec().into_boxed_slice())
    }

    /// Sets [`private_functions`][Self::private_functions].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+
    pub fn set_private_functions(
        &self,
        private_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) {
        let private_functions = private_functions.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setPrivateFunctions: private_functions.as_deref()];
        }
    }
}

impl DefaultRetained for MTLLinkedFunctions {
    #[inline]
    fn default_retained() -> Retained<Self> {
        Self::new()
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLLinkedFunctions {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
        binary_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
        groups: Option<&HashMap<&str, &[&ProtocolObject<dyn MTLFunction>]>>,
        private_functions: Option<&[&ProtocolObject<dyn MTLFunction>]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(functions) = functions {
            descriptor.set_functions(Some(functions));
        }
        if let Some(binary_functions) = binary_functions {
            descriptor.set_binary_functions(Some(binary_functions));
        }
        if let Some(groups) = groups {
            descriptor.set_groups(Some(groups));
        }
        if let Some(private_functions) = private_functions {
            descriptor.set_private_functions(Some(private_functions));
        }
        descriptor
    }
}
