use core::{ffi::c_void, ops::Range, ptr};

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
    pub fn set_constant_value<T: FunctionConstantValue>(
        &self,
        value: &T,
        index: usize,
    ) {
        unsafe {
            let _: () = msg_send![self, setConstantValue: ptr::from_ref(value).cast::<c_void>(), type: T::DATA_TYPE, atIndex: index];
        }
    }

    /// Sets the values of the function constants at the indices in `range`, one element of `values` per index.
    ///
    /// # Panics
    ///
    /// Panics if `range.len()` differs from `values.len()`.
    pub fn set_constant_values<T: FunctionConstantValue>(
        &self,
        values: &[T],
        range: Range<usize>,
    ) {
        let range = checked_range(range, values.len());
        unsafe {
            let _: () = msg_send![self, setConstantValues: values.as_ptr().cast::<c_void>(), type: T::DATA_TYPE, withRange: range];
        }
    }

    /// Sets the value of the function constant named `name`.
    pub fn set_constant_value_with_name<T: FunctionConstantValue>(
        &self,
        value: &T,
        name: &str,
    ) {
        let name = NSString::from_str(name);
        unsafe {
            let _: () = msg_send![self, setConstantValue: ptr::from_ref(value).cast::<c_void>(), type: T::DATA_TYPE, withName: &*name];
        }
    }
}

mod sealed {
    pub trait Sealed {}
}

/// A Rust scalar type whose memory layout is exactly that of a Metal function constant type.
///
/// Implemented for `bool`, `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64` and `f32`. Vector
/// constants are not covered, because Rust arrays lack the alignment of Metal vector types.
pub trait FunctionConstantValue: sealed::Sealed {
    /// The Metal type of the constant.
    const DATA_TYPE: MTLDataType;
}

macro_rules! function_constants {
    ($($rust:ty => $metal:ident),* $(,)?) => {$(
        impl sealed::Sealed for $rust {}
        impl FunctionConstantValue for $rust {
            const DATA_TYPE: MTLDataType = MTLDataType::$metal;
        }
    )*};
}

function_constants!(
    bool => BOOL,
    i8 => CHAR,
    u8 => UCHAR,
    i16 => SHORT,
    u16 => USHORT,
    i32 => INT,
    u32 => UINT,
    i64 => LONG,
    u64 => ULONG,
    f32 => FLOAT,
);
