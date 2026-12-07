//! `tensor.expand_shape` / `tensor.collapse_shape` 的规范化规则（MLIR `TensorOps.cpp` 与 `ReshapeOpsUtils`）：
//! 连续同向的重排合成一个、展开与折叠相互抵消或合成、常量 / splat / from_elements 直接换形状、吸收 `tensor.cast`

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Str, Type, ValueId};
use mlirformat::dialects::{arith, tensor};

use super::super::region_branch::Bound;
use super::bounds::{DYNAMIC, index_constant, mixed, preserves_static_information, split, tensor_shape};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ComposeExpandOfExpand);
    t.add(ComposeExpandOfCollapseOp);
    t.add(ConvertToStaticExpandShape);
    t.add(FoldExpandWithSplat);
    t.add(FoldExpandWithFromElements);
    t.add(ComposeCollapseOfCollapse);
    t.add(ComposeCollapseOfExpandOp);
    t.add(FoldCollapseWithSplat);
    t.add(FoldCollapseWithFromElements);
    t.add(FoldCollapseOfCastOp);
}

/// 重排的维分组：`[[0, 1], [2]]`
pub(super) fn groups(a: &Attribute<'_>) -> Option<Vec<Vec<usize>>> {
    let Attribute::Array(gs) = a else { return None };
    gs.iter().map(|g| g.int_values()?.into_iter().map(|i| usize::try_from(i).ok()).collect()).collect()
}

/// 维分组写回属性（与读入的一样，整数不带类型）
fn groups_attr(gs: &[Vec<usize>]) -> Attribute<'static> {
    let int = |i: usize| Attribute::Int {
        lit: Str::from(alloc::format!("{i}")),
        ty: None,
    };
    Attribute::Array(gs.iter().map(|g| Attribute::Array(g.iter().map(|&i| int(i)).collect())).collect())
}

/// 合成两层同向重排的分组（MLIR 的 `composeReassociationIndices`）
fn compose(producer: &[Vec<usize>], consumer: &[Vec<usize>]) -> Option<Vec<Vec<usize>>> {
    if producer.len() == consumer.len() {
        return None;
    }
    let (producer, consumer) = if producer.len() < consumer.len() { (consumer, producer) } else { (producer, consumer) };
    if consumer.is_empty() {
        return Some(Vec::new());
    }
    if producer.len() != consumer.iter().map(Vec::len).sum::<usize>() {
        return None;
    }
    consumer
        .iter()
        .map(|c| Some(c.iter().map(|&i| producer.get(i).cloned()).collect::<Option<Vec<_>>>()?.concat()))
        .collect()
}

/// 闭区间 `[left, right]`（MLIR 的 `ReassociationIndexRange`）
#[derive(Clone, Copy)]
struct Range {
    left: usize,
    right: usize,
}

impl Range {
    fn full(self) -> Vec<usize> {
        (self.left..=self.right).collect()
    }

    /// 与 `rhs` 不重合的下标（MLIR 的 `getNonOverlappingIndicesWith`，照抄其边界）
    fn non_overlapping(self, rhs: Range) -> Vec<usize> {
        if self.right < rhs.left {
            let mut v = self.full();
            v.extend(rhs.full());
            return v;
        }
        let mut v: Vec<usize> = (self.left.min(rhs.left)..self.left.max(rhs.left)).collect();
        let (start, end) = (self.right.min(rhs.right) + 1, self.right.max(rhs.right));
        if start < end {
            v.extend(start..=end);
        }
        v
    }
}

/// 动态目标维：从 `start` 起第一个动态源维（`greedy` 时一直吃到底；MLIR 的 `findReassociationRangeForDynamicDim`）
fn range_for_dynamic(src: &[i64], start: usize, greedy: bool) -> Option<Range> {
    let right = (start..src.len()).find(|&i| src[i] == DYNAMIC)?;
    Some(Range {
        left: start,
        right: if greedy { src.len() - 1 } else { right },
    })
}

/// 静态目标维：从 `start` 起乘积等于 `target` 的一段，遇到动态维重新开始（MLIR 的 `findReassociationRangeForSize`）
fn range_for_size(src: &[i64], start: usize, target: i64, greedy: bool) -> Option<Range> {
    let mut it = Range { left: start, right: start };
    let mut prod: i64 = 1;
    let mut found = None;
    while it.right < src.len() {
        let size = src[it.right];
        if size == DYNAMIC {
            prod = 1;
            it = Range {
                left: it.right + 1,
                right: it.right + 1,
            };
            continue;
        }
        prod = prod.saturating_mul(size);
        while prod > target && it.left != it.right {
            prod /= src[it.left];
            it.left += 1;
        }
        if prod == target {
            found = Some(it);
            break;
        }
        it.right += 1;
    }
    let mut found = found?;
    if greedy {
        it.right += 1;
        while it.right < src.len() && src[it.right] == 1 {
            found = it;
            it.right += 1;
        }
    }
    Some(found)
}

/// 从左往右给每个目标维找源维区间（MLIR 的 `findReassociationRangesForCollapse`）
fn ranges_for_collapse(src: &[i64], target: &[i64]) -> Option<Vec<Range>> {
    let mut ranges: Vec<Range> = Vec::with_capacity(target.len());
    let mut prev: Option<i64> = None;
    let mut at = 0;
    for (t, &size) in target.iter().enumerate() {
        let greedy = t == target.len() - 1;
        let r = if size == DYNAMIC {
            range_for_dynamic(src, at, greedy)?
        } else {
            range_for_size(src, at, size, greedy)?
        };
        if r.left > r.right || r.right >= src.len() {
            return None;
        }
        if r.left > at {
            if prev != Some(DYNAMIC) {
                return None;
            }
            ranges.last_mut()?.right = r.left - 1;
        }
        prev = Some(size);
        at = r.right + 1;
        ranges.push(r);
    }
    (ranges.last()?.right >= src.len() - 1).then_some(ranges)
}

/// 把 `src` 折叠成 `target` 的分组（MLIR 的 `getReassociationIndicesForCollapse`：左右各扫一遍，不一致处只能是 1）
fn collapse_groups(src: &[i64], target: &[i64]) -> Option<Vec<Vec<usize>>> {
    if src.len() <= target.len() {
        return None;
    }
    if target.is_empty() {
        return src.iter().all(|&d| d == 1 || d == DYNAMIC).then(Vec::new);
    }
    let forward = ranges_for_collapse(src, target)?;
    let (rs, rt): (Vec<i64>, Vec<i64>) = (src.iter().rev().copied().collect(), target.iter().rev().copied().collect());
    let n = src.len();
    let mut reverse: Vec<Range> = ranges_for_collapse(&rs, &rt)?
        .into_iter()
        .map(|r| Range {
            left: n - 1 - r.right,
            right: n - 1 - r.left,
        })
        .collect();
    reverse.reverse();
    if forward.len() != target.len() || reverse.len() != target.len() {
        return None;
    }
    let mut out = Vec::with_capacity(target.len());
    for (f, r) in forward.iter().zip(&reverse) {
        if f.non_overlapping(*r).iter().any(|&i| src[i] != 1) {
            return None;
        }
        out.push(f.full());
    }
    Some(out)
}

/// 新建 `tensor.expand_shape`
fn expand(rw: &mut Rewriter<'_, '_>, src: ValueId, gs: &[Vec<usize>], shape: &[Bound], result: Type<'static>, before: OpId) -> ValueId {
    let (output_shape, static_output_shape) = split(shape);
    let n = rw.create(
        &tensor::ExpandShapeOp {
            src,
            output_shape,
            reassociation: groups_attr(gs),
            static_output_shape,
            result,
            ..Default::default()
        },
        before,
    );
    rw.ssa().op_ref(n).result(0)
}

/// 新建 `tensor.collapse_shape`
fn collapse(rw: &mut Rewriter<'_, '_>, src: ValueId, gs: &[Vec<usize>], result: Type<'static>, before: OpId) -> ValueId {
    let n = rw.create(
        &tensor::CollapseShapeOp {
            src,
            reassociation: groups_attr(gs),
            result,
            ..Default::default()
        },
        before,
    );
    rw.ssa().op_ref(n).result(0)
}

/// 新建 `tensor.cast`
fn cast(rw: &mut Rewriter<'_, '_>, v: ValueId, ty: Type<'static>, before: OpId) -> ValueId {
    let c = rw.create(
        &tensor::CastOp {
            source: v,
            dest: ty,
            ..Default::default()
        },
        before,
    );
    rw.ssa().op_ref(c).result(0)
}

/// `v` 由可以并进使用者的 `tensor.cast` 得来时，cast 的源（MLIR 的 `canFoldIntoConsumerOp`）
fn consumer_cast_source(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let c = rw.ssa().value(v).defining::<tensor::CastOp>()?;
    preserves_static_information(&c.dest, rw.ssa().value(c.source).ty()).then_some(c.source)
}

/// `expand(expand(x))` → 一个 `expand`（MLIR 的 `ComposeReassociativeReshapeOps`）
struct ComposeExpandOfExpand;

impl<'a> Rule<'a> for ComposeExpandOfExpand {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.src).defining::<tensor::ExpandShapeOp>() else { return false };
        let (Some(a), Some(b)) = (groups(&inner.reassociation), groups(&r.reassociation)) else {
            return false;
        };
        let Some(gs) = compose(&a, &b) else { return false };
        let shape = mixed(&r.static_output_shape, &r.output_shape);
        let v = expand(rw, inner.src, &gs, &shape, r.result.clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// `collapse(collapse(x))` → 一个 `collapse`（MLIR 的 `ComposeReassociativeReshapeOps`）
struct ComposeCollapseOfCollapse;

impl<'a> Rule<'a> for ComposeCollapseOfCollapse {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.src).defining::<tensor::CollapseShapeOp>() else { return false };
        let (Some(a), Some(b)) = (groups(&inner.reassociation), groups(&r.reassociation)) else {
            return false;
        };
        let Some(gs) = compose(&a, &b) else { return false };
        let v = collapse(rw, inner.src, &gs, r.result.clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// `collapse(expand(x))`：按两层分组合成一个 `collapse` / `expand`，秩不变时就是 `cast`（MLIR 的 `ComposeCollapseOfExpandOp`）
struct ComposeCollapseOfExpandOp;

impl<'a> Rule<'a> for ComposeCollapseOfExpandOp {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.ssa().value(r.src).defining::<tensor::ExpandShapeOp>() else { return false };
        let src_ty = rw.ssa().value(e.src).ty().clone().into_static();
        if src_ty == r.result {
            return false;
        }
        let (Some(src), Some(res), Some(eg), Some(cg)) = (tensor_shape(&src_ty), tensor_shape(&r.result), groups(&e.reassociation), groups(&r.reassociation)) else {
            return false;
        };
        let (higher, lower) = if src.len() > res.len() { (&eg, &cg) } else { (&cg, &eg) };
        let mut at = 0;
        let mut composed = Vec::with_capacity(lower.len());
        for l in lower {
            let Some(&last) = l.last() else { return false };
            let mut ids = Vec::new();
            while at < higher.len() {
                let Some(&right) = higher[at].last() else { return false };
                if right > last {
                    return false;
                }
                ids.push(at);
                at += 1;
                if right == last {
                    break;
                }
            }
            composed.push(ids);
        }
        let v = if src.len() > res.len() {
            collapse(rw, e.src, &composed, r.result.clone(), op)
        } else if src.len() < res.len() {
            // 新的输出形状：折叠组内各大小相乘（动态的用 `arith.muli nsw`）
            let orig = mixed(&e.static_output_shape, &e.output_shape);
            let mut shape = Vec::with_capacity(cg.len());
            for g in &cg {
                let mut stat: i64 = 1;
                let mut dynamic = Vec::new();
                for &i in g {
                    let Some(&b) = orig.get(i) else { return false };
                    match b {
                        Bound::Index(k) => stat = stat.saturating_mul(k),
                        Bound::Value(v) => match rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) {
                            Some(k) => stat = stat.saturating_mul(k),
                            None => dynamic.push(v),
                        },
                    }
                }
                let Some((&first, rest)) = dynamic.split_first() else {
                    shape.push(Bound::Index(stat));
                    continue;
                };
                let mut acc = first;
                for &v in rest {
                    acc = muli_nsw(rw, acc, v, op);
                }
                if stat != 1 {
                    let c = index_constant(rw, stat, op);
                    acc = muli_nsw(rw, acc, c, op);
                }
                shape.push(Bound::Value(acc));
            }
            expand(rw, e.src, &composed, &shape, r.result.clone(), op)
        } else {
            cast(rw, e.src, r.result.clone(), op)
        };
        rw.replace(op, &[v]);
        true
    }
}

/// 新建 `arith.muli %a, %b overflow<nsw> : index`
fn muli_nsw(rw: &mut Rewriter<'_, '_>, a: ValueId, b: ValueId, before: OpId) -> ValueId {
    let n = rw.create(
        &arith::MulI {
            lhs: a,
            rhs: b,
            overflow_flags: super::arith::overflow(&["nsw"]),
            result: Type::Index,
            ..Default::default()
        },
        before,
    );
    rw.ssa().op_ref(n).result(0)
}

/// `expand(collapse(x))`：组内形状一致时合成一个 `collapse` / `expand`（MLIR 的 `ComposeExpandOfCollapseOp`）
struct ComposeExpandOfCollapseOp;

/// 每对组里把源子形状折叠成目标子形状的分组（MLIR 的 `findCollapsingReassociation`）
fn collapsing_groups(src_g: &[Vec<usize>], res_g: &[Vec<usize>], src: &[i64], res: &[i64]) -> Option<Vec<Vec<usize>>> {
    if src_g.is_empty() {
        return collapse_groups(src, res);
    }
    let dynamic = |s: &[i64]| s.iter().filter(|&&d| d == DYNAMIC).count();
    let mut out = Vec::new();
    for (sg, rg) in src_g.iter().zip(res_g) {
        let (&s0, &r0) = (sg.first()?, rg.first()?);
        let (ss, rs) = (src.get(s0..s0 + sg.len())?, res.get(r0..r0 + rg.len())?);
        if dynamic(ss) >= 2 && dynamic(rs) >= 2 {
            return None;
        }
        if ss.len() == rs.len() {
            if ss != rs {
                return None;
            }
            out.extend((0..ss.len()).map(|i| alloc::vec![s0 + i]));
            continue;
        }
        for g in collapse_groups(ss, rs)? {
            out.push(g.into_iter().map(|i| s0 + i).collect());
        }
    }
    Some(out)
}

impl<'a> Rule<'a> for ComposeExpandOfCollapseOp {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.src).defining::<tensor::CollapseShapeOp>() else { return false };
        let src_ty = rw.ssa().value(c.src).ty().clone().into_static();
        let (Some(src), Some(res), Some(cg), Some(eg)) = (tensor_shape(&src_ty), tensor_shape(&r.result), groups(&c.reassociation), groups(&r.reassociation)) else {
            return false;
        };
        if src.len() == res.len() {
            return false;
        }
        let v = if src.len() > res.len() {
            let Some(gs) = collapsing_groups(&cg, &eg, &src, &res) else { return false };
            collapse(rw, c.src, &gs, r.result.clone(), op)
        } else {
            let Some(gs) = collapsing_groups(&eg, &cg, &res, &src) else { return false };
            let shape = mixed(&r.static_output_shape, &r.output_shape);
            expand(rw, c.src, &gs, &shape, r.result.clone(), op)
        };
        rw.replace(op, &[v]);
        true
    }
}

/// `expand(cast(x))`：按 `x` 的静态维把常量输出大小并进类型，前后各插 `cast`（MLIR 的 `ConvertToStaticExpandShape`）
struct ConvertToStaticExpandShape;

impl<'a> Rule<'a> for ConvertToStaticExpandShape {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(src) = consumer_cast_source(rw, r.src) else { return false };
        let (Some(cast_src), Some(mut out), Some(gs)) = (tensor_shape(rw.ssa().value(src).ty()), tensor_shape(&r.result), groups(&r.reassociation)) else {
            return false;
        };
        let mut dynamic = Vec::new();
        let mut it = r.output_shape.iter();
        for (in_dim, g) in gs.iter().enumerate() {
            for &o in g {
                if out[o] != DYNAMIC {
                    continue;
                }
                let Some(&v) = it.next() else { return false };
                if cast_src.get(in_dim) == Some(&DYNAMIC) {
                    dynamic.push(v);
                    continue;
                }
                match rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) {
                    Some(k) => out[o] = k,
                    None => dynamic.push(v),
                }
            }
        }
        if r.output_shape.len() == dynamic.len() {
            return false;
        }
        let input: Vec<i64> = gs
            .iter()
            .map(|g| {
                let mut p: i64 = 1;
                for &o in g {
                    if out[o] == DYNAMIC {
                        return DYNAMIC;
                    }
                    p = p.saturating_mul(out[o]);
                }
                p
            })
            .collect();
        let elem = rw.ssa().value(r.src).ty().element_type().clone().into_static();
        let in_ty = Type::tensor(&input, elem.clone());
        let out_ty = Type::tensor(&out, elem);
        let mut d = dynamic.into_iter();
        let shape: Vec<Bound> = out
            .iter()
            .map(|&x| {
                if x == DYNAMIC {
                    Bound::Value(d.next().expect("动态大小个数一致"))
                } else {
                    Bound::Index(x)
                }
            })
            .collect();
        let c = cast(rw, r.src, in_ty, op);
        let e = expand(rw, c, &gs, &shape, out_ty, op);
        let v = cast(rw, e, r.result.clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// 源是静态形状的 `tensor.splat`：直接 splat 成结果类型（MLIR 的 `FoldReshapeWithSplat`）
fn reshape_splat(rw: &mut Rewriter<'_, '_>, src: ValueId, result: &Type<'static>, op: OpId) -> bool {
    let Some(s) = rw.ssa().value(src).defining::<tensor::SplatOp>() else { return false };
    if s.aggregate.element_count().is_none() {
        return false;
    }
    let n = rw.create(
        &tensor::SplatOp {
            input: s.input,
            aggregate: result.clone(),
            ..Default::default()
        },
        op,
    );
    let v = rw.ssa().op_ref(n).result(0);
    rw.replace(op, &[v]);
    true
}

/// 源是 `tensor.from_elements`、结果静态：直接按结果类型 from_elements（MLIR 的 `FoldReshapeWithFromElements`）
fn reshape_from_elements(rw: &mut Rewriter<'_, '_>, src: ValueId, result: &Type<'static>, op: OpId) -> bool {
    let Some(f) = rw.ssa().value(src).defining::<tensor::FromElementsOp>() else { return false };
    if result.element_count().is_none() {
        return false;
    }
    let n = rw.create(
        &tensor::FromElementsOp {
            elements: f.elements,
            result: result.clone(),
            ..Default::default()
        },
        op,
    );
    let v = rw.ssa().op_ref(n).result(0);
    rw.replace(op, &[v]);
    true
}

struct FoldExpandWithSplat;

impl<'a> Rule<'a> for FoldExpandWithSplat {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reshape_splat(rw, r.src, &r.result, op)
    }
}

struct FoldCollapseWithSplat;

impl<'a> Rule<'a> for FoldCollapseWithSplat {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reshape_splat(rw, r.src, &r.result, op)
    }
}

struct FoldExpandWithFromElements;

impl<'a> Rule<'a> for FoldExpandWithFromElements {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reshape_from_elements(rw, r.src, &r.result, op)
    }
}

struct FoldCollapseWithFromElements;

impl<'a> Rule<'a> for FoldCollapseWithFromElements {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reshape_from_elements(rw, r.src, &r.result, op)
    }
}

/// `collapse(cast(x))`，cast 只丢静态信息：直接折叠 `x`，结果类型变了再 `cast` 回去（MLIR 的 `FoldCollapseOfCastOp`）
struct FoldCollapseOfCastOp;

impl<'a> Rule<'a> for FoldCollapseOfCastOp {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(src) = consumer_cast_source(rw, r.src) else { return false };
        let (Some(shape), Some(gs)) = (tensor_shape(rw.ssa().value(src).ty()), groups(&r.reassociation)) else {
            return false;
        };
        // 推出的折叠类型（MLIR 的 `CollapseShapeOp::inferCollapsedType`，不带编码）
        let mut at = 0;
        let mut collapsed = Vec::with_capacity(gs.len());
        for g in &gs {
            let Some(band) = shape.get(at..at + g.len()) else { return false };
            collapsed.push(if band.contains(&DYNAMIC) { DYNAMIC } else { band.iter().product() });
            at += g.len();
        }
        let elem = rw.ssa().value(src).ty().element_type().clone().into_static();
        let ty = Type::tensor(&collapsed, elem);
        if ty == r.result {
            rw.set_operand(op, 0, src);
            return true;
        }
        let v = collapse(rw, src, &gs, ty, op);
        let v = cast(rw, v, r.result.clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::collapse_groups;

    #[test]
    fn collapse_groups_basic() {
        assert_eq!(collapse_groups(&[2, 3, 4], &[6, 4]), Some(alloc::vec![alloc::vec![0, 1], alloc::vec![2]]));
        assert_eq!(collapse_groups(&[1, 2, 1], &[2]), Some(alloc::vec![alloc::vec![0, 1, 2]]));
        assert_eq!(collapse_groups(&[2, 3], &[5]), None);
    }
}
