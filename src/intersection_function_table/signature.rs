use objc2::{Encode, Encoding, RefEncode};

/// Signature defining what data is provided to an intersection function.
///
/// The signature must match across the shading language declaration of the intersection function table,
/// intersection functions in the table, and the intersector using the table.
///
/// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlintersectionfunctionsignature?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLIntersectionFunctionSignature(pub u64);

bitflags::bitflags! {
    impl MTLIntersectionFunctionSignature: u64 {
        /// No signature.
        const None = 0;

        /// The intersection functions can read the built-in `instance_id` as described in the Metal Shading
        /// Language Guide.
        const Instancing = 1<<0;

        /// The triangle intersection functions can read the built-in `barycentric_coord` and `front_facing` as
        /// described in the Metal Shading Language Guide.
        const TriangleData = 1<<1;

        /// The intersection functions can query `world_space_origin` and `world_space_direction` as described
        /// in the Metal Shading Language Guide.
        const WorldSpaceData = 1<<2;

        /// The intersection functions may be called from intersectors using the `instance_motion` intersection
        /// tag as described in the Metal Shading Language Guide.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        const InstanceMotion = 1<<3;

        /// The intersection functions can query `time`, `motion_start_time`, `motion_end_time` and
        /// `key_frame_count` as described in the Metal Shading Language Guide.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        const PrimitiveMotion = 1<<4;

        /// The intersection functions may be called from intersectors using the `extended_limits` intersection
        /// tag as described in the Metal Shading Language Guide.
        ///
        /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
        const ExtendedLimits = 1<<5;

        /// The intersection functions may be called from intersectors using the `max_levels` intersection tag
        /// as described in the Metal Shading Language Guide.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        const MaxLevels = 1<<6;

        /// The curve intersection functions can read the built-in `curve_parameter` as described in the Metal
        /// Shading Language Guide.
        ///
        /// Availability: macOS 14.0+, iOS 17.0+
        const CurveData = 1<<7;

        /// The intersection function will be used with intersection function buffers.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        const IntersectionFunctionBuffer = 1<<8;

        /// The intersection function uses the intersection function buffer `user_data` pointer.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        const UserData = 1<<9;
    }
}

unsafe impl Encode for MTLIntersectionFunctionSignature {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLIntersectionFunctionSignature {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
