//! 去掉 linalg / tensor op 里长度为 1 的维（MLIR `Linalg/Transforms/DropUnitDims.cpp`，`-linalg-fold-unit-extent-dims` 用）。
//!
//! - 第一段（逐 op 一次）：`linalg.generic` 去掉单次循环（[`DropUnitDims`]）、`tensor.pad` 去掉不填充的单位维（[`DropPadUnitDims`]）
//! - 第二段（贪心）：全并行的 generic 把用到的 init 挪进输入（[`MoveInitOperandsToInput`]）；重排策略下
//!   `extract_slice` / `insert_slice` / `parallel_insert_slice` 改成降秩的（`RankReduced*`）
//!
//! 降秩的两种做法（选项 `use-rank-reducing-slices`）：重排（`collapse_shape` / `expand_shape`，缺省）或降秩切片
//! （`extract_slice` / `insert_slice`）。op 的创建顺序与上游一致。

use crate::consts::IrBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, ApInt, Attribute, Const, MemRefType, Op, OpId, Str, StridedLayout, TensorType, Ty, Type, ValueId};
use mlirformat::dialects::{arith, linalg, memref, tensor};
use mlirformat::{At, Mapping};

use super::super::region_branch::Bound;
use super::bounds::{DYNAMIC, bound_int, fold_constants, index_constant, mixed, split};
use super::tensor_reshape::groups_attr;
use super::{Rewriter, Rule, RuleTable};

/// 第一段的规则；`slices` 即 `use-rank-reducing-slices`
pub(super) fn register_drop(t: &mut RuleTable, slices: bool) {
    t.add(DropUnitDims(slices)).add(DropPadUnitDims(slices));
}

/// 第二段里本文件的规则（其余规范化规则由调用方登记）
pub(super) fn register_canonicalization(t: &mut RuleTable, slices: bool) {
    t.add(MoveInitOperandsToInput);
    if !slices {
        t.add(RankReducedExtractSlice).add(RankReducedInsertSlice).add(RankReducedParallelInsertSlice);
    }
}

// ---------------------------------------------------------------- 辅助

/// 在 `at` 建 op，取它的结果；`at` 是某 op 之后或块首时挪到新 op 之后，连续建的 op 保持次序（同 MLIR 的插入点）
fn put<'a, T: Op<'a>>(rw: &mut Rewriter<'_, 'a>, t: &T, at: &mut At) -> ValueId {
    let o = rw.create_at(t, *at);
    if matches!(at, At::After(_) | At::Start(_)) {
        *at = At::After(o);
    }
    rw.ssa().op(o).result(0)
}

/// 各维大小，动态的建 `tensor.dim` / `memref.dim`（MLIR 的 `getMixedSizes`）
fn mixed_sizes(rw: &mut Rewriter<'_, '_>, v: ValueId, at: &mut At) -> Vec<Bound> {
    let ty = rw.ty_of(v);
    let is_memref = MemRefType::try_from(&ty).is_ok();
    let mut out = Vec::new();
    for (i, d) in ty.dims().unwrap_or_default().into_iter().enumerate() {
        if d != DYNAMIC {
            out.push(Bound::Index(d));
            continue;
        }
        let k = Attribute::from(Const::int(ApInt::new(64, i as i128), Type::Index));
        let index = put(rw, &arith::Constant { value: k, result: Ty::INDEX, ..Default::default() }, at);
        let dim = if is_memref {
            put(rw, &memref::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, at)
        } else {
            put(rw, &tensor::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, at)
        };
        out.push(Bound::Value(dim));
    }
    out
}

fn has_encoding(ty: &Type<'_>) -> bool {
    TensorType::try_from(ty).is_ok() && ty.shaped().is_some_and(|s| !s.extras.is_empty())
}

/// 恒等布局的 memref（没写布局，或写了恒等 map）
fn identity_layout(m: &MemRefType<'_, '_>) -> bool {
    m.layout().is_none_or(|l| AffineMap::try_from(l).is_ok_and(|a| a.is_identity()))
}

/// 与 `ty` 同元素类型（memref 同内存空间）、形状为 `shape`、不带编码与布局的类型
fn reshaped(ty: &Type<'static>, shape: &[i64]) -> Option<Type<'static>> {
    let s = ty.shaped()?;
    let mut n = Type::tensor(shape, (*s.elem).clone());
    if let (Ok(m), Type::Shaped(ns)) = (MemRefType::try_from(ty), &mut n) {
        ns.kind = s.kind;
        ns.extras = m.memory_space().cloned().into_iter().collect();
    }
    Some(n)
}

/// 全 0 / 全 1 的静态数组
fn ones(rank: usize, k: i64) -> Attribute<'static> {
    Attribute::dense_i64(&vec![k; rank])
}

/// `operand` 收成 `target` 形状（MLIR `ControlDropUnitDims::collapseValue`）；做不了为 `None`
fn collapse_value(rw: &mut Rewriter<'_, '_>, operand: ValueId, target: &[i64], groups: &[Vec<usize>], slices: bool, before: OpId) -> Option<ValueId> {
    let ty = rw.ty_of(operand);
    if let Ok(m) = MemRefType::try_from(&ty) {
        if !identity_layout(&m) {
            return None;
        }
        if slices {
            return rank_reducing_subview(rw, operand, &ty, target, groups, before);
        }
        let result = reshaped(&ty, target)?;
        return Some(rw.create_value(&memref::CollapseShapeOp { src: operand, reassociation: groups_attr(groups), result: rw.ssa().interners().legacy_ty(&result), ..Default::default() }, before));
    }
    if TensorType::try_from(&ty).is_err() || has_encoding(&ty) {
        return None;
    }
    let result = reshaped(&ty, target)?;
    if !slices {
        return Some(rw.create_value(&tensor::CollapseShapeOp { src: operand, reassociation: groups_attr(groups), result: rw.ssa().interners().legacy_ty(&result), ..Default::default() }, before));
    }
    // 降秩的 extract_slice（MLIR `ExtractSliceOp::rankReduceIfNeeded`）
    if ty.dims().unwrap_or_default() == target {
        return Some(operand);
    }
    let rank = ty.dims().unwrap_or_default().len();
    let sizes = mixed_sizes(rw, operand, &mut At::Before(before));
    let (sizes, static_sizes) = split(&sizes);
    Some(rw.create_value(
        &tensor::ExtractSliceOp { source: operand, sizes, static_offsets: ones(rank, 0), static_sizes, static_strides: ones(rank, 1), result: rw.ssa().interners().legacy_ty(&result), ..Default::default() },
        before,
    ))
}

/// 恒等布局的 memref 降秩成 `target`：`subview` 偏移 0、步长 1，结果带保留维的步长（MLIR `SubViewOp::rankReduceIfNeeded`）
fn rank_reducing_subview(rw: &mut Rewriter<'_, '_>, operand: ValueId, ty: &Type<'static>, target: &[i64], groups: &[Vec<usize>], before: OpId) -> Option<ValueId> {
    let shape = ty.dims().unwrap_or_default();
    if shape == target {
        return Some(operand);
    }
    let rank = shape.len();
    // 恒等布局的步长：后面各维之积，遇到动态维即为动态
    let mut strides = vec![1i64; rank];
    for d in (0..rank.saturating_sub(1)).rev() {
        strides[d] = if strides[d + 1] == DYNAMIC || shape[d + 1] == DYNAMIC { DYNAMIC } else { strides[d + 1] * shape[d + 1] };
    }
    // 每组保留第一个非 1 的维，全是 1 时保留最后一维
    let kept: Vec<usize> = groups.iter().map(|g| g.iter().copied().find(|&d| shape[d] != 1).unwrap_or(*g.last().expect("组非空"))).collect();
    let layout = Attribute::from(StridedLayout { strides: kept.iter().map(|&d| strides[d]).collect(), offset: 0 });
    let mut result = reshaped(ty, target)?;
    if let Type::Shaped(s) = &mut result {
        s.extras.insert(0, layout);
    }
    let sizes = mixed_sizes(rw, operand, &mut At::Before(before));
    let (sizes, static_sizes) = split(&sizes);
    Some(rw.create_value(
        &memref::SubViewOp { source: operand, sizes, static_offsets: ones(rank, 0), static_sizes, static_strides: ones(rank, 1), result: rw.ssa().interners().legacy_ty(&result), ..Default::default() },
        before,
    ))
}

/// 新建 `tensor.expand_shape`，各维大小照源推（MLIR 的 `ExpandShapeOp` 由结果类型推 `output_shape` 的构造）
fn expand_shape(rw: &mut Rewriter<'_, '_>, src: ValueId, result: Type<'static>, groups: &[Vec<usize>], before: OpId) -> ValueId {
    let src_sizes = mixed_sizes(rw, src, &mut At::Before(before));
    let out = result.dims().unwrap_or_default();
    let mut shape = vec![Bound::Index(1); out.len()];
    for (g, dims) in groups.iter().enumerate() {
        for &d in dims {
            shape[d] = if out[d] == DYNAMIC { src_sizes[g] } else { Bound::Index(out[d]) };
        }
    }
    let (output_shape, static_output_shape) = split(&shape);
    rw.create_value(&tensor::ExpandShapeOp { src, output_shape, reassociation: groups_attr(groups), static_output_shape, result: rw.ssa().interners().legacy_ty(&result), ..Default::default() }, before)
}

/// 结果放回原形状（MLIR `ControlDropUnitDims::expandValue`）
fn expand_value(rw: &mut Rewriter<'_, '_>, result: ValueId, orig_dest: ValueId, groups: &[Vec<usize>], slices: bool, before: OpId) -> Option<ValueId> {
    let orig = rw.ty_of(orig_dest);
    if has_encoding(&orig) {
        return None;
    }
    if slices {
        let rank = orig.dims().unwrap_or_default().len();
        let sizes = mixed_sizes(rw, orig_dest, &mut At::Before(before));
        let (sizes, static_sizes) = split(&sizes);
        return Some(rw.create_value(
            &tensor::InsertSliceOp { source: result, dest: orig_dest, sizes, static_offsets: ones(rank, 0), static_sizes, static_strides: ones(rank, 1), result: rw.ssa().interners().legacy_ty(&orig), ..Default::default() },
            before,
        ));
    }
    Some(expand_shape(rw, result, orig, groups, before))
}

/// 去掉单位维后的分组：每组一个非单位维，前导的单位维并入第一组，其后的并入前一组
fn unit_groups(rank: usize, is_unit: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut group = Vec::new();
    let mut d = 0;
    while d < rank && is_unit(d) {
        group.push(d);
        d += 1;
    }
    while d < rank {
        group.push(d);
        d += 1;
        while d < rank && is_unit(d) {
            group.push(d);
            d += 1;
        }
        out.push(core::mem::take(&mut group));
    }
    out
}

// ---- affine map 小工具（同上游） ----

/// `inversePermutation`：每个维取第一个恰为该维的结果；有维没出现就是 `None`
pub(crate) fn inverse_permutation(m: &AffineMap) -> Option<AffineMap> {
    if m.dims == 0 && m.syms == 0 && m.results.is_empty() {
        return Some(m.clone());
    }
    let mut exprs: Vec<Option<AffineExpr>> = vec![None; m.dims as usize];
    for (i, r) in m.results.iter().enumerate() {
        if let AffineExpr::Dim(d) = r {
            let slot = &mut exprs[*d as usize];
            if slot.is_none() {
                *slot = Some(AffineExpr::Dim(i as u32));
            }
        }
    }
    let seen: Vec<AffineExpr> = exprs.into_iter().flatten().collect();
    (seen.len() == (m.dims + m.syms) as usize).then(|| AffineMap { dims: m.results.len() as u32, syms: 0, results: seen })
}

/// `concatAffineMaps`：结果依次拼起来，维数取最大
pub(crate) fn concat_maps(maps: &[AffineMap]) -> AffineMap {
    let dims = maps.iter().map(|m| m.dims).max().unwrap_or(0);
    let syms = maps.iter().map(|m| m.syms).max().unwrap_or(0);
    AffineMap { dims, syms, results: maps.iter().flat_map(|m| m.results.iter().cloned()).collect() }
}

// ---------------------------------------------------------------- linalg.generic

/// `linalg.generic` 去掉单次循环，操作数相应收秩，结果放回原形状
struct DropUnitDims(bool);

impl<'a> Rule<'a> for DropUnitDims {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let slices = self.0;
        let Some(maps) = linalg::NamedParts::maps_of(&g.indexing_maps) else { return false };
        let Attribute::Array(iterators) = &g.iterator_types else { return false };
        let operands: Vec<ValueId> = g.inputs.iter().chain(&g.outputs).copied().collect();
        if maps.is_empty() || maps.len() != operands.len() {
            return false;
        }
        // 1. 单次的循环：逆置换里由单位维取得的循环
        let Some(inverted) = inverse_permutation(&concat_maps(&maps)) else { return false };
        let shapes: Vec<Vec<i64>> = operands.iter().map(|&v| rw.ssa().value(v).ty().dims().unwrap_or_default()).collect();
        let all: Vec<i64> = shapes.iter().flatten().copied().collect();
        let num_loops = iterators.len();
        let mut unit = vec![false; num_loops];
        for (i, e) in inverted.results.iter().enumerate() {
            if let AffineExpr::Dim(p) = e
                && all.get(*p as usize) == Some(&1)
                && i < num_loops
            {
                unit[i] = true;
            }
        }
        // 2. 新的循环
        let mut old_to_new = vec![None; num_loops];
        let mut repl = Vec::new();
        let mut new_dims = 0u32;
        for (i, &u) in unit.iter().enumerate() {
            if u {
                repl.push(AffineExpr::Const(0));
            } else {
                old_to_new[i] = Some(new_dims);
                repl.push(AffineExpr::Dim(new_dims));
                new_dims += 1;
            }
        }
        // 3. 各操作数的新 map、目标形状、分组
        let mut new_maps = Vec::new();
        let mut groups = Vec::new();
        let mut targets = Vec::new();
        let mut collapsed = Vec::new();
        for (m, shape) in maps.iter().zip(&shapes) {
            let syms: Vec<AffineExpr> = (0..m.syms).map(AffineExpr::Sym).collect();
            let is_unit = |d: usize| match &m.results[d] {
                AffineExpr::Dim(p) => old_to_new[*p as usize].is_none() && shape[d] == 1,
                e => shape[d] == 1 && matches!(e.replace(&repl, &syms), AffineExpr::Const(0)),
            };
            let gs = unit_groups(shape.len(), is_unit);
            let mut exprs = Vec::new();
            let mut target = Vec::new();
            for gr in &gs {
                let d = *gr.iter().find(|&&d| !is_unit(d)).expect("每组一个非单位维");
                exprs.push(m.results[d].replace(&repl, &syms));
                target.push(shape[d]);
            }
            let nm = AffineMap { dims: new_dims, syms: m.syms, results: exprs };
            collapsed.push(nm.results.len() != m.results.len());
            new_maps.push(nm);
            groups.push(gs);
            targets.push(target);
        }
        if new_maps == maps || inverse_permutation(&concat_maps(&new_maps)).is_none() {
            return false;
        }
        // 4. 收秩各操作数
        let mut new_operands = Vec::new();
        for (i, &v) in operands.iter().enumerate() {
            if !collapsed[i] {
                new_operands.push(v);
                continue;
            }
            let Some(c) = collapse_value(rw, v, &targets[i], &groups[i], slices, op) else { return false };
            new_operands.push(c);
        }
        // 5. 新的 generic
        let n_in = g.inputs.len();
        let new_iters: Vec<Attribute<'static>> = iterators.iter().enumerate().filter(|(i, _)| !unit[*i]).map(|(_, a)| a.clone()).collect();
        let outputs = new_operands[n_in..].to_vec();
        let result_tensors: Vec<Ty> = outputs.iter().take(g.result_tensors.len()).map(|&v| rw.ssa().interners().legacy_ty(rw.ssa().value(v).ty())).collect();
        let ng = linalg::Generic {
            inputs: new_operands[..n_in].to_vec(),
            outputs,
            indexing_maps: Attribute::Array(new_maps.iter().map(Attribute::from).collect()),
            iterator_types: Attribute::Array(new_iters),
            result_tensors,
            ..Default::default()
        };
        let new = rw.create(&ng, op);
        let (src, dst) = (rw.ssa().op(op).region(0), rw.ssa().op(new).region(0));
        rw.clone_region(src, dst, &mut Mapping::new());
        replace_unit_dim_index_ops(rw, new, &unit);
        // 6. 结果放回原形状
        let results = rw.ssa().op(new).results().to_vec();
        let mut replacements = Vec::new();
        for (i, r) in results.into_iter().enumerate() {
            let k = n_in + i;
            if !collapsed[k] {
                replacements.push(r);
                continue;
            }
            let Some(e) = expand_value(rw, r, g.outputs[i], &groups[k], slices, op) else { return false };
            replacements.push(e);
        }
        rw.replace(op, &replacements);
        true
    }
}

/// 新 generic 体内的 `linalg.index`：去掉的维换成 0，其余的维号前移
fn replace_unit_dim_index_ops(rw: &mut Rewriter<'_, '_>, generic: OpId, unit: &[bool]) {
    let region = rw.ssa().op(generic).region(0);
    let Some(&block) = rw.ssa().region(region).blocks().first() else { return };
    let ops: Vec<OpId> = rw.ssa().block(block).ops().collect();
    for o in ops {
        let Some(ix) = rw.ssa().op(o).get::<linalg::IndexOp>() else { continue };
        let Some(dim) = ix.dim.as_i64() else { continue };
        let dim = dim as usize;
        if unit.get(dim) == Some(&true) {
            let zero = index_constant(rw, 0, o);
            rw.replace(o, &[zero]);
            continue;
        }
        let dropped = unit.iter().take(dim).filter(|&&u| u).count();
        if dropped != 0 {
            let dim = Attribute::of_int((dim - dropped) as i128, Type::int(64));
            let n = rw.create_value(&linalg::IndexOp { dim, result: Ty::INDEX, ..Default::default() }, o);
            rw.replace(o, &[n]);
        }
    }
}

// ---------------------------------------------------------------- tensor.pad

/// `tensor.pad` 去掉两边都不填充的单位维（填充值须是常量或定义在 pad 外）
struct DropPadUnitDims(bool);

impl<'a> Rule<'a> for DropPadUnitDims {
    type Root = tensor::PadOp;

    fn rewrite(&self, p: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let slices = self.0;
        let src_ty = rw.ty_of(p.source);
        if has_encoding(&src_ty) {
            return false;
        }
        let Some(pad_value) = constant_padding_value(rw, p) else { return false };
        let src_shape = src_ty.dims().unwrap_or_default();
        let res_shape = rw.ssa().interners().legacy_type(p.result).dims().unwrap_or_default();
        let low = mixed(&p.static_low, &p.low);
        let high = mixed(&p.static_high, &p.high);
        let rank = src_shape.len();
        let zero = |rw: &Rewriter<'_, '_>, b: Bound| bound_int(rw, b) == Some(0);
        let mut unit = vec![false; rank];
        let (mut new_shape, mut new_res, mut new_low, mut new_high) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for d in 0..rank {
            if src_shape[d] == 1 && zero(rw, low[d]) && zero(rw, high[d]) {
                unit[d] = true;
            } else {
                new_shape.push(src_shape[d]);
                new_res.push(res_shape[d]);
                new_low.push(low[d]);
                new_high.push(high[d]);
            }
        }
        if !unit.contains(&true) {
            return false;
        }
        let groups = unit_groups(rank, |d| unit[d]);
        let Some(source) = collapse_value(rw, p.source, &new_shape, &groups, slices, op) else { return false };
        let Some(result) = reshaped(rw.ssa().interners().legacy_type(p.result), &new_res) else { return false };
        // 建 op 时常量值记成静态的（MLIR `dispatchIndexOpFoldResults`）
        fold_constants(rw, &mut new_low, false, false);
        fold_constants(rw, &mut new_high, false, false);
        let (low_v, static_low) = split(&new_low);
        let (high_v, static_high) = split(&new_high);
        let pad = tensor::PadOp { source, low: low_v, high: high_v, static_low, static_high, nofold: p.nofold, result: rw.ssa().interners().legacy_ty(&result), ..Default::default() };
        let new = rw.create(&pad, op);
        let region = rw.ssa().op(new).region(0);
        let block = rw.add_block(region);
        for _ in 0..new_res.len() {
            rw.add_arg(block, mlircontext::Ty::INDEX);
        }
        rw.create_at(&tensor::YieldOp { value: pad_value, ..Default::default() }, At::End(block));
        let new_result = rw.ssa().op(new).result(0);
        let dest = if slices {
            let elem = rw.ssa().interners().legacy_type(p.result).element_type().clone();
            let mut sizes = Vec::new();
            let mut n_unit = 0;
            for d in 0..rank {
                if unit[d] {
                    sizes.push(Bound::Index(1));
                    n_unit += 1;
                    continue;
                }
                let k = d - n_unit;
                if new_res[k] == DYNAMIC {
                    let index = index_constant(rw, k as i64, op);
                    sizes.push(Bound::Value(rw.create_value(&tensor::DimOp { source: new_result, index, result: Ty::INDEX, ..Default::default() }, op)));
                } else {
                    sizes.push(Bound::Index(new_res[k]));
                }
            }
            let shape: Vec<i64> = sizes.iter().map(|b| if let Bound::Index(k) = b { *k } else { DYNAMIC }).collect();
            let dynamic_sizes: Vec<ValueId> = sizes.iter().filter_map(|b| if let Bound::Value(v) = b { Some(*v) } else { None }).collect();
            rw.create_value(&tensor::EmptyOp { dynamic_sizes, result: rw.ssa().interners().legacy_ty(&Type::tensor(&shape, elem)), ..Default::default() }, op)
        } else {
            rw.ssa().op(op).result(0)
        };
        let Some(expanded) = expand_value(rw, new_result, dest, &groups, slices, op) else { return false };
        rw.replace(op, &[expanded]);
        true
    }
}

/// pad 的填充值：常量，或定义在 pad 外的值（MLIR `PadOp::getConstantPaddingValue`）
fn constant_padding_value(rw: &Rewriter<'_, '_>, p: &tensor::PadOp) -> Option<ValueId> {
    let &block = rw.ssa().region(p.region).blocks().first()?;
    let last = rw.ssa().block(block).ops().last()?;
    let y = rw.ssa().op(last).get::<tensor::YieldOp>()?;
    let v = y.value;
    if rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), v).is_some() {
        return Some(v);
    }
    let inside = match rw.ssa().value(v).defining_op() {
        Some(d) => rw.ssa().op(d).parent_block() == Some(block),
        None => rw.ssa().block(block).args().contains(&v),
    };
    (!inside).then_some(v)
}

// ---------------------------------------------------------------- 第二段

/// 全并行的 generic：用到的 init 挪进输入，init 换成同形状的 `tensor.empty`
struct MoveInitOperandsToInput;

impl<'a> Rule<'a> for MoveInitOperandsToInput {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if g.inputs.iter().chain(&g.outputs).any(|&v| MemRefType::try_from(rw.ssa().value(v).ty()).is_ok()) {
            return false;
        }
        let Some(names) = g.iterator_names() else { return false };
        if names.iter().any(|n| n != "parallel") {
            return false;
        }
        let Some(maps) = linalg::NamedParts::maps_of(&g.indexing_maps) else { return false };
        let Some(&block) = rw.ssa().region(g.region).blocks().first() else { return false };
        let args = rw.ssa().block(block).args().to_vec();
        let n_in = g.inputs.len();
        let candidates: Vec<usize> = (0..g.outputs.len()).filter(|&i| !rw.ssa().value(args[n_in + i]).uses().is_empty()).collect();
        if candidates.is_empty() {
            return false;
        }
        let mut inputs = g.inputs.clone();
        let mut new_maps: Vec<AffineMap> = maps[..n_in].to_vec();
        for &i in &candidates {
            inputs.push(g.outputs[i]);
            new_maps.push(maps[n_in + i].clone());
        }
        new_maps.extend(maps[n_in..].iter().cloned());
        let mut outputs = g.outputs.clone();
        for &i in &candidates {
            let v = g.outputs[i];
            // 插在值的定义之后（块参数则在块首）
            let mut at = match rw.ssa().value(v).defining_op() {
                Some(d) => At::After(d),
                None => At::Start(rw.ssa().value(v).block().expect("块参数属于某块")),
            };
            let sizes = mixed_sizes(rw, v, &mut at);
            let ty = rw.ty_of(v);
            let dynamic_sizes: Vec<ValueId> = sizes.iter().filter_map(|b| if let Bound::Value(x) = b { Some(*x) } else { None }).collect();
            let shape: Vec<i64> = ty.dims().unwrap_or_default();
            let result = rw.ssa().interners().legacy_ty(&Type::tensor(&shape, ty.element_type().clone()));
            outputs[i] = put(rw, &tensor::EmptyOp { dynamic_sizes, result, ..Default::default() }, &mut at);
        }
        let ng = linalg::Generic {
            inputs,
            outputs,
            indexing_maps: Attribute::Array(new_maps.iter().map(Attribute::from).collect()),
            iterator_types: g.iterator_types.clone(),
            doc: g.doc.clone(),
            library_call: g.library_call.clone(),
            result_tensors: g.result_tensors.clone(),
            ..Default::default()
        };
        let new = rw.create(&ng, op);
        let region = rw.ssa().op(new).region(0);
        let nb = rw.add_block(region);
        let mut map = Mapping::new();
        for &a in &args[..n_in] {
            let t = rw.ty_of(a);
            let h_ty = rw.ssa().interners().legacy_ty(&t);
            let x = rw.add_arg(nb, h_ty);
            map.map_value(a, x);
        }
        for &i in &candidates {
            let a = args[n_in + i];
            let t = rw.ty_of(a);
            let h_ty = rw.ssa().interners().legacy_ty(&t);
            let x = rw.add_arg(nb, h_ty);
            map.map_value(a, x);
        }
        for i in 0..g.outputs.len() {
            let a = args[n_in + i];
            let t = rw.ty_of(a);
            let h_ty = rw.ssa().interners().legacy_ty(&t);
            let x = rw.add_arg(nb, h_ty);
            if !candidates.contains(&i) {
                map.map_value(a, x);
            }
        }
        let body: Vec<OpId> = rw.ssa().block(block).ops().collect();
        for o in body {
            rw.clone(o, &mut map, At::End(nb));
        }
        let results = rw.ssa().op(new).results().to_vec();
        rw.replace(op, &results);
        true
    }
}

/// 去掉静态单位维的分组（MLIR `getReassociationMapForFoldingUnitDims`）：全是单位维时为空（收成零秩）
fn folding_unit_dims(shape: &[i64]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut cur = Vec::new();
    for (d, &s) in shape.iter().enumerate() {
        cur.push(d);
        if s == 1 {
            continue;
        }
        out.push(core::mem::take(&mut cur));
    }
    if !cur.is_empty()
        && let Some(last) = out.last_mut()
    {
        last.extend(cur);
    }
    out
}

/// 降秩的切片类型：从前往后去掉 `drop` 个单位维（MLIR `inferCanonicalRankReducedResultType`）
fn rank_reduced(shape: &[i64], drop: usize, elem: Type<'static>) -> Type<'static> {
    let mut left = drop;
    let kept: Vec<i64> = shape
        .iter()
        .copied()
        .filter(|&s| {
            if s == 1 && left > 0 {
                left -= 1;
                false
            } else {
                true
            }
        })
        .collect();
    Type::tensor(&kept, elem)
}

/// `extract_slice` 改成降秩的，再 `expand_shape` 回原类型
struct RankReducedExtractSlice;

impl<'a> Rule<'a> for RankReducedExtractSlice {
    type Root = tensor::ExtractSliceOp;

    fn rewrite(&self, s: &tensor::ExtractSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let shape = rw.ssa().interners().legacy_type(s.result).dims().unwrap_or_default();
        let groups = folding_unit_dims(&shape);
        if groups.len() == shape.len() || (groups.is_empty() && shape.is_empty()) {
            return false;
        }
        // 推出的结果形状（静态大小）去掉单位维到组数
        let sizes = mixed(&s.static_sizes, &s.sizes);
        let inferred: Vec<i64> = sizes.iter().map(|b| if let Bound::Index(k) = b { *k } else { DYNAMIC }).collect();
        let reduced = rank_reduced(&inferred, inferred.len() - groups.len(), rw.ssa().interners().legacy_type(s.result).element_type().clone());
        let slice = tensor::ExtractSliceOp { result: rw.ssa().interners().legacy_ty(&reduced), ..s.clone() };
        let new = rw.create_value(&slice, op);
        let e = expand_shape(rw, new, rw.ssa().interners().legacy_type(s.result).clone(), &groups, op);
        rw.replace(op, &[e]);
        true
    }
}

/// `insert_slice` 的源先 `collapse_shape` 去掉单位维
struct RankReducedInsertSlice;

impl<'a> Rule<'a> for RankReducedInsertSlice {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, s: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(src) = collapse_source(rw, s.source, op) else { return false };
        let new = tensor::InsertSliceOp { source: src, ..s.clone() };
        rw.replace_with(op, &new)
    }
}

/// `parallel_insert_slice` 同上，`collapse_shape` 放在所在的并行合并 op 之前
struct RankReducedParallelInsertSlice;

impl<'a> Rule<'a> for RankReducedParallelInsertSlice {
    type Root = tensor::ParallelInsertSliceOp;

    fn rewrite(&self, s: &tensor::ParallelInsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(parent) = rw.ssa().op(op).parent_op() else { return false };
        let Some(src) = collapse_source(rw, s.source, parent) else { return false };
        rw.update(op, &tensor::ParallelInsertSliceOp { source: src, ..s.clone() })
    }
}

/// 源有静态单位维时 `collapse_shape` 去掉（结果类型由分组推）
fn collapse_source(rw: &mut Rewriter<'_, '_>, source: ValueId, before: OpId) -> Option<ValueId> {
    let ty = rw.ty_of(source);
    let shape = ty.dims().unwrap_or_default();
    let groups = folding_unit_dims(&shape);
    if groups.len() == shape.len() {
        return None;
    }
    let collapsed: Vec<i64> = groups.iter().map(|g| g.iter().try_fold(1i64, |acc, &d| if shape[d] == DYNAMIC { None } else { Some(acc * shape[d]) }).unwrap_or(DYNAMIC)).collect();
    let result = super::bounds::tensor_like(&ty, &collapsed, true)?;
    Some(rw.create_value(&tensor::CollapseShapeOp { src: source, reassociation: groups_attr(&groups), result: rw.ssa().interners().legacy_ty(&result), ..Default::default() }, before))
}
