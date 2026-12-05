//! `CallableOpInterface`

use super::*;

/// A callable operation is one who represents a potential sub-routine, and may
/// be a target for a call-like operation (those providing the CallOpInterface
/// above). These operations may be traditional functional operation
/// `func @foo(...)`, as well as function producing operations
/// `%foo = dialect.create_function(...)`. These operations may only contain a
/// single region, or subroutine.
///
pub trait CallableOpInterface<'a>: Op<'a> + ArgAndResultAttrsOpInterface<'a> {
    /// Returns the region on the current operation that is callable. This may
    /// return null in the case of an external callable object, e.g. an external
    /// function.
    ///
    fn get_callable_region<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<RegionId> {
        let _ = self;
        ssa.regions(op).first().copied().filter(|r| !ssa.blocks(*r).is_empty())
    }

    /// Returns the callable's argument types based exclusively on the type (to
    /// allow for this method may be called on function declarations).
    ///
    fn get_argument_types<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Type<'a>> {
        let _ = (ssa, op);
        function_type(self).map(|f| f.inputs).unwrap_or_default()
    }

    /// Returns the callable's result types based exclusively on the type (to
    /// allow for this method may be called on function declarations).
    ///
    fn get_result_types<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Type<'a>> {
        let _ = (ssa, op);
        function_type(self).map(|f| f.results).unwrap_or_default()
    }
}

/// `x`'s `function_type` property, where it is a builtin function type
pub(crate) fn function_type<'a, T: crate::Op<'a>>(x: &T) -> Option<mlircontext::FunctionType<'a>> {
    match crate::Op::prop(x, "function_type")? {
        Attribute::Type(Type::Function(f)) => Some(*f),
        _ => None,
    }
}

pub trait CallableOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: CallableOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait CallableOpInterfaceOps<'a> {
    fn visit_callable_op_interface<V: CallableOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// What a callable is: its region (`None`: a declaration), argument and result types
#[derive(Debug, Clone, PartialEq)]
pub struct CallableParts<'a> {
    pub region: Option<RegionId>,
    pub arguments: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
    pub arg_attrs: Attribute<'a>,
    pub res_attrs: Attribute<'a>,
}

/// `op`'s `CallableOpInterface` (`None` when it is not callable)
pub fn callable<'a, O: crate::Registry<'a> + CallableOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<CallableParts<'a>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> CallableOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = CallableParts<'a>;
        fn visit<T: CallableOpInterface<'a>>(self, x: &T) -> CallableParts<'a> {
            let (ssa, op) = (self.0, self.1);
            CallableParts { region: x.get_callable_region(ssa, op), arguments: x.get_argument_types(ssa, op), results: x.get_result_types(ssa, op), arg_attrs: x.get_arg_attrs_attr(ssa, op), res_attrs: x.get_res_attrs_attr(ssa, op) }
        }
    }
    ssa.op(op).visit_callable_op_interface(Get(ssa, op))
}
