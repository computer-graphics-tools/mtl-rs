use objc2::{
    encode::{Encode, Encoding, RefEncode},
    extern_protocol,
    rc::Retained,
    runtime::ProtocolObject,
};
use objc2_foundation::NSObjectProtocol;

use crate::MTL4Compiler;

/// Represents the status of a compiler task.
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4compilertaskstatus?language=objc)
// NS_ENUM
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4CompilerTaskStatus(pub isize);
impl MTL4CompilerTaskStatus {
    /// No status.
    #[doc(alias = "MTL4CompilerTaskStatusNone")]
    pub const NONE: Self = Self(0);
    /// The compiler task is currently scheduled.
    #[doc(alias = "MTL4CompilerTaskStatusScheduled")]
    pub const SCHEDULED: Self = Self(1);
    /// The compiler task is currently compiling.
    #[doc(alias = "MTL4CompilerTaskStatusCompiling")]
    pub const COMPILING: Self = Self(2);
    /// The compiler task is finished.
    #[doc(alias = "MTL4CompilerTaskStatusFinished")]
    pub const FINISHED: Self = Self(3);
}

unsafe impl Encode for MTL4CompilerTaskStatus {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTL4CompilerTaskStatus {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_protocol!(
    /// A reference to an asynchronous compilation task that you initiate from a compiler instance.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4compilertask?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but it only reports the status of work running on the
    /// `Sendable` [`MTL4Compiler`] and waits for it. These bindings declare `Send + Sync`.
    pub unsafe trait MTL4CompilerTask: NSObjectProtocol + Send + Sync {
        /// The compiler instance that this asynchronous compiler task belongs to.
        #[unsafe(method(compiler))]
        #[unsafe(method_family = none)]
        fn compiler(&self) -> Retained<ProtocolObject<dyn MTL4Compiler>>;

        /// The compiler task status.
        ///
        /// The default is [`MTL4CompilerTaskStatus::NONE`].
        #[unsafe(method(status))]
        #[unsafe(method_family = none)]
        fn status(&self) -> MTL4CompilerTaskStatus;

        /// Waits synchronously for this compile task to complete by blocking the calling thread.
        #[unsafe(method(waitUntilCompleted))]
        #[unsafe(method_family = none)]
        fn wait_until_completed(&self);
    }
);
