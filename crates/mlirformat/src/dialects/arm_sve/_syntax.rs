use crate::{Dim, ShapedKind, Signedness, Type};

/// Whether `t` is a mask vector of i1 whose last (scalable) dimension is one of `sizes`
pub(super) fn sve_mask(t: &Type<'_>, sizes: &[i64]) -> bool {
    let Type::Shaped(s) = t else { return false };
    let Some((last, lead)) = s.shape.as_deref().and_then(<[Dim]>::split_last) else { return false };
    s.kind == ShapedKind::Vector
        && matches!(*s.elem, Type::Integer { signedness: Signedness::Signless, width: 1 })
        && matches!(last, Dim::Scalable(n) if sizes.contains(n))
        && lead.iter().all(|d| matches!(d, Dim::Static(_)))
}
