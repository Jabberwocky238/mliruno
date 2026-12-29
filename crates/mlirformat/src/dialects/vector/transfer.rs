//! `vector.transfer_read` / `vector.transfer_write` 共用：custom 形式省掉的 `permutation_map`、`in_bounds`
//! 与推出的 mask 类型（照 MLIR 的 `getTransferMinorIdentityMap`、`inferTransferOpMaskType`）。

use mlircontext::{Attr, AttrData, AttrTrait, Dim, Interners, ShapedKind, Sym, Ty, TypeData};

use crate::{AffineExpr, AffineMap, Cursor, ParseError};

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
pub(super) fn props(p: &Cursor<'_, '_>, itn: &Interners, attrs: &mut Vec<(Sym, Attr)>, source: Ty, vector: Ty) -> Result<(Attr, Attr, Ty), ParseError> {
    // 只写名字的算没给值
    let mut take = |name: &str| attrs.iter().position(|a| itn.sym_str(a.0) == name).map(|i| attrs.remove(i).1).filter(|v| *v != Attr::UNIT);
    let (map, bounds) = (take("permutation_map"), take("in_bounds"));
    let map = match map {
        Some(a) => match AffineMap::of(a, itn) {
            Some(m) => m,
            None => return p.err("expected an affine map for `permutation_map`"),
        },
        None => match minor_identity(itn, source, vector) {
            Some(m) => m,
            None => return p.err("vector.transfer: a shaped source and a vector"),
        },
    };
    let bounds = bounds.unwrap_or_else(|| itn.attr(AttrData::Array(vec![itn.attr(AttrData::Bool(false)); map.results.len()].into())));
    let Some(mask) = mask_type(itn, vector, &map) else { return p.err("vector.transfer: cannot infer the mask type") };
    Ok((map.attr(itn), bounds, mask))
}

/// 打印时的属性：可丢弃属性，加上不是次恒等的 `permutation_map`、不全为 `false` 的 `in_bounds`
pub(super) fn shown(attrs: &[(Sym, Attr)], map: Attr, bounds: Attr, itn: &Interners, source: Ty, vector: Ty) -> Vec<(Sym, Attr)> {
    let mut out = attrs.to_vec();
    let identity = AffineMap::of(map, itn).zip(minor_identity(itn, source, vector)).is_some_and(|(a, b)| a == b);
    if !identity {
        out.push((itn.sym("permutation_map"), map));
    }
    if !matches!(itn.attr_data(bounds), AttrData::Array(xs) if xs.iter().all(|&x| *itn.attr_data(x) == AttrData::Bool(false))) {
        out.push((itn.sym("in_bounds"), bounds));
    }
    out.sort_by_key(|a| itn.sym_str(a.0));
    out
}
