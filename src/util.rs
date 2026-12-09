//! Shared FFI helpers: runtime symbol lookup, and reinterpreting Rust slices
//! of object references as the raw pointer arrays that Objective-C methods expect.
//!
//! The casts here rely on documented layout equivalences:
//! - `&T` has the same memory layout as `NonNull<T>` (both are non-null,
//!   properly aligned pointers).
//! - `Option<&T>` has the same memory layout as `*const T` (the `None`
//!   niche occupies the null-pointer value).

use core::{
    ffi::{CStr, c_char, c_void},
    ops::Range,
    ptr::{self, NonNull},
};
use std::path::Path;

use objc2::{
    Message,
    ffi::{
        OBJC_ASSOCIATION_RETAIN, objc_getAssociatedObject, objc_setAssociatedObject, objc_sync_enter, objc_sync_exit,
    },
    rc::Retained,
    runtime::AnyObject,
};
use objc2_foundation::{NSRange, NSURL};

use crate::{MTL4ArgumentTableDescriptor, MetalError, MetalErrorBridge};

/// Holds the object's `@synchronized` lock until dropped.
///
/// The guard is not `Send`, because the Objective-C runtime requires the unlocking thread to be
/// the one that locked.
pub struct ObjectLock<'a>(&'a AnyObject);

impl Drop for ObjectLock<'_> {
    fn drop(&mut self) {
        unsafe { objc_sync_exit(ptr::from_ref(self.0).cast_mut()) };
    }
}

/// Serializes calls into a Metal object whose methods Apple documents as not thread-safe.
///
/// Takes the per-object recursive lock that `@synchronized` uses, so unrelated objects never
/// contend and a thread that already holds it can take it again.
pub fn lock_object<T: Message + ?Sized>(object: &T) -> ObjectLock<'_> {
    let object = unsafe { &*ptr::from_ref(object).cast::<AnyObject>() };
    // `objc_sync_enter` fails only for nil, which a reference cannot be.
    unsafe { objc_sync_enter(ptr::from_ref(object).cast_mut()) };
    ObjectLock(object)
}

/// Key under which the crate's argument table constructor makes each table retain a copy of its
/// descriptor, so the binders can check indices against its slot counts. Nothing else sets it.
pub static ARGUMENT_TABLE_DESCRIPTOR_KEY: u8 = 0;

/// The descriptor copy stored under [`ARGUMENT_TABLE_DESCRIPTOR_KEY`] on `table`.
///
/// # Panics
///
/// Panics if the crate did not create `table`, so its limits are unknown.
pub fn argument_table_descriptor<T: Message + ?Sized>(table: &T) -> &MTL4ArgumentTableDescriptor {
    let descriptor = associated_object(table, &ARGUMENT_TABLE_DESCRIPTOR_KEY);
    assert!(
        !descriptor.is_null(),
        "argument table was not created by MTLDeviceExt::new_argument_table_with_descriptor, so its bind limits are unknown"
    );
    // Only the constructor sets this key, to a descriptor `table` retains until it is freed.
    unsafe { &*descriptor.cast::<MTL4ArgumentTableDescriptor>() }
}

pub fn file_url(
    path: &Path,
    operation: &str,
) -> Result<Retained<NSURL>, MetalError> {
    NSURL::from_file_path(path)
        .ok_or_else(|| MetalError::invalid_input(operation, "path cannot be represented as a file URL"))
}

unsafe extern "C" {
    fn dlsym(
        handle: *mut c_void,
        symbol: *const c_char,
    ) -> *mut c_void;
}

/// `RTLD_DEFAULT` from `<dlfcn.h>`: search every image loaded in the process.
const RTLD_DEFAULT: *mut c_void = core::ptr::without_provenance_mut(usize::MAX - 1);

/// Resolves the exported symbol `name` at runtime instead of linking it, so a binary still launches
/// on OS versions that predate the symbol. Returns `None` when the running OS does not export it.
///
/// # Safety
///
/// `T` must match the symbol: `&'static V` for `extern V const name`, or an
/// `unsafe extern "C" fn` with the C signature for a function.
pub unsafe fn weak_symbol<T: Copy>(name: &CStr) -> Option<T> {
    const { assert!(size_of::<T>() == size_of::<*mut c_void>()) };
    let address = unsafe { dlsym(RTLD_DEFAULT, name.as_ptr()) };
    (!address.is_null()).then(|| unsafe { core::mem::transmute_copy(&address) })
}

/// The object `object` retains under `key`, or null if none.
pub fn associated_object<T: Message + ?Sized>(
    object: &T,
    key: &'static u8,
) -> *const AnyObject {
    unsafe { objc_getAssociatedObject(ptr::from_ref(object).cast(), ptr::from_ref(key).cast()) }
}

/// Makes `object` retain `value` under `key` (releasing what it held there before), so an object
/// Metal stores without retaining stays alive as long as `object`.
pub fn retain_associated<V: Message>(
    object: &impl Message,
    key: &'static u8,
    value: Option<&V>,
) {
    unsafe {
        objc_setAssociatedObject(
            ptr::from_ref(object).cast::<AnyObject>().cast_mut(),
            ptr::from_ref(key).cast(),
            value.map_or(ptr::null_mut(), |value| ptr::from_ref(value).cast::<AnyObject>().cast_mut()),
            OBJC_ASSOCIATION_RETAIN,
        );
    }
}

/// Reinterprets `&[&T]` as `*mut NonNull<T>` — the layout an Objective-C
/// method expects for `id<T> _Nonnull * objects` paired with a count.
/// Combine with `slice.len()` at the call site.
pub fn ref_slice_as_ptr<T: ?Sized>(slice: &[&T]) -> *mut NonNull<T> {
    (slice.as_ptr() as *mut &T).cast()
}

/// Reinterprets `&[Option<&T>]` as `*mut *const T` — the layout an
/// Objective-C method expects for `id<T> _Nullable * objects` paired with
/// a count. Combine with `slice.len()` at the call site.
pub fn opt_ref_slice_as_ptr<T: ?Sized>(slice: &[Option<&T>]) -> *mut *const T {
    (slice.as_ptr() as *mut Option<&T>).cast()
}

/// Converts `range` to an `NSRange`, panicking unless its length matches the
/// slice passed alongside it, so Objective-C never reads past the slice.
pub fn checked_range(
    range: Range<usize>,
    expected_len: usize,
) -> NSRange {
    let range = NSRange::from(range);
    assert_eq!(range.length, expected_len, "range length must match slice length");
    range
}

#[cfg(test)]
mod tests {
    use objc2_foundation::NSErrorDomain;

    use crate::util::{checked_range, weak_symbol};

    #[test]
    fn weak_symbol_resolves_exported_metal_constants_and_rejects_unknown_names() {
        let domain = unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLCommandBufferErrorDomain") };
        assert_eq!(domain.map(|domain| domain.to_string()), Some(crate::command_buffer_error_domain()));
        assert!(unsafe { weak_symbol::<&&NSErrorDomain>(c"MTLNoSuchSymbol") }.is_none());
        assert!(crate::MTLCommonCounterSet::Timestamp.name().is_some_and(|name| !name.is_empty()));
        assert!(crate::ProcessPerformanceProfile::default_profile().is_some());
    }

    #[test]
    fn checked_range_accepts_a_matching_slice_length() {
        assert_eq!(checked_range(4..7, 3), objc2_foundation::NSRange::new(4, 3));
    }

    #[test]
    #[should_panic(expected = "range length must match slice length")]
    fn checked_range_rejects_a_mismatched_slice_length() {
        let _ = checked_range(4..7, 2);
    }
}
