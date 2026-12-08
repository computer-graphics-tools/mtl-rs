use dispatch2::DispatchQueue;
use objc2::{
    AnyThread, extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::NSObjectProtocol;

extern_class!(
    /// A simple interface for handling the dispatching of [`MTLSharedEvent`](crate::MTLSharedEvent)
    /// notifications from Metal.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLSharedEventListener;
);

// SAFETY (Send + Sync): [Apple lists this class's conformances](https://developer.apple.com/documentation/metal/mtlsharedeventlistener):
//
// > `Sendable`
//
// This permits transferring and concurrently sharing instances of this reference type.
unsafe impl Send for MTLSharedEventListener {}
unsafe impl Sync for MTLSharedEventListener {}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLSharedEventListener {}
);

impl MTLSharedEventListener {
    extern_methods!(
        /// Initializes an allocated listener that owns a new dispatch queue.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// The dispatch queue on which the listener invokes notification blocks.
        #[unsafe(method(dispatchQueue))]
        #[unsafe(method_family = none)]
        pub fn dispatch_queue(&self) -> Retained<DispatchQueue>;

        /// A shared listener constructed with a standard serial dispatch queue.
        ///
        /// Use it for short-running notifications without QoS requirements.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(sharedListener))]
        #[unsafe(method_family = none)]
        pub fn shared() -> Retained<MTLSharedEventListener>;
    );

    /// Creates a listener that invokes notification blocks on `dispatch_queue`.
    pub fn with_dispatch_queue(dispatch_queue: &DispatchQueue) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(), initWithDispatchQueue: dispatch_queue] }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLSharedEventListener {
    extern_methods!(
        /// Creates a listener that owns a new dispatch queue.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
