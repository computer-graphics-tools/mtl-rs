use core::ops::Range;

use objc2::{
    Message,
    encode::{Encode, Encoding, RefEncode},
    extern_class, extern_conformance, extern_methods, extern_protocol, msg_send,
    rc::Retained,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSData, NSObject, NSObjectProtocol, NSRange, NSString};

/// Represents a timestamp data entry in a counter heap of type [`MTL4CounterHeapType::TIMESTAMP`].
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4timestampheapentry?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTL4TimestampHeapEntry {
    /// The GPU timestamp value.
    pub timestamp: u64,
}

unsafe impl Encode for MTL4TimestampHeapEntry {
    const ENCODING: Encoding = Encoding::Struct("?", &[<u64>::ENCODING]);
}

unsafe impl RefEncode for MTL4TimestampHeapEntry {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Defines the type of an [`MTL4CounterHeap`] and the contents of its entries.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4counterheaptype?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
// NS_ENUM
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4CounterHeapType(pub isize);
impl MTL4CounterHeapType {
    /// Specifies that [`MTL4CounterHeap`] entries contain invalid data.
    #[doc(alias = "MTL4CounterHeapTypeInvalid")]
    pub const INVALID: Self = Self(0);
    /// Specifies that [`MTL4CounterHeap`] entries contain GPU timestamp data.
    #[doc(alias = "MTL4CounterHeapTypeTimestamp")]
    pub const TIMESTAMP: Self = Self(1);
}

unsafe impl Encode for MTL4CounterHeapType {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTL4CounterHeapType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// Provides a hint to the system about the desired accuracy when writing GPU counter timestamps.
///
/// Pass these values to [`MTL4ComputeCommandEncoder::write_timestamp`](crate::MTL4ComputeCommandEncoder::write_timestamp) and
/// [`MTL4RenderCommandEncoder::write_timestamp`](crate::MTL4RenderCommandEncoder::write_timestamp) to control the desired accuracy of the counter
/// sampling operation.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4timestampgranularity?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
// NS_ENUM
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4TimestampGranularity(pub isize);
impl MTL4TimestampGranularity {
    /// A minimally-invasive timestamp which may be less precise.
    ///
    /// Using this granularity incurs the lowest overhead, at the cost of precision. For example, it may sample at
    /// command encoder boundaries.
    #[doc(alias = "MTL4TimestampGranularityRelaxed")]
    pub const RELAXED: Self = Self(0);
    /// A timestamp as precise as possible.
    ///
    /// Using this granularity may incur a performance penalty, for example, it may cause splitting of command encoders.
    #[doc(alias = "MTL4TimestampGranularityPrecise")]
    pub const PRECISE: Self = Self(1);
}

unsafe impl Encode for MTL4TimestampGranularity {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTL4TimestampGranularity {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_class!(
    /// Groups together parameters for configuring a counter heap object at creation time.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4counterheapdescriptor?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4CounterHeapDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4CounterHeapDescriptor {}
);

unsafe impl CopyingHelper for MTL4CounterHeapDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4CounterHeapDescriptor {}
);

impl MTL4CounterHeapDescriptor {
    extern_methods!(
        /// Creates a counter heap descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;

        /// The type of data that the heap contains.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        pub fn r#type(&self) -> MTL4CounterHeapType;

        /// Sets the [`type`][Self::r#type].
        #[unsafe(method(setType:))]
        #[unsafe(method_family = none)]
        pub fn set_type(
            &self,
            r#type: MTL4CounterHeapType,
        );

        /// The number of entries in the heap.
        ///
        /// Each entry represents one item in the heap. The size of the individual entries depends on the heap type.
        #[unsafe(method(count))]
        #[unsafe(method_family = none)]
        pub fn count(&self) -> usize;

        /// Sets the [`count`][Self::count].
        #[unsafe(method(setCount:))]
        #[unsafe(method_family = none)]
        pub fn set_count(
            &self,
            count: usize,
        );
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4CounterHeapDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        r#type: Option<MTL4CounterHeapType>,
        count: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(r#type) = r#type {
            descriptor.set_type(r#type);
        }
        if let Some(count) = count {
            descriptor.set_count(count);
        }
        descriptor
    }
}

extern_protocol!(
    /// Represents an opaque, driver-controlled section of memory that can store GPU counter data.
    ///
    /// The data instances that this type stores correspond to the [`MTL4CounterHeapType`] heap type that you assign at creation time.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4counterheap?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4counterheap):
    ///
    /// > `protocol MTL4CounterHeap : NSObjectProtocol`
    ///
    /// Apple does not declare this protocol `Sendable`. These bindings declare
    /// `Send + Sync` so counter heaps can be moved and shared between threads.
    pub unsafe trait MTL4CounterHeap: NSObjectProtocol + Send + Sync {
        /// Queries the number of entries in the heap.
        #[unsafe(method(count))]
        #[unsafe(method_family = none)]
        fn count(&self) -> usize;

        /// Queries the type of the heap.
        #[unsafe(method(type))]
        #[unsafe(method_family = none)]
        fn r#type(&self) -> MTL4CounterHeapType;
    }
);

/// Rust-native wrappers for [`MTL4CounterHeap`] methods that use Foundation types.
pub trait MTL4CounterHeapExt: MTL4CounterHeap + Message {
    /// An optional label for later inspection or visualization.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }

    /// Sets the [`label`][Self::label].
    fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }

    /// Resolves heap data on the CPU timeline.
    ///
    /// Returns the tightly packed resolved counter values of the heap entries in `range`, or `None` if
    /// Metal returns no data.
    ///
    /// Your app needs to ensure the GPU work has completed in order to retrieve the data correctly. You
    /// can alternatively resolve the heap data in the GPU timeline with
    /// [`MTL4CommandBufferExt::resolve_counter_heap`](crate::MTL4CommandBufferExt::resolve_counter_heap).
    ///
    /// When resolving counters in the CPU timeline, signaling an [`MTLSharedEvent`](crate::MTLSharedEvent) after any workloads
    /// write counters (and waiting on that signal on the CPU) is sufficient to ensure synchronization.
    fn resolve_counter_range(
        &self,
        range: Range<usize>,
    ) -> Option<Box<[u8]>> {
        let ns_range = NSRange::from(range);
        let data: Option<Retained<NSData>> = unsafe { msg_send![self, resolveCounterRange: ns_range] };
        data.map(|data| data.to_vec().into_boxed_slice())
    }

    /// Invalidates the entries of this counter heap in `range`.
    ///
    /// The effect of this call is immediate on the CPU timeline. You are responsible for ensuring that
    /// this counter heap is not currently in use on the GPU.
    ///
    /// Invalidated entries produce 0 when resolved.
    fn invalidate_counter_range(
        &self,
        range: Range<usize>,
    ) {
        let ns_range = NSRange::from(range);
        unsafe { msg_send![self, invalidateCounterRange: ns_range] }
    }
}

impl<T: MTL4CounterHeap + Message> MTL4CounterHeapExt for T {}
