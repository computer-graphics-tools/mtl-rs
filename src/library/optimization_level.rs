use objc2::{Encode, Encoding, RefEncode};

/// Optimization level for the Metal compiler.
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtllibraryoptimizationlevel?language=objc)
#[repr(i64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLLibraryOptimizationLevel {
    /// Optimizes for program performance.
    Default = 0,
    /// Like [`Default`](Self::Default), with extra optimizations to reduce code size.
    Size = 1,
}

unsafe impl Encode for MTLLibraryOptimizationLevel {
    const ENCODING: Encoding = i64::ENCODING;
}
unsafe impl RefEncode for MTLLibraryOptimizationLevel {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
