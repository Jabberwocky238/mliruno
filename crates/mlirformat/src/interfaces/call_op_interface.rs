//! `CallOpInterface`

use super::*;

/// A call-like operation is one that transfers control from one sub-routine to
/// another. These operations may be traditional direct calls `call @foo`, or
/// indirect calls to other operations `call_indirect %foo`. An operation that
/// uses this interface, must *not* also provide the `CallableOpInterface`.
///
pub trait CallOpInterface<'a>: Op<'a> + ArgAndResultAttrsOpInterface<'a> {
    /// Returns the callee of this call-like operation. A `callee` is either a
    /// reference to a symbol, via SymbolRefAttr, or a reference to a defined
    /// SSA value. If the reference is an SSA value, the SSA value corresponds
    /// to a region of a lambda-like operation.
    ///
    fn get_callable_for_callee<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Callable<'a> {
        match crate::Op::prop(self, "callee") {
            Some(Attribute::SymbolRef(path)) => Callable::Symbol(path),
            _ => Callable::Value(ssa.operands(op)[0]),
        }
    }

    /// Sets the callee of this call-like operation. A `callee` is either a
    /// reference to a symbol, via SymbolRefAttr, or a reference to a defined
    /// SSA value. The type of the `callee` is expected to be the same as the
    /// return type of `getCallableForCallee`, e.g., `callee` should be
    /// SymbolRefAttr for `func.call`.
    ///
    /// mlirformat: on the struct (`&mut self`): a symbol callee set; a value callee is an
    /// operand, which the SSA holds (a pass's part)
    fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
        if let Callable::Symbol(path) = callee {
            let _ = crate::Op::set_prop(self, "callee", Some(Attribute::SymbolRef(path)));
        }
    }

    /// Returns the operands within this call that are used as arguments to the
    /// callee.
    ///
    fn get_arg_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
        self.get_arg_operands_mutable(ssa, op).into_iter().map(|(o, i)| ssa.operands(o)[i]).collect()
    }

    /// Returns the operands within this call that are used as arguments to the
    /// callee as a mutable range.
    ///
    fn get_arg_operands_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Operand> {
        // the first operand group, less its first operand (the callee) where it calls a value
        let skip = usize::from(matches!(self.get_callable_for_callee(ssa, op), Callable::Value(_)));
        ssa.group_range(op, mlircontext::Part::Operands, 0).skip(skip).map(|i| (op, i)).collect()
    }

    /// Resolve the callable operation for given callee to a
    /// CallableOpInterface, or nullptr if a valid callable was not resolved.
    /// `symbolTable` parameter allow for using a cached symbol table for symbol
    /// lookups instead of performing an O(N) scan.
    ///
    fn resolve_callable_in_table<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<OpId> {
        self.resolve_callable(ssa, op)
    }

    /// Resolve the callable operation for given callee to a
    /// CallableOpInterface, or nullptr if a valid callable was not resolved.
    ///
    fn resolve_callable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<OpId> {
        let Callable::Symbol(path) = self.get_callable_for_callee(ssa, op) else { return None };
        resolve_symbol(ssa, op, &path)
    }
}

fn unquote(s: &str) -> &str {
    s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s)
}

/// The symbol `name` among the ops of symbol table `table`'s region (by their `sym_name`)
fn find_symbol<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, table: OpId, name: &str) -> Option<OpId> {
    let region = *ssa.regions(table).first()?;
    let named = |o: OpId| crate::Registry::prop(ssa.op(o), "sym_name").as_ref().and_then(crate::str_of).is_some_and(|n| n == name);
    ssa.blocks(region).iter().flat_map(|b| ssa.block_ops(*b)).find(|o| named(*o))
}

/// The symbol `path` names from `from`: its root looked up in the symbol tables around `from`,
/// nearest first, the rest each in the one before (`SymbolTable::lookupNearestSymbolFrom`)
pub(crate) fn resolve_symbol<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, from: OpId, path: &[Str<'a>]) -> Option<OpId> {
    let (root, rest) = path.split_first()?;
    let mut at = ssa.ancestors(from).filter(|t| ssa.spec(*t).traits.set.symbol_table).find_map(|t| find_symbol(ssa, t, unquote(root)))?;
    for seg in rest {
        at = find_symbol(ssa, at, unquote(seg))?;
    }
    Some(at)
}

pub trait CallOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: CallOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait CallOpInterfaceOps<'a> {
    fn visit_call_op_interface<V: CallOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// What a call is: what it calls, its argument operands and the callable it resolves to
#[derive(Debug, Clone, PartialEq)]
pub struct CallParts<'a> {
    pub callee: Callable<'a>,
    pub args: Vec<Operand>,
    pub resolved: Option<OpId>,
}

/// `op`'s `CallOpInterface` (`None` when it is not a call)
pub fn call<'a, O: crate::Registry<'a> + CallOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<CallParts<'a>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> CallOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = CallParts<'a>;
        fn visit<T: CallOpInterface<'a>>(self, x: &T) -> CallParts<'a> {
            let (ssa, op) = (self.0, self.1);
            CallParts { callee: x.get_callable_for_callee(ssa, op), args: x.get_arg_operands_mutable(ssa, op), resolved: x.resolve_callable(ssa, op) }
        }
    }
    ssa.op(op).visit_call_op_interface(Get(ssa, op))
}
