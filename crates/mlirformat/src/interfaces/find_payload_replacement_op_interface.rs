//! `FindPayloadReplacementOpInterface`

use super::*;

/// This interface is queried by the `TrackingListener` and can be implemented
/// by payload ops to indicate that the lookup should be continue with its
/// operands when looking for payload op replacements.
///
/// Example: Consider the case where a tracked "test.foo" payload op is replaced
/// with a new "test.foo" op, but wrapped in a "tensor.reshape" op. In that
/// case, the mapping of the original "test.foo" op should be updated with the
/// new "test.foo" op. A "tensor.reshape" is a metadata-only op that should be
/// skipped when inspecting the replacement values of the original "test.foo"
/// op. More details can be found at `TrackingListener` documentation.
///
/// Note: Ops that implement `CastOpInterface` do not need to implement this
/// interface. Such ops are skipped by default. This interface should be
/// implemented by cast-like/metadata-only ops that cannot implement
/// `CastOpInterface`.
///
pub trait FindPayloadReplacementOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the operands at which the lookup for replacement payload ops
    /// should continue.
    ///
    fn get_next_operands(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;
}

impl<C: Context> Interface for dyn FindPayloadReplacementOpInterface<'static, C> {
    type Dyn<'a> = dyn FindPayloadReplacementOpInterface<'a, C> + 'a;
}
