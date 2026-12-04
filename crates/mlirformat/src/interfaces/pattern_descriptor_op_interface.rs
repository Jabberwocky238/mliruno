//! `PatternDescriptorOpInterface`

use super::*;

/// This interface should be implemented by ops that select rewrite patterns of
/// a `transform.apply_patterns` op. It provides a method to populate a rewrite
/// pattern set with patterns.
///
/// Note: Conversion patterns are rewrite patterns in MLIR, but they should not
/// be populated with `PatternDescriptorOpInterface` because they cannot be
/// used in a greedy pattern rewrite.
///
pub trait PatternDescriptorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Populate rewrite patterns into the given pattern set.
    ///
    fn populate_patterns(&self, cx: &C::Ir<'a>, op: OpId, patterns: &mut C::Patterns);

    /// Populate rewrite patterns into the given pattern set taking into account
    /// the transform state.
    ///
    fn populate_patterns_with_state(&self, cx: &C::Ir<'a>, op: OpId, patterns: &mut C::Patterns, state: &mut TransformState<'a>);
}

impl<C: Context> Interface for dyn PatternDescriptorOpInterface<'static, C> {
    type Dyn<'a> = dyn PatternDescriptorOpInterface<'a, C> + 'a;
}
