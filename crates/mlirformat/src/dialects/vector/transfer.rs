//! `vector.transfer_read` / `vector.transfer_write` 共用：custom 形式省掉的 `permutation_map`、`in_bounds`
//! 与推出的 mask 类型（照 MLIR 的 `getTransferMinorIdentityMap`、`inferTransferOpMaskType`）。

use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, Interners, NamedAttr, ShapedKind, Ty, TypeData};

use crate::{Cursor, ParseError};

fn rank(itn: &Interners, t: Ty) -> Option<usize> {
    crate::Shaped::of(t, itn)?.rank()
}

/// 次恒等映射：源 `source` 的后若干维对到向量 `vector` 的各维；源的元素本身是向量时，
/// 向量的末几维属于元素，不进映射
fn minor_identity(itn: &Interners, source: Ty, vector: Ty) -> Option<AffineMap> {
    let n = rank(itn, source)?;
    let elem = crate::Shaped::elem_of(source, itn);
    let inner = if crate::Shaped::vector(elem, itn).is_some() { rank(itn, elem)? } else { 0 };
    let k = rank(itn, vector)?.checked_sub(inner)?;
    let first = n.checked_sub(k)?;
    Some(AffineMap { dims: n as u32, syms: 0, results: (first..n).map(|d| AffineExpr::Dim(d as u32)).collect() })
}

/// mask 的类型：`i1` 向量，各维依次是映射用到的源维（从小到大）对应的向量维；0 维时为一个元素
fn mask_type(itn: &Interners, vector: Ty, map: &AffineMap) -> Option<Ty> {
    let shape = crate::Shaped::of(vector, itn)?.shape?;
    let mut used: Vec<(u32, usize)> = map.results.iter().enumerate().filter_map(|(j, e)| if let AffineExpr::Dim(d) = e { Some((*d, j)) } else { None }).collect();
    used.sort();
    let mut dims: Vec<Dim> = used.iter().map(|(_, j)| shape.get(*j).cloned()).collect::<Option<_>>()?;
    if dims.is_empty() {
        dims.push(Dim::Static(1));
    }
    Some(itn.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(dims.into()), elem: Ty::I1, extras: Default::default() }))
}

/// 读入的属性里取出 `permutation_map`、`in_bounds`（没写时为次恒等映射与全 `false`），其余留在 `attrs`；
/// 再给出 mask 的类型
#[allow(clippy::type_complexity)]
pub(super) fn props(p: &Cursor<'_, '_>, itn: &Interners, attrs: &mut Vec<NamedAttr<'static>>, source: Ty, vector: Ty) -> Result<(Attribute<'static>, Attribute<'static>, Ty), ParseError> {
    let mut take = |name: &str| attrs.iter().position(|a| &*a.name == name).and_then(|i| attrs.remove(i).value);
    let (map, bounds) = (take("permutation_map"), take("in_bounds"));
    let map = match map {
        Some(a) => match AffineMap::try_from(&a) {
            Ok(m) => m,
            Err(()) => return p.err("expected an affine map for `permutation_map`"),
        },
        None => match minor_identity(itn, source, vector) {
            Some(m) => m,
            None => return p.err("vector.transfer: a shaped source and a vector"),
        },
    };
    let bounds = bounds.unwrap_or_else(|| Attribute::Array(vec![Attribute::Bool(false); map.results.len()]));
    let Some(mask) = mask_type(itn, vector, &map) else { return p.err("vector.transfer: cannot infer the mask type") };
    Ok((Attribute::from(&map), bounds, mask))
}

/// 打印时的属性：可丢弃属性，加上不是次恒等的 `permutation_map`、不全为 `false` 的 `in_bounds`
pub(super) fn shown(attrs: &[NamedAttr<'static>], map: &Attribute<'static>, bounds: &Attribute<'static>, itn: &Interners, source: Ty, vector: Ty) -> Vec<NamedAttr<'static>> {
    let mut out = attrs.to_vec();
    let identity = AffineMap::try_from(map).ok().zip(minor_identity(itn, source, vector)).is_some_and(|(a, b)| a == b);
    if !identity {
        out.push(mlircontext::NamedAttr::of("permutation_map", map.clone()));
    }
    if !matches!(bounds, Attribute::Array(xs) if xs.iter().all(|x| *x == Attribute::Bool(false))) {
        out.push(mlircontext::NamedAttr::of("in_bounds", bounds.clone()));
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}
