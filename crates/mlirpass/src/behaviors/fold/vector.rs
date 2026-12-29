//! vector 方言的折叠与常量物化（MLIR `VectorOps.cpp` 的各 `fold`）。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId};
use mlirformat::{AffineExpr, AffineMap, Const, Shaped};
use StaticSingleAssignment;
use mlirformat::dialects::{arith,  vector};

use super::arith::{attr, bool_scalar, def, filled, konst, poisoned, value};
use super::{Fold,  Folded};

/// `BroadcastOp::fold`：同类型时就是源；源是 poison 则结果是 poison；源是与结果元素同类型的标量常量、
/// 或 splat 常量时，结果是 splat 常量
impl<'a> Fold<'a> for vector::BroadcastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if ssa.value(self.source).ty() == self.vector {
            return value(self.source);
        }
        if let Some(p) = poisoned(c, 1) {
            return Some(p);
        }
        let k = konst(c, 0)?;
        let v = if k.elements {
            if !k.is_splat() {
                return None;
            }
            k.values[0]
        } else {
            if k.ty != *ssa.cfg().interners().legacy_type(self.vector).element_type() {
                return None;
            }
            *k.values.first()?
        };
        filled(v, ssa.cfg().interners().legacy_type(self.vector))
    }

    /// `broadcast(shape_cast(x))` → `broadcast(x)`：`x` 能直接 broadcast 到结果、shape_cast 只在前面增删 1。
    /// MLIR `foldBroadcastOfShapeCast`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let sc = ssa.op(ssa.value(self.source).defining_op()?).get::<vector::ShapeCastOp>()?;
        let src = ssa.value(sc.source).ty().shape()?;
        let dst = ssa.cfg().interners().legacy_type(self.vector).shape()?;
        if src.len() > dst.len() || src.iter().zip(&dst[dst.len() - src.len()..]).any(|(s, d)| s != d && *s != mlircontext::Dim::Static(1)) {
            return None;
        }
        let (a, b) = (ssa.value(sc.source).ty().dims()?, ssa.cfg().interners().legacy_type(sc.result).dims()?);
        let n = a.len().min(b.len());
        (a[a.len() - n..] == b[b.len() - n..]).then(|| Self { source: sc.source, ..self.clone() })
    }
}

/// 静态下标里的动态占位（MLIR 的 `ShapedType::kDynamic`）
const DYNAMIC: i64 = i64::MIN;
/// poison 下标（MLIR 的 `kPoisonIndex`）
const POISON_INDEX: i64 = -1;

/// `ConstantMaskOp::fold`：全满 → 全真 splat；全 0 → 全假 splat；0 维看唯一的界是否为 1
impl<'a> Fold<'a> for vector::ConstantMaskOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let bounds = self.mask_dim_sizes.ints()?;
        let shape = ssa.cfg().interners().legacy_type(self.result).dims()?;
        if shape.is_empty() {
            return filled(bool_scalar(*bounds.first()? == 1), ssa.cfg().interners().legacy_type(self.result));
        }
        if bounds == shape {
            return filled(bool_scalar(true), ssa.cfg().interners().legacy_type(self.result));
        }
        if bounds.iter().all(|&b| b == 0) {
            return filled(bool_scalar(false), ssa.cfg().interners().legacy_type(self.result));
        }
        None
    }
}

/// 动态下标中是常量的那些并进静态下标后的（静态下标，剩下的动态下标）；常量要在 `[-1, 维长)` 内（-1 是 poison）。
/// `c` 是全部操作数的常量值，动态下标从第 `first` 个操作数开始（MLIR `extractInsertFoldConstantOp`）
fn fold_constant_indices(statics: &[i64], dynamics: &[ValueId], c: &[Option<Attr>], first: usize, shape: &[i64]) -> Option<(Vec<i64>, Vec<ValueId>)> {
    if dynamics.is_empty() {
        return None;
    }
    let (mut st, mut rest, mut changed, mut k) = (statics.to_vec(), Vec::new(), false, 0);
    for (i, s) in st.iter_mut().enumerate() {
        if *s != DYNAMIC {
            continue;
        }
        let v = *dynamics.get(k)?;
        let n = konst(c, first + k).filter(|n| !n.elements).and_then(|n| n.values.first()?.int()).map(|x| x.signed());
        k += 1;
        if let Some(n) = n.and_then(|n| i64::try_from(n).ok())
            && n >= POISON_INDEX
            && n < *shape.get(i)?
        {
            *s = n;
            changed = true;
            continue;
        }
        rest.push(v);
    }
    changed.then_some((st, rest))
}

/// `InsertOp::fold`
impl<'a> Fold<'a> for vector::InsertOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let stat = self.static_position.ints()?;
        // `insert %v, %d [] : T into T` → `%v`
        if stat.is_empty() && ssa.value(self.value_to_store).ty() == self.result {
            return value(self.value_to_store);
        }
        let shape = ssa.cfg().interners().legacy_type(self.result).dims()?;
        // 常量动态下标先并进静态下标再看（MLIR 先原地并入、再继续折）
        let (stat, dynamics) = fold_constant_indices(&stat, &self.dynamic_position, c, 2, &shape).unwrap_or((stat, self.dynamic_position.clone()));
        // 下标链（`foldInsertUseChain`）是原地改写，在 `fold_in_place` 里做；这里先看 poison 下标
        if stat.contains(&POISON_INDEX) {
            return poisoned_attr();
        }
        // `foldDenseElementsAttrDestInsertOp`：目标是 dense 常量、插入的也是常量、位置全静态
        if !dynamics.is_empty() || stat.contains(&DYNAMIC) || Shaped::vector(ssa.cfg().interners().legacy_type(self.result)).is_ok_and(|v| v.is_scalable()) {
            return None;
        }
        let dest = konst(c, 1).filter(|k| k.elements)?;
        let src = konst(c, 0)?;
        let n = ssa.cfg().interners().legacy_type(self.result).element_count()?;
        if n > 256 && ssa.value(ssa.op(op).result(0)).uses().len() != 1 {
            return None;
        }
        if *src.ty.element_type() != *ssa.cfg().interners().legacy_type(self.result).element_type() {
            return None;
        }
        // 线性位置：前几维的下标按行主序展开
        let mut stride = n;
        let mut at = 0usize;
        for (i, &p) in stat.iter().enumerate() {
            stride /= usize::try_from(*shape.get(i)?).ok()?.max(1);
            at += usize::try_from(p).ok()? * stride;
        }
        let count = if src.elements { src.ty.element_count()? } else { 1 };
        let mut values: Vec<_> = (0..n).map(|i| dest.at(i)).collect();
        for j in 0..count {
            *values.get_mut(at + j)? = src.at(j);
        }
        // 全部相同时是 splat（同 `DenseElementsAttr::get`）
        if values.iter().all(|v| *v == values[0]) {
            values.truncate(1);
        }
        attr(Const { ty: ssa.cfg().interners().legacy_type(self.result).clone(), values, elements: true })
    }

    /// 原地：常量的动态下标并进静态下标（`extractInsertFoldConstantOp`）；目标是同一位置的 `insert` 时
    /// 改插进它的目标（`foldInsertUseChain`）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Self> {
        let stat = self.static_position.ints()?;
        let shape = ssa.cfg().interners().legacy_type(self.result).dims()?;
        let mut new = self.clone();
        let mut changed = false;
        if let Some((st, rest)) = fold_constant_indices(&stat, &self.dynamic_position, c, 2, &shape) {
            new.static_position = Attribute::dense_i64(&st);
            new.dynamic_position = rest;
            changed = true;
        }
        if let Some(inner) = def::<vector::InsertOp>(ssa, new.dest)
            && inner.static_position == new.static_position
            && inner.dynamic_position == new.dynamic_position
        {
            new.dest = inner.dest;
            changed = true;
        }
        changed.then_some(new)
    }
}

/// 整个是 poison
fn poisoned_attr() -> Option<Vec<Folded>> {
    Some(alloc::vec![Folded::Attr(super::ub::poison())])
}

/// `v` 由类似 broadcast 的 op 定义时（`broadcast`，或只在前面补 1 的 `shape_cast`，MLIR `isBroadcastLike`）它的输入
fn broadcast_like_input(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ValueId> {
    if let Some(b) = def::<vector::BroadcastOp>(ssa, v) {
        return Some(b.source);
    }
    let sc = ssa.op(ssa.value(v).defining_op()?).get::<vector::ShapeCastOp>()?;
    let (src, dst) = (ssa.value(sc.source).ty().dims()?, ssa.value(v).ty().dims()?);
    (src.len() <= dst.len() && dst[dst.len() - src.len()..] == src[..]).then_some(sc.source)
}

/// `ExtractOp::fold`（MLIR 的前几条：同类型、poison 源、poison 下标、dense 常量源、broadcast 的输入、
/// `from_elements` 的标量）；改写位置的几条在 `fold_in_place`
impl<'a> Fold<'a> for vector::ExtractOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let stat = self.static_position.ints()?;
        let src_ty = ssa.value(self.source).ty();
        if stat.is_empty() && *src_ty == *ssa.cfg().interners().legacy_type(self.result) {
            return value(self.source);
        }
        if c.first().copied().flatten().is_some_and(Attribute::is_poison) {
            return poisoned_attr();
        }
        let shape = src_ty.dims()?;
        let (stat, dynamics) = fold_constant_indices(&stat, &self.dynamic_position, c, 1, &shape).unwrap_or((stat, self.dynamic_position.clone()));
        if stat.contains(&POISON_INDEX) {
            return poisoned_attr();
        }
        // `foldDenseElementsAttrSrcExtractOp`
        if let Some(k) = konst(c, 0).filter(|k| k.elements) {
            let vector = ssa.cfg().interners().legacy_type(self.result).shaped().is_some();
            if k.is_splat() {
                return if vector { filled(k.values[0], ssa.cfg().interners().legacy_type(self.result)) } else { attr(Const { ty: ssa.cfg().interners().legacy_type(self.result).clone(), values: alloc::vec![k.values[0]], elements: false }) };
            }
            if Shaped::vector(src_ty).is_ok_and(|v| v.is_scalable()) || !dynamics.is_empty() || stat.contains(&DYNAMIC) {
                return None;
            }
            let mut start = 0usize;
            let mut stride = src_ty.element_count()?;
            for (i, d) in shape.iter().enumerate() {
                stride /= usize::try_from(*d).ok()?.max(1);
                start += usize::try_from(stat.get(i).copied().unwrap_or(0)).ok()? * stride;
            }
            if !vector {
                return attr(Const { ty: ssa.cfg().interners().legacy_type(self.result).clone(), values: alloc::vec![k.at(start)], elements: false });
            }
            let n = ssa.cfg().interners().legacy_type(self.result).element_count()?;
            let mut values: Vec<_> = (start..start + n).map(|i| k.at(i)).collect();
            if values.iter().all(|v| *v == values[0]) {
                values.truncate(1);
            }
            return attr(Const { ty: ssa.cfg().interners().legacy_type(self.result).clone(), values, elements: true });
        }
        // `ExtractFromInsertTransposeChainState`：位置正好是某次插入的位置
        if let Some(Chain::Value(v)) = insert_transpose_chain(ssa, self, &stat, &dynamics) {
            return value(v);
        }
        // `foldExtractFromBroadcast` 的第一种：取出的就是 broadcast 的输入
        if def::<vector::ExtractOp>(ssa, self.source).is_none()
            && let Some(input) = broadcast_like_input(ssa, self.source)
            && ssa.value(input).ty() == self.result
        {
            return value(input);
        }
        // `foldScalarExtractFromFromElements`
        if dynamics.is_empty()
            && !stat.contains(&DYNAMIC)
            && let Some(fe) = ssa.value(self.source).defining_op().and_then(|d| ssa.op(d).get::<vector::FromElementsOp>())
            && !Shaped::vector(ssa.cfg().interners().legacy_type(fe.dest)).is_ok_and(|v| v.is_scalable())
            && *ssa.cfg().interners().legacy_type(fe.dest).element_type() == *ssa.cfg().interners().legacy_type(self.result)
        {
            let dims = ssa.cfg().interners().legacy_type(fe.dest).dims()?;
            let (mut flat, mut stride) = (0i64, 1i64);
            for i in (0..dims.len()).rev() {
                flat += stat.get(i)? * stride;
                stride *= dims[i];
            }
            return value(*fe.elements.get(usize::try_from(flat).ok()?)?);
        }
        None
    }

    /// 原地：常量的动态下标并进静态下标；`extract(extract(x))` 合成一次（全静态时）；
    /// `extract(broadcast(x))` 改从 `x` 取（MLIR `foldExtractFromBroadcast` 的第二种）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Self> {
        let stat = self.static_position.ints()?;
        let shape = ssa.value(self.source).ty().dims()?;
        let mut new = self.clone();
        let mut changed = false;
        if let Some((st, rest)) = fold_constant_indices(&stat, &self.dynamic_position, c, 1, &shape) {
            new.static_position = Attribute::dense_i64(&st);
            new.dynamic_position = rest;
            changed = true;
        }
        let stat = new.static_position.ints()?;
        // `foldExtractOpFromExtractChain`
        if new.dynamic_position.is_empty() && def::<vector::ExtractOp>(ssa, new.source).is_some() {
            let mut global = stat.clone();
            let mut src = new.source;
            let mut ok = true;
            while let Some(inner) = def::<vector::ExtractOp>(ssa, src) {
                if !inner.dynamic_position.is_empty() {
                    ok = false;
                    break;
                }
                let mut pos = inner.static_position.ints()?;
                pos.extend(global);
                global = pos;
                src = inner.source;
            }
            if ok {
                new.source = src;
                new.static_position = Attribute::dense_i64(&global);
                return Some(new);
            }
        }
        if let Some(Chain::InPlace(n)) = insert_transpose_chain(ssa, &new, &stat, &new.dynamic_position) {
            return Some(n);
        }
        // `foldExtractFromBroadcast` 的第二种：从输入里取（输入维数不少于结果、结果形状是输入形状的后缀）
        if let Some(input) = broadcast_like_input(ssa, new.source) {
            let in_ty = ssa.value(input).ty();
            let in_shape = in_ty.dims().unwrap_or_default();
            let ex_shape = ssa.cfg().interners().legacy_type(new.result).dims().unwrap_or_default();
            let (in_rank, ex_rank, bc_rank) = (in_shape.len(), ex_shape.len(), shape.len());
            if *in_ty != *ssa.cfg().interners().legacy_type(new.result) && ex_rank <= in_rank && in_ty.shaped().is_some() && (ssa.cfg().interners().legacy_type(new.result).shaped().is_none() || in_shape[in_rank - ex_rank..] == ex_shape[..]) {
                let delta_overall = in_rank - ex_rank;
                let delta_bc = bc_rank - in_rank;
                // 原位置（静态与动态混合）→ 新位置；大小为 1 的维取 0
                let mut dyn_iter = new.dynamic_position.iter();
                let mixed: Vec<Result<i64, ValueId>> = stat.iter().map(|&p| if p == DYNAMIC { dyn_iter.next().map_or(Ok(0), |v| Err(*v)) } else { Ok(p) }).collect();
                let mut st = Vec::with_capacity(delta_overall);
                let mut dy = Vec::new();
                for (i, &size) in in_shape.iter().take(delta_overall).enumerate() {
                    match if size == 1 { Ok(0) } else { *mixed.get(i + delta_bc)? } {
                        Ok(p) => st.push(p),
                        Err(v) => {
                            st.push(DYNAMIC);
                            dy.push(v);
                        }
                    }
                }
                new.source = input;
                new.static_position = Attribute::dense_i64(&st);
                new.dynamic_position = dy;
                return Some(new);
            }
        }
        if new.dynamic_position.is_empty() && !stat.contains(&DYNAMIC) {
            if let Some(n) = extract_from_shuffle(ssa, &new, &stat) {
                return Some(n);
            }
            if let Some(n) = extract_from_shape_cast(ssa, &new, &stat) {
                return Some(n);
            }
            if let Some(n) = extract_from_extract_strided(ssa, &new, &stat).or_else(|| extract_from_insert_strided_chain(ssa, &new, &stat)) {
                return Some(n);
            }
        }
        changed.then_some(new)
    }
}

/// `extract(extract_strided_slice(x))` → `extract(x)`（位置加上切片偏移；结果的维须是切片没动过的维）。
/// MLIR `foldExtractFromExtractStrided`
fn extract_from_extract_strided<'a>(ssa: &StaticSingleAssignment<'_>, e: &vector::ExtractOp, pos: &[i64]) -> Option<vector::ExtractOp> {
    let s = ssa.op(ssa.value(e.source).defining_op()?).get::<vector::ExtractStridedSliceOp>()?;
    let (src, dst) = (ssa.value(s.source).ty().dims()?, ssa.cfg().interners().legacy_type(s.result).dims()?);
    if src.is_empty() || !unit_strides(&s.strides) {
        return None;
    }
    let mut offsets = s.offsets.ints()?;
    while let Some(&last) = offsets.last() {
        let i = offsets.len() - 1;
        if last != 0 || dst[i] != src[i] {
            break;
        }
        offsets.pop();
    }
    let rank = ssa.cfg().interners().legacy_type(e.result).dims().map_or(0, |d| d.len());
    if rank + offsets.len() > src.len() || pos.len() < offsets.len() {
        return None;
    }
    let mut p = pos.to_vec();
    p.iter_mut().zip(&offsets).for_each(|(x, o)| *x += o);
    Some(vector::ExtractOp { source: s.source, static_position: Attribute::dense_i64(&p), ..e.clone() })
}

/// `extract(insert_strided_slice 链)`：取的位置落在某次插入的块里（且结果各维整个被插入）时从被插入的值里取，
/// 不相交就沿链往下找。MLIR `foldExtractStridedOpFromInsertChain`（`ExtractOp` 那个）
fn extract_from_insert_strided_chain<'a>(ssa: &StaticSingleAssignment<'_>, e: &vector::ExtractOp, pos: &[i64]) -> Option<vector::ExtractOp> {
    let rank = ssa.cfg().interners().legacy_type(e.result).dims().map_or(0, |d| d.len());
    let mut ins = ssa.op(ssa.value(e.source).defining_op()?).get::<vector::InsertStridedSliceOp>()?;
    loop {
        let (src, dst) = (ssa.value(ins.value_to_store).ty().dims()?, ssa.cfg().interners().legacy_type(ins.result).dims()?);
        if src.is_empty() || dst.is_empty() || rank > src.len() || !unit_strides(&ins.strides) {
            return None;
        }
        let diff = dst.len() - src.len();
        let offsets = ins.offsets.ints()?;
        let mut diffs = Vec::new();
        let mut disjoint = false;
        for (d, &p) in pos.iter().enumerate() {
            let start = *offsets.get(d)?;
            let size = if d < diff { 1 } else { src[d - diff] };
            if start <= p && p < start + size {
                if d >= diff {
                    diffs.push(p - start);
                }
            } else {
                disjoint = true;
                break;
            }
        }
        if !disjoint {
            let sd = src.len() - rank;
            if (0..rank).any(|i| src[i + sd] != dst[i + sd + diff]) {
                return None;
            }
            return Some(vector::ExtractOp { source: ins.value_to_store, static_position: Attribute::dense_i64(&diffs), ..e.clone() });
        }
        ins = ssa.op(ssa.value(ins.dest).defining_op()?).get::<vector::InsertStridedSliceOp>()?;
    }
}

/// 沿 insert / transpose 链找 extract 的结果：位置正好是某次插入的位置时就是插入的值（`Value`）；
/// 插入的位置是前缀时改从插入的值里取（`InPlace`）；与插入不相交就往下找，经过 transpose 时按置换换位置。
/// 结果内部被转置过时不折（MLIR `ExtractFromInsertTransposeChainState`）
enum Chain {
    Value(ValueId),
    InPlace(vector::ExtractOp)}

fn insert_transpose_chain<'a>(ssa: &StaticSingleAssignment<'_>, e: &vector::ExtractOp, stat: &[i64], dynamics: &[ValueId]) -> Option<Chain> {
    if !dynamics.is_empty() || stat.contains(&DYNAMIC) {
        return None;
    }
    let rank = ssa.value(e.source).ty().dims()?.len();
    let sentinels: Vec<i64> = (0..rank.checked_sub(stat.len())?).map(|i| -(i as i64 + 1)).collect();
    let mut pos: Vec<i64> = stat.iter().copied().chain(sentinels.iter().copied()).collect();
    let mut erank = stat.len();
    let mut v = e.source;
    let in_place = |v: ValueId, pos: &[i64], erank: usize| {
        (v != e.source && pos[erank..] == sentinels[..]).then(|| Chain::InPlace(vector::ExtractOp { source: v, static_position: Attribute::dense_i64(&pos[..erank]), ..e.clone() }))
    };
    loop {
        let Some(d) = ssa.value(v).defining_op() else { break };
        if let Some(t) = ssa.op(d).get::<vector::TransposeOp>() {
            let perm = t.permutation.ints()?;
            let mut new = alloc::vec![0; pos.len()];
            for (i, &p) in perm.iter().enumerate() {
                *new.get_mut(usize::try_from(p).ok()?)? = *pos.get(i)?;
            }
            pos = new;
            v = t.vector;
            continue;
        }
        let Some(ins) = ssa.op(d).get::<vector::InsertOp>() else { break };
        let ipos = ins.static_position.ints()?;
        let ins_static = ins.dynamic_position.is_empty();
        if ins_static && ipos[..] == pos[..erank] {
            return (pos[erank..] == sentinels[..]).then_some(Chain::Value(ins.value_to_store));
        }
        if ins_static && ipos.len() <= pos.len() && pos[..ipos.len()] == ipos[..] {
            pos.drain(..ipos.len());
            erank = pos.len() - sentinels.len();
            return in_place(ins.value_to_store, &pos, erank);
        }
        let contained = pos.len() <= ipos.len() && ipos[..pos.len()] == pos[..];
        let intersects = pos.iter().zip(&ipos).all(|(&a, &b)| a < 0 || b < 0 || a == b);
        if contained || intersects {
            return None;
        }
        v = ins.dest;
    }
    in_place(v, &pos, erank)
}

/// `extract(shape_cast(x))` → `extract(x)`：结果的各维与 `x` 的末几维相同时，把位置线性化后按 `x` 的形状拆开。
/// MLIR `foldExtractFromShapeCast`
fn extract_from_shape_cast<'a>(ssa: &StaticSingleAssignment<'_>, e: &vector::ExtractOp, pos: &[i64]) -> Option<vector::ExtractOp> {
    let sc = ssa.op(ssa.value(e.source).defining_op()?).get::<vector::ShapeCastOp>()?;
    let (src, esrc) = (ssa.value(sc.source).ty().dims()?, ssa.value(e.source).ty().dims()?);
    let dst = ssa.cfg().interners().legacy_type(e.result).dims().unwrap_or_default();
    let rev = |v: &[i64], n: usize| v[v.len() - 1 - n];
    if dst.len() > src.len() || (0..dst.len()).any(|i| rev(&src, i) != rev(&dst, i)) {
        return None;
    }
    let (mut flat, mut stride) = (0i64, 1i64);
    for (i, &p) in pos.iter().rev().enumerate() {
        flat += p * stride;
        stride *= rev(&esrc, i + dst.len());
    }
    let n = src.len() - dst.len();
    let mut strides = Vec::with_capacity(n);
    stride = 1;
    for i in 0..n {
        strides.push(stride);
        stride *= rev(&src, i + dst.len());
    }
    let new: Vec<i64> = strides
        .iter()
        .rev()
        .map(|&s| {
            let q = flat / s;
            flat %= s;
            q
        })
        .collect();
    Some(vector::ExtractOp { source: sc.source, static_position: Attribute::dense_i64(&new), ..e.clone() })
}

/// `extract(shuffle(v1, v2))`（1 维）→ 从 `v1` 或 `v2` 里取 mask 指的那个。MLIR `foldExtractFromShuffle`
fn extract_from_shuffle<'a>(ssa: &StaticSingleAssignment<'_>, e: &vector::ExtractOp, pos: &[i64]) -> Option<vector::ExtractOp> {
    let sh = ssa.op(ssa.value(e.source).defining_op()?).get::<vector::Shuffle>()?;
    if ssa.cfg().interners().legacy_type(sh.vector).dims()?.len() != 1 {
        return None;
    }
    let n = *ssa.value(sh.v1).ty().dims()?.first()?;
    let idx = *sh.mask.ints()?.get(usize::try_from(*pos.first()?).ok()?)?;
    let (source, p) = if idx < n { (sh.v1, idx) } else { (sh.v2, idx - n) };
    Some(vector::ExtractOp { source, static_position: Attribute::dense_i64(&[p]), ..e.clone() })
}

/// 第 `i` 个操作数是 poison
fn poison_at(c: &[Option<Attr>], i: usize) -> bool {
    c.get(i).copied().flatten().is_some_and(Attribute::is_poison)
}

/// `ShuffleOp::fold`：恒等 mask 取 `v1` / `v2`；两边都是 poison 得 poison；两边都是常量（1 维）按 mask 取元素，
/// poison 下标取第一个非 poison 输入的首元素。poison 操作数改写 mask 在 `fold_in_place`
impl<'a> Fold<'a> for vector::Shuffle {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (t1, t2) = (ssa.value(self.v1).ty().dims()?, ssa.value(self.v2).ty().dims()?);
        if t1.is_empty() {
            return None;
        }
        let mask = self.mask.ints()?;
        let step = |start: i64, n: i64| mask.len() as i64 == n && mask.iter().enumerate().all(|(i, &m)| m == start + i as i64);
        if step(0, t1[0]) {
            return value(self.v1);
        }
        if step(t1[0], *t2.first()?) {
            return value(self.v2);
        }
        if fold_in_place_poison_mask(c, &mask, t1[0]).is_some() {
            return None;
        }
        let (p1, p2) = (poison_at(c, 0), poison_at(c, 1));
        if p1 && p2 {
            return poisoned_attr();
        }
        if t1.len() != 1 {
            return None;
        }
        let k1 = if p1 { None } else { Some(konst(c, 0).filter(|k| k.elements)?) };
        let k2 = if p2 { None } else { Some(konst(c, 1).filter(|k| k.elements)?) };
        let fill = k1.as_ref().or(k2.as_ref())?.at(0);
        let values = mask
            .iter()
            .map(|&m| match m {
                POISON_INDEX => fill,
                m if m < t1[0] => k1.as_ref().map_or(fill, |k| k.at(m as usize)),
                m => k2.as_ref().map_or(fill, |k| k.at((m - t1[0]) as usize))})
            .collect();
        attr(Const { ty: ssa.cfg().interners().legacy_type(self.vector).clone(), values, elements: true })
    }

    /// 是 poison 的操作数：mask 里指向它的下标改成 poison 下标。MLIR `foldShufflePoisonOperandToMask`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Self> {
        let n = *ssa.value(self.v1).ty().dims()?.first()?;
        let mask = fold_in_place_poison_mask(c, &self.mask.ints()?, n)?;
        Some(Self { mask: Attribute::dense_i64(&mask), ..self.clone() })
    }
}

/// 把 mask 里指向 poison 操作数的下标改成 poison 下标；没有改动时 `None`
fn fold_in_place_poison_mask(c: &[Option<Attr>], mask: &[i64], n1: i64) -> Option<Vec<i64>> {
    let (p1, p2) = (poison_at(c, 0), poison_at(c, 1));
    let mut changed = false;
    let new = mask
        .iter()
        .map(|&m| {
            if m != POISON_INDEX && ((p1 && m < n1) || (p2 && m >= n1)) {
                changed = true;
                POISON_INDEX
            } else {
                m
            }
        })
        .collect();
    changed.then_some(new)
}

/// `ToElementsOp::fold`：源是 `from_elements` 取它的元素；源是标量的 `broadcast` 每个都是那个标量。
/// 源是 `shape_cast` 改拆它的源在 `fold_in_place`
impl<'a> Fold<'a> for vector::ToElementsOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let d = ssa.value(self.source).defining_op()?;
        if let Some(fe) = ssa.op(d).get::<vector::FromElementsOp>() {
            return Some(fe.elements.iter().map(|&v| Folded::Value(v)).collect());
        }
        if ssa.op(d).is::<vector::ShapeCastOp>() {
            return None;
        }
        let b = ssa.op(d).get::<vector::BroadcastOp>()?;
        if ssa.value(b.source).ty().shaped().is_some() {
            return None;
        }
        Some(alloc::vec![Folded::Value(b.source); self.elements.len()])
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let sc = ssa.op(ssa.value(self.source).defining_op()?).get::<vector::ShapeCastOp>()?;
        Some(Self { source: sc.source, ..self.clone() })
    }
}

/// `FromElementsOp::fold`：元素正好是同一个 `to_elements` 的全部结果（按序、类型相同）→ 它的源；
/// 元素都是常量 → dense 常量（整数按目标宽度改写，浮点按位当整数，同 MLIR `convertNumericAttr`）
impl<'a> Fold<'a> for vector::FromElementsOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let first = *self.elements.first()?;
        if let Some(d) = ssa.value(first).defining_op()
            && let Some(te) = ssa.op(d).get::<vector::ToElementsOp>()
        {
            if self.elements.iter().all(|&v| ssa.value(v).defining_op() == Some(d)) && ssa.value(te.source).ty() == self.dest && self.elements[..] == ssa.op(d).results()[..] {
                return value(te.source);
            }
            return None;
        }
        let elem = ssa.cfg().interners().legacy_type(self.dest).element_type();
        let width = elem.int_width().map(|(w, _)| w);
        let mut values = Vec::with_capacity(self.elements.len());
        for i in 0..self.elements.len() {
            let a = c.get(i).copied().flatten()?;
            if a.is_poison() {
                return None;
            }
            let k = Const::try_from(a).ok()?;
            if k.elements {
                return None;
            }
            let v = *k.values.first()?;
            values.push(match (v, width) {
                (mlirformat::Scalar::Int(x), Some(w)) => mlirformat::Scalar::Int(mlirformat::ApInt::new(w, x.signed())),
                (mlirformat::Scalar::Float(f), Some(w)) => mlirformat::Scalar::Int(mlirformat::ApInt::new(w, i128::from(f.bits))),
                (v, _) => v});
        }
        if values.iter().all(|v| *v == values[0]) {
            values.truncate(1);
        }
        attr(Const { ty: ssa.cfg().interners().legacy_type(self.dest).clone(), values, elements: true })
    }
}

/// `MultiDimReductionOp::fold`：没有归约的维时就是源
impl<'a> Fold<'a> for vector::MultiDimReductionOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        self.reduction_dims.ints()?.is_empty().then(|| value(self.source))?
    }
}

/// `BitCastOp::fold`：同类型取源；`bitcast(bitcast(x))` 回到 `x` 的类型时取 `x`（否则原地改从 `x` 转）；
/// 整数 splat 常量转成更宽的整数时把位重复拼起来。（f16→f32 的 splat 浮点常量未做）
impl<'a> Fold<'a> for vector::BitCastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if ssa.value(self.source).ty() == self.result {
            return value(self.source);
        }
        if let Some(inner) = def::<vector::BitCastOp>(ssa, self.source) {
            return (ssa.value(inner.source).ty() == self.result).then(|| value(inner.source))?;
        }
        let k = konst(c, 0).filter(|k| k.elements && k.is_splat())?;
        let x = k.values[0].int()?;
        let (Some((dw, _)), Some(sw)) = (ssa.cfg().interners().legacy_type(self.result).element_type().int_width(), ssa.value(self.source).ty().element_type().bit_width()) else { return None };
        if dw <= sw || dw % sw != 0 || dw > 128 {
            return None;
        }
        let unit = x.bits() & if sw >= 128 { u128::MAX } else { (1u128 << sw) - 1 };
        let mut bits = unit;
        for _ in 1..dw / sw {
            bits = (bits << sw) | unit;
        }
        filled(mlirformat::Scalar::Int(mlirformat::ApInt::new(dw, bits as i128)), ssa.cfg().interners().legacy_type(self.result))
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let inner = def::<vector::BitCastOp>(ssa, self.source)?;
        Some(Self { source: inner.source, ..self.clone() })
    }
}

/// `InsertStridedSliceOp::fold`：插入的与目标同类型时就是插入的值
impl<'a> Fold<'a> for vector::InsertStridedSliceOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (ssa.value(self.value_to_store).ty() == ssa.value(self.dest).ty()).then(|| value(self.value_to_store))?
    }
}

/// 置换不改变非单位维（不可伸缩的 1 不算）的先后（MLIR `isOrderPreserving`）
fn order_preserving(perm: &[i64], src: Ty) -> bool {
    let Some(shape) = src.shape() else { return false };
    let mut current = 0i64;
    for &p in perm {
        let unit = matches!(usize::try_from(p).ok().and_then(|i| shape.get(i)), Some(mlircontext::Dim::Static(1)));
        if !unit {
            if p < current {
                return false;
            }
            current = p;
        }
    }
    true
}

/// 常量换成类型 `ty`（元素不变：splat 仍是 splat，同 `DenseElementsAttr::reshape`）
fn reshaped(k: Const<'_>, ty: Ty) -> Option<Vec<Folded>> {
    attr(Const { ty: ty.clone(), values: k.values, elements: true })
}

/// `TransposeOp::fold`：splat 常量、poison、保持顺序的同类型置换
impl<'a> Fold<'a> for vector::TransposeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if let Some(k) = konst(c, 0).filter(|k| k.elements && k.is_splat()) {
            return reshaped(k, ssa.cfg().interners().legacy_type(self.result));
        }
        if c.first().copied().flatten().is_some_and(Attribute::is_poison) {
            return poisoned_attr();
        }
        let src = ssa.value(self.vector).ty();
        if src == ssa.cfg().interners().legacy_type(self.result) && order_preserving(&self.permutation.ints()?, src) {
            return value(self.vector);
        }
        None
    }
}

/// `ShapeCastOp::fold`
impl<'a> Fold<'a> for vector::ShapeCastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if ssa.value(self.source).ty() == self.result {
            return value(self.source);
        }
        // 前两种（shape_cast / 保序 transpose 的链）是原地改写，在 `fold_in_place`；保序以外的 transpose 不再往下看
        let d = ssa.value(self.source).defining_op();
        if d.and_then(|d| ssa.op(d).get::<vector::ShapeCastOp>()).is_some() {
            return None;
        }
        if d.and_then(|d| ssa.op(d).get::<vector::TransposeOp>()).is_some() {
            return None;
        }
        if let Some(b) = def::<vector::BroadcastOp>(ssa, self.source)
            && ssa.value(b.source).ty() == self.result
        {
            return value(b.source);
        }
        if let Some(k) = konst(c, 0).filter(|k| k.elements) {
            return reshaped(k, ssa.cfg().interners().legacy_type(self.result));
        }
        if c.first().copied().flatten().is_some_and(Attribute::is_poison) {
            return poisoned_attr();
        }
        None
    }

    /// `shape_cast(shape_cast(x))`、`shape_cast(保序 transpose(x))` → `shape_cast(x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let d = ssa.value(self.source).defining_op()?;
        if let Some(sc) = ssa.op(d).get::<vector::ShapeCastOp>() {
            return Some(Self { source: sc.source, ..self.clone() });
        }
        let t = ssa.op(d).get::<vector::TransposeOp>()?;
        order_preserving(&t.permutation.ints()?, ssa.value(t.vector).ty()).then(|| Self { source: t.vector, ..self.clone() })
    }
}

/// 步长都是 1
fn unit_strides(strides: Attr) -> bool {
    strides.ints().is_some_and(|s| s.iter().all(|&x| x == 1))
}

/// `ExtractStridedSliceOp::fold`：同类型取源；splat 常量；非 splat 常量（步长全 1）逐元素取出。插入链在 `fold_in_place`
impl<'a> Fold<'a> for vector::ExtractStridedSliceOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let src_ty = ssa.value(self.source).ty();
        if *src_ty == *ssa.cfg().interners().legacy_type(self.result) {
            return value(self.source);
        }
        let k = konst(c, 0).filter(|k| k.elements)?;
        if k.is_splat() {
            return filled(k.values[0], ssa.cfg().interners().legacy_type(self.result));
        }
        if !unit_strides(&self.strides) {
            return None;
        }
        let shape = src_ty.dims()?;
        let slice = ssa.cfg().interners().legacy_type(self.result).dims()?;
        if slice.contains(&0) || k.values.len() as i64 != shape.iter().product::<i64>() {
            return None;
        }
        let mut offsets = self.offsets.ints()?;
        offsets.resize(shape.len(), 0);
        // 按字典序枚举切片里的位置，线性化后取源元素（MLIR `foldExtractStridedSliceNonSplatConstant`）
        let mut values = Vec::with_capacity(slice.iter().product::<i64>().max(0) as usize);
        let mut pos = offsets.clone();
        loop {
            let lin = pos.iter().zip(&shape).fold(0i64, |acc, (&p, &d)| acc * d + p);
            values.push(*k.values.get(usize::try_from(lin).ok()?)?);
            let mut d = slice.len();
            loop {
                if d == 0 {
                    return attr(Const { ty: ssa.cfg().interners().legacy_type(self.result).clone(), values, elements: true });
                }
                d -= 1;
                pos[d] += 1;
                if pos[d] < offsets[d] + slice[d] {
                    break;
                }
                pos[d] = offsets[d];
            }
        }
    }

    /// 源来自一串 `insert_strided_slice`：取出的块整个落在某次插入的块里时，直接从被插入的值里取
    /// （跳过与取出块不相交的插入；部分重叠则不动）。MLIR `foldExtractStridedOpFromInsertChain`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let rank = ssa.value(self.source).ty().dims()?.len();
        let (offsets, strides, sizes) = (self.offsets.ints()?, self.strides.ints()?, self.sizes.ints()?);
        let mut ins = ssa.op(ssa.value(self.source).defining_op()?).get::<vector::InsertStridedSliceOp>()?;
        loop {
            let ins_shape = ssa.value(ins.value_to_store).ty().dims()?;
            if ins_shape.len() != rank {
                return None;
            }
            let (ins_offsets, ins_strides) = (ins.offsets.ints()?, ins.strides.ints()?);
            if offsets.len() > ins_offsets.len() {
                return None;
            }
            let mut diffs = Vec::with_capacity(offsets.len());
            let mut disjoint = false;
            for d in 0..offsets.len() {
                if strides[d] != ins_strides[d] {
                    return None;
                }
                let (start, end) = (ins_offsets[d], ins_offsets[d] + ins_shape[d]);
                if start <= offsets[d] && offsets[d] < end {
                    if offsets[d] + sizes[d] > end {
                        return None;
                    }
                    diffs.push(offsets[d] - start);
                } else {
                    disjoint = true;
                    break;
                }
            }
            if !disjoint {
                return Some(Self { source: ins.value_to_store, offsets: Attribute::int_array(&diffs), ..self.clone() });
            }
            ins = ssa.op(ssa.value(ins.dest).defining_op()?).get::<vector::InsertStridedSliceOp>()?;
        }
    }
}

/// 遮罩是否全真 / 全假（MLIR `getMaskFormat`：`Some(true)` 全真，`Some(false)` 全假，`None` 不知道）。
/// 看 i1 的 dense 常量、`constant_mask`，以及有常量界 ≤ 0 的 `create_mask`（全假）
pub(in crate::behaviors) fn mask_format(ssa: &StaticSingleAssignment<'_>, m: ValueId) -> Option<bool> {
    if let Some(cm) = def::<vector::ConstantMaskOp>(ssa, m) {
        let (b, shape) = (cm.mask_dim_sizes.ints()?, ssa.cfg().interners().legacy_type(cm.result).dims()?);
        if b.iter().zip(&shape).all(|(b, d)| b >= d) {
            return Some(true);
        }
        return b.iter().all(|&b| b <= 0).then_some(false);
    }
    if let Some(cm) = ssa.value(m).defining_op().and_then(|d| ssa.op(d).get::<vector::CreateMaskOp>()) {
        return cm.mask_dim_sizes.iter().any(|&v| ssa.value(v).defining::<arith::Constant>().and_then(|c| c.as_i64()).is_some_and(|n| n <= 0)).then_some(false);
    }
    let c = def::<arith::Constant>(ssa, m)?;
    let k = Const::try_from(&c.value).ok()?;
    if !k.elements || k.values.is_empty() {
        return None;
    }
    let bits: Vec<bool> = k.values.iter().map(|v| v.int().map(|x| !x.is_zero())).collect::<Option<_>>()?;
    if bits.iter().all(|&b| b) {
        Some(true)
    } else if bits.iter().all(|&b| !b) {
        Some(false)
    } else {
        None
    }
}

/// 布尔数组属性的值
fn bools(a: Attr) -> Option<Vec<bool>> {
    match a {
        AttrData::Array(xs) => xs.iter().map(|x| if let AttrData::Bool(b) = x { Some(*b) } else { None }).collect(),
        _ => None}
}

/// transfer op 共用的原地折叠（MLIR `foldTransferInBoundsAttribute`、`foldTransferFullMask`、`foldSize1TransferPermutationMap`）：
/// 返回新的（in_bounds，mask，permutation_map），没有改动时 `None`
fn fold_transfer(ssa: &StaticSingleAssignment<'_>, base: ValueId, indices: &[ValueId], mask: &[ValueId], map_attr: Attr, bounds_attr: Attr, vector: Ty) -> Option<(Attr, Vec<ValueId>, Attr)> {
    let map = AffineMap::try_from(map_attr).ok()?;
    let bounds = bools(bounds_attr)?;
    let shaped = ssa.value(base).ty().shape()?.to_vec();
    let vshape = vector.shape()?;
    let rank = map.results.len();
    // in_bounds：常量下标 + 向量维长不超出静态维长
    if rank > 0 {
        let mut new = Vec::with_capacity(rank);
        let mut non_bcast = Vec::new();
        let mut changed = false;
        for i in 0..rank {
            if bounds.get(i).copied().unwrap_or(false) {
                new.push(true);
                continue;
            }
            let mut inb = false;
            if let AffineExpr::Dim(d) = map.results[i] {
                let d = d as usize;
                if let (Some(Dim::Static(size)), Some(&idx)) = (shaped.get(d), indices.get(d))
                    && let Some(c) = ssa.value(idx).defining::<arith::Constant>().and_then(|c| c.as_i64())
                {
                    let vd = match vshape.get(i) {
                        Some(Dim::Static(n) | Dim::Scalable(n)) => *n,
                        _ => i64::MAX / 2};
                    inb = c + vd <= *size;
                }
                non_bcast.push(i);
            }
            new.push(inb);
            changed |= inb;
        }
        if non_bcast.iter().all(|&i| new[i]) {
            for (i, e) in map.results.iter().enumerate() {
                if *e == AffineExpr::Const(0) {
                    changed |= !new[i];
                    new[i] = true;
                }
            }
        }
        if changed {
            return Some((AttrData::Array(new.into_iter().map(AttrData::Bool).collect()), mask.to_vec(), map_attr.clone()));
        }
    }
    // 遮罩全真：去掉
    if let Some(&m) = mask.first()
        && mask_format(ssa, m) == Some(true)
    {
        return Some((bounds_attr.clone(), Vec::new(), map_attr.clone()));
    }
    // 只有一个元素的 1 维向量：映射换成次恒等
    if vshape == [Dim::Static(1)] && !shaped.is_empty() {
        let n = shaped.len() as u32;
        let minor = AffineMap { dims: n, syms: 0, results: alloc::vec![AffineExpr::Dim(n - 1)] };
        if map != minor {
            return Some((bounds_attr.clone(), mask.to_vec(), Attribute::from(&minor)));
        }
    }
    None
}

/// 有维可能越界（`in_bounds` 不全为真）
fn out_of_bounds(bounds: Attr) -> bool {
    bools(bounds).is_none_or(|b| b.iter().any(|&x| !x))
}

/// 两个 transfer 的下标肯定不相交（只看常量下标，MLIR `isDisjointTransferIndices` 不查值域的部分）
fn disjoint_indices(ssa: &StaticSingleAssignment<'_>, a: &[ValueId], b: &[ValueId], vector: Ty, base: Ty) -> bool {
    let Some(vshape) = vector.dims() else { return false };
    let Some(lead) = base.dims().map(|d| d.len()).and_then(|n| n.checked_sub(vshape.len())) else { return false };
    for (i, (&x, &y)) in a.iter().zip(b).enumerate() {
        let (Some(cx), Some(cy)) = (ssa.value(x).defining::<arith::Constant>().and_then(|c| c.as_i64()), ssa.value(y).defining::<arith::Constant>().and_then(|c| c.as_i64())) else { continue };
        if i < lead {
            if cx != cy {
                return true;
            }
        } else if (cx - cy).abs() >= vshape[i - lead] {
            return true;
        }
    }
    false
}

/// `TransferReadOp::fold`：tensor 上读刚写进去的同一块（写不越界、下标/类型/映射相同、都没遮罩）→ 写的值，
/// 中间不相交的写跳过（MLIR `foldRAW`，遮罩一致的 splat 情形未做）；其余原地折叠见 `fold_transfer`
impl<'a> Fold<'a> for vector::TransferReadOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let base_ty = ssa.value(self.base).ty();
        Shaped::tensor(base_ty).ok()?;
        let mut w = def::<vector::TransferWriteOp>(ssa, self.base)?;
        loop {
            if !out_of_bounds(&w.in_bounds) && w.indices == self.indices && ssa.value(w.value_to_store).ty() == self.vector && w.permutation_map == self.permutation_map && w.mask.is_empty() && self.mask.is_empty() {
                return value(w.value_to_store);
            }
            if ssa.value(w.value_to_store).ty() != self.vector || !disjoint_indices(ssa, &w.indices, &self.indices, ssa.cfg().interners().legacy_type(self.vector), base_ty) {
                return None;
            }
            w = def::<vector::TransferWriteOp>(ssa, w.base)?;
        }
    }

    /// 见 `fold_transfer`；再把 `memref.cast` / 可并入的 `tensor.cast` 的源直接当基址（MLIR `foldMemRefCast`、`foldTensorCast`）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        if let Some((in_bounds, mask, permutation_map)) = fold_transfer(ssa, self.base, &self.indices, &self.mask, &self.permutation_map, &self.in_bounds, ssa.cfg().interners().legacy_type(self.vector)) {
            return Some(Self { in_bounds, mask, permutation_map, ..self.clone() });
        }
        let base = super::memref::cast_source(ssa, self.base).or_else(|| super::tensor::foldable_cast_source(ssa, self.base))?;
        Some(Self { base, ..self.clone() })
    }
}

/// `TransferWriteOp::fold`：把从全零下标读出的整个 tensor 原样写回 → 那个 tensor（MLIR `foldReadInitWrite`）；
/// 写回刚从同一处读出的值 → 基址（`foldWAR`）；其余原地折叠见 `fold_transfer`
impl<'a> Fold<'a> for vector::TransferWriteOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let base_ty = ssa.value(self.base).ty();
        Shaped::tensor(base_ty).ok()?;
        let r = def::<vector::TransferReadOp>(ssa, self.value_to_store)?;
        let vty = ssa.value(self.value_to_store).ty();
        // foldReadInitWrite
        let minor = |m: Attr, base: Ty| {
            let n = base.dims().map_or(0, |d| d.len()) as u32;
            AffineMap::try_from(m).ok().is_some_and(|m| m.dims == n && m.syms == 0 && m.results.iter().enumerate().all(|(i, e)| *e == AffineExpr::Dim(n - m.results.len() as u32 + i as u32)))
        };
        let rank = AffineMap::try_from(&self.permutation_map).ok()?.results.len();
        if rank > 0
            && minor(&r.permutation_map, ssa.value(r.base).ty())
            && minor(&self.permutation_map, base_ty)
            && AffineMap::try_from(&r.permutation_map).ok()?.results.len() == rank
            && !out_of_bounds(&r.in_bounds)
            && !out_of_bounds(&self.in_bounds)
            && r.mask.is_empty()
            && self.mask.is_empty()
            && ssa.value(r.base).ty() == base_ty
            && r.vector == ssa.cfg().interners().legacy_ty(&*vty)
            && vty.dims() == base_ty.dims()
            && r.indices.iter().chain(&self.indices).all(|&v| ssa.value(v).defining::<arith::Constant>().and_then(|c| c.as_i64()) == Some(0))
        {
            return value(r.base);
        }
        // foldWAR
        if r.base == self.base && r.indices == self.indices && r.permutation_map == self.permutation_map && r.vector == ssa.cfg().interners().legacy_ty(&*vty) && r.mask.is_empty() && self.mask.is_empty() {
            return value(r.base);
        }
        None
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let vty = ssa.value(self.value_to_store).ty();
        if let Some((in_bounds, mask, permutation_map)) = fold_transfer(ssa, self.base, &self.indices, &self.mask, &self.permutation_map, &self.in_bounds, vty) {
            return Some(Self { in_bounds, mask, permutation_map, ..self.clone() });
        }
        let base = super::memref::cast_source(ssa, self.base)?;
        Some(Self { base, ..self.clone() })
    }
}
