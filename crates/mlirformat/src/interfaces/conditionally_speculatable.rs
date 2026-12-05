//! `ConditionallySpeculatable`

use super::*;

/// An interface used to query information about the speculability of an
/// operation.
///
pub trait ConditionallySpeculatable<'a>: Op<'a> {
    /// Returns value indicating whether the specific operation in question can
    /// be speculatively executed.  Please see the documentation on the
    /// Speculatability enum to know how to interpret the return value.
    ///
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Speculatability;
}

pub trait ConditionallySpeculatableVisitor<'a> {
    type Out;

    fn visit<T: ConditionallySpeculatable<'a>>(self, op: &T) -> Self::Out;
}

pub trait ConditionallySpeculatableOps<'a> {
    fn visit_conditionally_speculatable<V: ConditionallySpeculatableVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// The speculatability of `op` (`getSpeculatability`), `None` when its op does not implement the
/// interface (whether it is speculatable is then its traits' business)
pub fn speculatability<'a, O: crate::Registry<'a> + ConditionallySpeculatableOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Speculatability> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> ConditionallySpeculatableVisitor<'a> for Get<'_, 'a, O> {
        type Out = Speculatability;
        fn visit<T: ConditionallySpeculatable<'a>>(self, x: &T) -> Speculatability {
            x.get_speculatability(self.0, self.1)
        }
    }
    ssa.op(op).visit_conditionally_speculatable(Get(ssa, op))
}

/// `hasPureTensorSemantics` (DestinationStyleOpInterface): no operand of `op` a memref, one a tensor
pub fn pure_tensor_semantics<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    let kinds = || ssa.operands(op).iter().filter_map(|v| match ssa.value_type(*v) {
        Type::Shaped(s) => Some(s.kind),
        _ => None,
    });
    !kinds().any(|k| k == mlircontext::ShapedKind::MemRef) && kinds().any(|k| k == mlircontext::ShapedKind::Tensor)
}

/// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of an op of pure tensor semantics, what its
/// body allows; else not
pub fn generic_speculatability<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Speculatability {
    if pure_tensor_semantics(ssa, op) { Speculatability::RecursivelySpeculatable } else { Speculatability::NotSpeculatable }
}

/// Speculatable where `ok` holds of the integer constant `v` is, else not (upstream's
/// `m_IntRange..` matchers, of a constant)
fn of_constant<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, v: ValueId, ok: impl FnOnce(mlircontext::ApInt) -> bool) -> Speculatability {
    match super::constant_int(ssa, v) {
        Some(c) if ok(c) => Speculatability::Speculatable,
        _ => Speculatability::NotSpeculatable,
    }
}

/// A division by `divisor` (`getDivUISpeculatability` / `getDivSISpeculatability`): speculatable
/// where it is a constant other than 0 (and, `signed`, other than -1)
pub(crate) fn div_speculatability<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, divisor: ValueId, signed: bool) -> Speculatability {
    of_constant(ssa, divisor, |c| !c.is_zero() && !(signed && c.is_all_ones()))
}

/// A signed remainder by `divisor` (`RemSIOp::getSpeculatability`): `X % -1` is well defined
pub(crate) fn rem_speculatability<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, divisor: ValueId) -> Speculatability {
    of_constant(ssa, divisor, |c| !c.is_zero())
}

/// A dim op of `source` at `index` (`DimOp::getSpeculatability` of tensor and memref):
/// speculatable where the index is a constant within the rank of a ranked `kind`
pub(crate) fn dim_speculatability<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, source: ValueId, index: ValueId, kind: mlircontext::ShapedKind) -> Speculatability {
    let rank = match ssa.value_type(source) {
        Type::Shaped(s) if s.kind == kind => s.shape.as_ref().map(|d| d.len() as i128),
        _ => None,
    };
    match (super::constant_int(ssa, index), rank) {
        (Some(c), Some(rank)) if (0..rank).contains(&c.signed()) => Speculatability::Speculatable,
        _ => Speculatability::NotSpeculatable,
    }
}

/// `areTilesAndTiledDimsAllConstant` (LinalgOps.cpp): each tile of a pack / unpack constant
/// (`static_tiles`, the dynamic ones `dynamic` in order) and the dims of `packed` it tiles static
pub(crate) fn tiles_constant<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, static_tiles: &Attribute<'a>, dynamic: &[ValueId], packed: &Type<'a>) -> bool {
    let Attribute::DenseArray { values, .. } = static_tiles else { return false };
    let Some(dims) = packed.dims() else { return false };
    let Some(tail) = dims.len().checked_sub(values.len()) else { return false };
    let mut dynamic = dynamic.iter();
    values.iter().zip(&dims[tail..]).all(|(t, d)| {
        let Ok(t) = t.trim().parse::<i64>() else { return false };
        let constant = t != mlircontext::Dim::DYNAMIC || dynamic.next().is_some_and(|v| super::constant_int(ssa, *v).is_some());
        constant && *d != mlircontext::Dim::DYNAMIC
    })
}
