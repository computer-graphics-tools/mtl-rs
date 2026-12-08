use core::{ffi::c_void, ops::Range, ptr::NonNull};

use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

use crate::{MTLDataType, util::checked_range};

extern_class!(
    /// A set of values for the function constants of a specialized function.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfunctionconstantvalues?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLFunctionConstantValues;
);

extern_conformance!(
    unsafe impl NSCopying for MTLFunctionConstantValues {}
);

unsafe impl CopyingHelper for MTLFunctionConstantValues {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLFunctionConstantValues {}
);

impl MTLFunctionConstantValues {
    extern_methods!(
        /// Deletes all constant values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);

        /// Initializes an allocated set with no constant values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a set with no constant values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );

    /// Sets the value of the function constant at `index`.
    ///
    /// # Safety
    ///
    /// The memory representation of `T` must match `data_type`.
    pub unsafe fn set_constant_value<T>(
        &self,
        value: &T,
        data_type: MTLDataType,
        index: usize,
    ) {
        let value = NonNull::from(value).cast::<c_void>();
        unsafe {
            let _: () = msg_send![self, setConstantValue: value, type: data_type, atIndex: index];
        }
    }

    /// Sets the values of the function constants at the indices in `range`, one element of `values` per index.
    ///
    /// # Panics
    ///
    /// Panics if `range.len()` differs from `values.len()`.
    ///
    /// # Safety
    ///
    /// The memory representation of `T` must match `data_type`.
    pub unsafe fn set_constant_values<T>(
        &self,
        values: &[T],
        data_type: MTLDataType,
        range: Range<usize>,
    ) {
        let range = checked_range(range, values.len());
        let values = NonNull::from(values).cast::<c_void>();
        unsafe {
            let _: () = msg_send![self, setConstantValues: values, type: data_type, withRange: range];
        }
    }

    /// Sets the value of the function constant named `name`.
    ///
    /// # Safety
    ///
    /// The memory representation of `T` must match `data_type`.
    pub unsafe fn set_constant_value_with_name<T>(
        &self,
        value: &T,
        data_type: MTLDataType,
        name: &str,
    ) {
        let value = NonNull::from(value).cast::<c_void>();
        let name = NSString::from_str(name);
        unsafe {
            let _: () = msg_send![self, setConstantValue: value, type: data_type, withName: &*name];
        }
    }
}
