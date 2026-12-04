//! Casts: `CastOpInterface` on the ops whose td declares it, with MLIR's `areCastCompatible`.

use mlirformat::interfaces::cast_interfaces::CastOpInterface;
use mlirformat::interfaces::Implementations;
use mlirformat::{Dim, ShapedKind, Type};

use crate::{Body, BodyCx, OpId};

/// The one input and the one output of a cast
fn one_to_one<'t, 'a>(inputs: &'t [Type<'a>], outputs: &'t [Type<'a>]) -> Option<(&'t Type<'a>, &'t Type<'a>)> {
    match (inputs, outputs) {
        ([i], [o]) => Some((i, o)),
        _ => None,
    }
}

/// Whether `a` and `b` are both scalars, or both shaped of the same kind and shape
fn same_container(a: &Type<'_>, b: &Type<'_>) -> bool {
    match (a, b) {
        (Type::Shaped(x), Type::Shaped(y)) => x.kind == y.kind && x.shape == y.shape,
        (Type::Shaped(_), _) | (_, Type::Shaped(_)) => false,
        _ => true,
    }
}

/// An elementwise cast of one value whose element types `ok` accepts
fn elementwise(inputs: &[Type<'_>], outputs: &[Type<'_>], ok: impl Fn(&Type<'_>, &Type<'_>) -> bool) -> bool {
    one_to_one(inputs, outputs).is_some_and(|(i, o)| same_container(i, o) && ok(i.element_type(), o.element_type()))
}

fn float_width(t: &Type<'_>) -> Option<u32> {
    matches!(t, Type::Float(_)).then(|| t.bit_width()).flatten()
}

/// The width of a signless (or signed/unsigned) integer, not an index
fn int_width(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } => Some(*width),
        _ => None,
    }
}

/// Whether one of `a`, `b` is an index and the other an integer or an index
fn index_int(a: &Type<'_>, b: &Type<'_>) -> bool {
    let int_or_index = |t: &Type<'_>| matches!(t, Type::Integer { .. } | Type::Index);
    (matches!(a, Type::Index) && int_or_index(b)) || (matches!(b, Type::Index) && int_or_index(a))
}

/// Whether the dims of `a` and `b` agree but where one of them is dynamic
fn compatible_shapes(a: Option<&[Dim]>, b: Option<&[Dim]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y || *x == Dim::Dynamic || *y == Dim::Dynamic),
        _ => true,
    }
}

/// A cast between shaped types of `kind` with the same element type, of compatible shapes
fn shaped_cast(inputs: &[Type<'_>], outputs: &[Type<'_>], kind: ShapedKind, same_space: bool) -> bool {
    let Some((Type::Shaped(i), Type::Shaped(o))) = one_to_one(inputs, outputs) else { return false };
    i.kind == kind && o.kind == kind && i.elem == o.elem && compatible_shapes(i.shape.as_deref(), o.shape.as_deref()) && (!same_space || i.memory_space() == o.memory_space())
}

/// Implements `CastOpInterface` for op structs, each with its compatibility of `(inputs, outputs)`
macro_rules! casts {
    ($($op:ty => |$i:ident, $o:ident| $ok:expr;)+) => {$(
        impl<'a> CastOpInterface<'a, BodyCx> for $op {
            fn are_cast_compatible(&self, _: &Body<'a>, _: OpId, $i: &[Type<'a>], $o: &[Type<'a>]) -> bool {
                $ok
            }
        }
    )+};
}

#[cfg(feature = "dialect.arith")]
casts! {
    mlirformat::arith::ExtF<'a> => |i, o| elementwise(i, o, |a, b| float_width(a).zip(float_width(b)).is_some_and(|(a, b)| b > a));
    mlirformat::arith::TruncF<'a> => |i, o| elementwise(i, o, |a, b| float_width(a).zip(float_width(b)).is_some_and(|(a, b)| b < a));
    mlirformat::arith::ConvertF<'a> => |i, o| elementwise(i, o, |a, b| a != b && float_width(a).is_some() && float_width(a) == float_width(b));
    mlirformat::arith::ScalingExtF<'a> => |i, o| i.first().zip(o.first()).is_some_and(|(a, b)| same_container(a, b) && float_width(a.element_type()).zip(float_width(b.element_type())).is_some_and(|(a, b)| b > a));
    mlirformat::arith::ScalingTruncF<'a> => |i, o| i.first().zip(o.first()).is_some_and(|(a, b)| same_container(a, b) && float_width(a.element_type()).zip(float_width(b.element_type())).is_some_and(|(a, b)| b < a));
    mlirformat::arith::ExtSI<'a> => |i, o| elementwise(i, o, |a, b| int_width(a).zip(int_width(b)).is_some_and(|(a, b)| b > a));
    mlirformat::arith::ExtUI<'a> => |i, o| elementwise(i, o, |a, b| int_width(a).zip(int_width(b)).is_some_and(|(a, b)| b > a));
    mlirformat::arith::TruncI<'a> => |i, o| elementwise(i, o, |a, b| int_width(a).zip(int_width(b)).is_some_and(|(a, b)| b < a));
    mlirformat::arith::Bitcast<'a> => |i, o| elementwise(i, o, |a, b| !matches!(a, Type::Index) && !matches!(b, Type::Index) && a.bit_width().is_some() && a.bit_width() == b.bit_width());
    mlirformat::arith::IndexCast<'a> => |i, o| elementwise(i, o, index_int);
    mlirformat::arith::IndexCastUI<'a> => |i, o| elementwise(i, o, index_int);
    mlirformat::arith::SIToFP<'a> => |i, o| elementwise(i, o, |a, b| int_width(a).is_some() && float_width(b).is_some());
    mlirformat::arith::UIToFP<'a> => |i, o| elementwise(i, o, |a, b| int_width(a).is_some() && float_width(b).is_some());
    mlirformat::arith::FPToSI<'a> => |i, o| elementwise(i, o, |a, b| float_width(a).is_some() && int_width(b).is_some());
    mlirformat::arith::FPToUI<'a> => |i, o| elementwise(i, o, |a, b| float_width(a).is_some() && int_width(b).is_some());
}

#[cfg(feature = "dialect.arith")]
pub fn implement_arith(i: &mut Implementations) {
    use mlirformat::arith::*;
    mlirformat::implement!(i, BodyCx, ExtF: CastOpInterface);
    mlirformat::implement!(i, BodyCx, TruncF: CastOpInterface);
    mlirformat::implement!(i, BodyCx, ConvertF: CastOpInterface);
    mlirformat::implement!(i, BodyCx, ScalingExtF: CastOpInterface);
    mlirformat::implement!(i, BodyCx, ScalingTruncF: CastOpInterface);
    mlirformat::implement!(i, BodyCx, ExtSI: CastOpInterface);
    mlirformat::implement!(i, BodyCx, ExtUI: CastOpInterface);
    mlirformat::implement!(i, BodyCx, TruncI: CastOpInterface);
    mlirformat::implement!(i, BodyCx, Bitcast: CastOpInterface);
    mlirformat::implement!(i, BodyCx, IndexCast: CastOpInterface);
    mlirformat::implement!(i, BodyCx, IndexCastUI: CastOpInterface);
    mlirformat::implement!(i, BodyCx, SIToFP: CastOpInterface);
    mlirformat::implement!(i, BodyCx, UIToFP: CastOpInterface);
    mlirformat::implement!(i, BodyCx, FPToSI: CastOpInterface);
    mlirformat::implement!(i, BodyCx, FPToUI: CastOpInterface);
}

#[cfg(feature = "dialect.emitc")]
casts! {
    mlirformat::emitc::CastOp<'a> => |i, o| one_to_one(i, o).is_some();
}

#[cfg(feature = "dialect.emitc")]
pub fn implement_emitc(i: &mut Implementations) {
    use mlirformat::emitc::CastOp;
    mlirformat::implement!(i, BodyCx, CastOp: CastOpInterface);
}

#[cfg(feature = "dialect.index")]
casts! {
    mlirformat::index::CastSOp<'a> => |i, o| elementwise(i, o, index_int);
    mlirformat::index::CastUOp<'a> => |i, o| elementwise(i, o, index_int);
}

#[cfg(feature = "dialect.index")]
pub fn implement_index(i: &mut Implementations) {
    use mlirformat::index::{CastSOp, CastUOp};
    mlirformat::implement!(i, BodyCx, CastSOp: CastOpInterface);
    mlirformat::implement!(i, BodyCx, CastUOp: CastOpInterface);
}

#[cfg(feature = "dialect.memref")]
casts! {
    mlirformat::memref::CastOp<'a> => |i, o| shaped_cast(i, o, ShapedKind::MemRef, true);
    mlirformat::memref::MemorySpaceCastOp<'a> => |i, o| shaped_cast(i, o, ShapedKind::MemRef, false);
}

#[cfg(feature = "dialect.memref")]
pub fn implement_memref(i: &mut Implementations) {
    use mlirformat::memref::{CastOp, MemorySpaceCastOp};
    mlirformat::implement!(i, BodyCx, CastOp: CastOpInterface);
    mlirformat::implement!(i, BodyCx, MemorySpaceCastOp: CastOpInterface);
}

#[cfg(feature = "dialect.shape")]
casts! {
    mlirformat::shape::SizeToIndexOp<'a> => |i, o| one_to_one(i, o).is_some_and(|(_, o)| matches!(o, Type::Index));
    mlirformat::shape::ToExtentTensorOp<'a> => |i, o| one_to_one(i, o).is_some_and(|(_, o)| matches!(o, Type::Shaped(s) if s.kind == ShapedKind::Tensor && matches!(*s.elem, Type::Index)));
}

#[cfg(feature = "dialect.shape")]
pub fn implement_shape(i: &mut Implementations) {
    use mlirformat::shape::{SizeToIndexOp, ToExtentTensorOp};
    mlirformat::implement!(i, BodyCx, SizeToIndexOp: CastOpInterface);
    mlirformat::implement!(i, BodyCx, ToExtentTensorOp: CastOpInterface);
}

#[cfg(feature = "dialect.tensor")]
casts! {
    mlirformat::tensor::CastOp<'a> => |i, o| shaped_cast(i, o, ShapedKind::Tensor, false);
    mlirformat::tensor::BitcastOp<'a> => |i, o| one_to_one(i, o).is_some_and(|(a, b)| matches!((a, b), (Type::Shaped(x), Type::Shaped(y)) if x.shape == y.shape) && a.bit_width().is_some() && a.bit_width() == b.bit_width());
}

#[cfg(feature = "dialect.tensor")]
pub fn implement_tensor(i: &mut Implementations) {
    use mlirformat::tensor::{BitcastOp, CastOp};
    mlirformat::implement!(i, BodyCx, CastOp: CastOpInterface);
    mlirformat::implement!(i, BodyCx, BitcastOp: CastOpInterface);
}
