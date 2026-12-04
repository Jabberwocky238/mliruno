//! `CallOpInterface`

use super::*;

/// A call-like operation is one that transfers control from one sub-routine to
/// another. These operations may be traditional direct calls `call @foo`, or
/// indirect calls to other operations `call_indirect %foo`. An operation that
/// uses this interface, must *not* also provide the `CallableOpInterface`.
///
pub trait CallOpInterface<'a, C: Context>: OpInterface<'a> + ArgAndResultAttrsOpInterface<'a, C> {
    /// Returns the callee of this call-like operation. A `callee` is either a
    /// reference to a symbol, via SymbolRefAttr, or a reference to a defined
    /// SSA value. If the reference is an SSA value, the SSA value corresponds
    /// to a region of a lambda-like operation.
    ///
    fn get_callable_for_callee(&self, cx: &C::Ir<'a>, op: OpId) -> Callable<'a>;

    /// Sets the callee of this call-like operation. A `callee` is either a
    /// reference to a symbol, via SymbolRefAttr, or a reference to a defined
    /// SSA value. The type of the `callee` is expected to be the same as the
    /// return type of `getCallableForCallee`, e.g., `callee` should be
    /// SymbolRefAttr for `func.call`.
    ///
    fn set_callee_from_callable(&mut self, callee: Callable<'a>);

    /// Returns the operands within this call that are used as arguments to the
    /// callee.
    ///
    fn get_arg_operands(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Returns the operands within this call that are used as arguments to the
    /// callee as a mutable range.
    ///
    fn get_arg_operands_mutable(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;

    /// Resolve the callable operation for given callee to a
    /// CallableOpInterface, or nullptr if a valid callable was not resolved.
    /// `symbolTable` parameter allow for using a cached symbol table for symbol
    /// lookups instead of performing an O(N) scan.
    ///
    fn resolve_callable_in_table(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;

    /// Resolve the callable operation for given callee to a
    /// CallableOpInterface, or nullptr if a valid callable was not resolved.
    ///
    fn resolve_callable(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn CallOpInterface<'static, C> {
    type Dyn<'a> = dyn CallOpInterface<'a, C> + 'a;
}
