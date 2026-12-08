use core::ptr;

use objc2::{
    Message, extern_protocol, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_foundation::{NSFastEnumerationState, NSObjectProtocol};

use crate::MTLFunctionLog;

extern_protocol!(
    /// A container of the function logs a command buffer generated during execution.
    ///
    /// Read it from [`MTLCommandBuffer::logs`](crate::MTLCommandBuffer::logs) and access the logs
    /// through [`MTLLogContainerExt::logs`].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its interface is read-only, so these
    /// bindings declare `Send + Sync`.
    pub unsafe trait MTLLogContainer: NSObjectProtocol + Send + Sync {}
);

/// Rust-native access to the logs in an [`MTLLogContainer`].
pub trait MTLLogContainerExt: MTLLogContainer + Message {
    /// Returns the function logs in the container.
    ///
    /// # Panics
    ///
    /// Panics if Metal's enumeration of the container yields a null log.
    fn logs(&self) -> Box<[Retained<ProtocolObject<dyn MTLFunctionLog>>]>
    where
        Self: Sized,
    {
        let mut state = NSFastEnumerationState {
            state: 0,
            itemsPtr: ptr::null_mut(),
            mutationsPtr: ptr::null_mut(),
            extra: [0; 5],
        };
        let mut buffer = [ptr::null_mut::<AnyObject>(); 16];
        let mut logs = Vec::new();
        loop {
            let state_ptr: *mut NSFastEnumerationState = &mut state;
            let count: usize = unsafe {
                msg_send![self, countByEnumeratingWithState: state_ptr, objects: buffer.as_mut_ptr(), count: buffer.len()]
            };
            if count == 0 {
                return logs.into_boxed_slice();
            }
            for item_idx in 0..count {
                let item = unsafe { *state.itemsPtr.add(item_idx) };
                let log = unsafe { Retained::retain(item.cast::<ProtocolObject<dyn MTLFunctionLog>>()) }
                    .expect("MTLLogContainer enumerated a nil log");
                logs.push(log);
            }
        }
    }
}

impl<T: MTLLogContainer + Message> MTLLogContainerExt for T {}
