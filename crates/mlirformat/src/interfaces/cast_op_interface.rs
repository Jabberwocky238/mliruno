//! `CastOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/CastInterfaces.td` defines it.

/// A cast-like operation is one that converts from a set of input types to a
/// set of output types. The arity of the inputs may be from 0-N, whereas the
/// arity of the outputs may be anything from 1-N. Cast-like operations are
/// trivially removable in cases where they produce an No-op, i.e when the
/// input types and output types match 1-1.
///
pub trait CastOpInterface<'a>: Op<'a> {
    /// Returns true if the given set of input and result types are compatible
    /// to cast using this cast operation.
    ///
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool;
}

/// What looks at an op of `CastOpInterface`, whichever op it is (the enum layer's dispatch, by `match`:
/// [`CastOpInterfaceOps`])
pub trait CastOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: CastOpInterface<'a>>(self, op: &T) -> Self::Out;
}

/// `CastOpInterface` on an op set: the visitor on the op when its op implements the interface
/// (`#[mlir::dialect]` and `#[mlir::registry]` write it from the dialects' `interfaces = [..]`)
pub trait CastOpInterfaceOps<'a> {
    fn visit_cast_op_interface<V: CastOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// Whether `op` implements `CastOpInterface`
pub fn is_cast_op<'a, O: crate::Registry<'a> + CastOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    struct Is;
    impl<'a> CastOpInterfaceVisitor<'a> for Is {
        type Out = ();
        fn visit<T: CastOpInterface<'a>>(self, _: &T) {}
    }
    ssa.op(op).visit_cast_op_interface(Is).is_some()
}

/// Whether cast `op` may cast `inputs` to `outputs` (`areCastCompatible`); `None` when `op` is not
/// a cast
pub fn cast_compatible<'a, O: crate::Registry<'a> + CastOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> Option<bool> {
    struct Get<'s, 't, 'a, O>(&'s SSA<'a, O>, OpId, &'t [Type<'a>], &'t [Type<'a>]);
    impl<'a, O: crate::Registry<'a>> CastOpInterfaceVisitor<'a> for Get<'_, '_, 'a, O> {
        type Out = bool;
        fn visit<T: CastOpInterface<'a>>(self, x: &T) -> bool {
            x.are_cast_compatible(self.0, self.1, self.2, self.3)
        }
    }
    ssa.op(op).visit_cast_op_interface(Get(ssa, op, inputs, outputs))
}

// ---- what the casts' `areCastCompatible` share ----

/// The one input and the one output of a cast
pub fn cast_one_to_one<'t, 'a>(inputs: &'t [Type<'a>], outputs: &'t [Type<'a>]) -> Option<(&'t Type<'a>, &'t Type<'a>)> {
    match (inputs, outputs) {
        ([i], [o]) => Some((i, o)),
        _ => None,
    }
}

/// Whether `a` and `b` are both scalars, or both shaped of the same kind and shape
pub fn cast_same_container(a: &Type<'_>, b: &Type<'_>) -> bool {
    match (a, b) {
        (Type::Shaped(x), Type::Shaped(y)) => x.kind == y.kind && x.shape == y.shape,
        (Type::Shaped(_), _) | (_, Type::Shaped(_)) => false,
        _ => true,
    }
}

/// An elementwise cast of one value whose element types `ok` accepts
pub fn cast_elementwise(inputs: &[Type<'_>], outputs: &[Type<'_>], ok: impl Fn(&Type<'_>, &Type<'_>) -> bool) -> bool {
    cast_one_to_one(inputs, outputs).is_some_and(|(i, o)| cast_same_container(i, o) && ok(i.element_type(), o.element_type()))
}

/// The width of a float type
pub fn cast_float_width(t: &Type<'_>) -> Option<u32> {
    matches!(t, Type::Float(_)).then(|| t.bit_width()).flatten()
}

/// The width of an integer type (not an index)
pub fn cast_int_width(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } => Some(*width),
        _ => None,
    }
}

/// Whether one of `a`, `b` is an index and the other an integer or an index
pub fn cast_index_int(a: &Type<'_>, b: &Type<'_>) -> bool {
    let int_or_index = |t: &Type<'_>| matches!(t, Type::Integer { .. } | Type::Index);
    (matches!(a, Type::Index) && int_or_index(b)) || (matches!(b, Type::Index) && int_or_index(a))
}

fn compatible_shapes(a: Option<&[Dim]>, b: Option<&[Dim]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y || *x == Dim::Dynamic || *y == Dim::Dynamic),
        _ => true,
    }
}

/// A cast between shaped types of `kind` with the same element type and compatible shapes (in
/// one memory space when `same_space`)
pub fn cast_shaped(inputs: &[Type<'_>], outputs: &[Type<'_>], kind: ShapedKind, same_space: bool) -> bool {
    let Some((Type::Shaped(i), Type::Shaped(o))) = cast_one_to_one(inputs, outputs) else { return false };
    i.kind == kind && o.kind == kind && i.elem == o.elem && compatible_shapes(i.shape.as_deref(), o.shape.as_deref()) && (!same_space || i.memory_space() == o.memory_space())
}
