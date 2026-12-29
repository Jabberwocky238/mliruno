//! linalg 方言的规范化规则（MLIR `LinalgOps.cpp`）：
//!
//! - `linalg.copy` 输入就是输出时：缓冲区语义下删掉，张量语义下换成输入（`EraseSelfCopy`）；
//! - `collapse_shape` / `expand_shape` 的源是 `linalg.fill`：先重排 init 再填（`FoldFillWithTensorReshape`）；
//! - `tensor.extract` 取 `linalg.fill` 的结果：就是填充值（`FoldFillWithTensorExtract`）；
//! - `tensor.pad` 的源是填同一个值的 fill：在 pad 结果形状上直接填（`FoldFillWithPad`）；`tensor.insert_slice` 把 pad 插进
//!   同值的 fill（中间隔着不相交的 insert_slice 也行）：插 pad 的源、偏移加上低侧填充（`FoldInsertPadIntoFill`）；
//! - `linalg.copy` / `linalg.transpose` 的输入是 fill：直接填（`FoldFillWithCopy`、`FoldFillWithTranspose`），
//!   `tensor.concat` 的各输入是同值的 fill：先拼 init 再填（`FoldConcatsOfFill`）；
//! - `linalg.transpose`：恒等排列（张量）就是输入（`TransposeOp::fold`）、两次合成一次、splat 常量直接换成常量、
//!   与前面的 broadcast 交换次序（`FoldTransposeWithTranspose`、`FoldTransposeSplatConstant`、`SwapTransposeWithBroadcast`）；
//! - `linalg.broadcast`：两次合成一次、splat 常量直接换成常量（`FoldBroadcasts`、`FoldBroadcastSplatConstant`）；
//! - `linalg.generic` / `linalg.broadcast` 各 map 相同、函数体只交出块参数：就是对应的操作数（`EraseIdentityLinalgOp`）；
//! - `linalg.index` 取单次循环的维：0（`IndexOp::fold`）；
//! - `linalg.generic` 由别的操作数推出动态维的静态大小：加 `tensor.cast` 补成静态（`InferStaticShapeOfOperands`）；
//! - 结构化 op 的结果被 cast 成更静态的类型：先 cast init（`FoldTensorCastConsumerOp`）；操作数是更静态的值 cast 来的：
//!   直接用 cast 的源（tensor 方言的 `FoldTensorCastProducerOp`，这里只管 linalg 结构化 op）。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{ConstQuery, Shaped};
use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{AffineExpr, AffineMap, Const};
use mlirformat::dialects::linalg::{self, NamedParts, NamedStructured};
use mlirformat::dialects::{arith, tensor};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use super::bounds::{DYNAMIC, preserves_static_information, tensor_like, tensor_shape};
use super::{Rewriter, Rule, RuleTable};
use crate::GeneralizeTable;
use crate::passes::{ComposedApply, NamedOps, Ofr, Reifier, upstream_named};

pub(super) fn register(t: &mut RuleTable) {
    t.add(EraseSelfCopy);
    register_fill(t);
    t.add(TransposeIdentity).add(FoldTransposeWithTranspose).add(FoldTransposeSplatConstant).add(SwapTransposeWithBroadcast);
    t.add(FoldBroadcasts).add(FoldBroadcastSplatConstant).add(EraseIdentityBroadcast);
    t.add(EraseIdentityGeneric).add(FoldUnitIndex).add(InferStaticShapeOfOperands);
    t.add(FoldTensorCastConsumerOp(GeneralizeTable::upstream())).add(FoldTensorCastProducerOp(GeneralizeTable::upstream()));
    upstream_named(&mut NamedRules(t));
}

/// 按命名 op 登记的规则（MLIR 里对 `LinalgOp` 接口的 pattern）
struct NamedRules<'t>(&'t mut RuleTable);

impl NamedOps for NamedRules<'_> {
    fn named<T: for<'a> mlircontext::Op + NamedStructured + 'static>(&mut self) {
        self.0.add(InferStaticShapeOfNamed::<T>(core::marker::PhantomData));
    }
}

/// `linalg.fill` 的规范化规则（MLIR `FillOp::getCanonicalizationPatterns` 里已实现的部分）
pub(super) fn register_fill(t: &mut RuleTable) {
    t.add(FoldFillWithCollapse).add(FoldFillWithExpand).add(FoldFillWithTensorExtract);
    t.add(FoldFillWithCopy).add(FoldFillWithTranspose).add(FoldConcatsOfFill).add(FoldFillWithPad).add(FoldInsertPadIntoFill);
}

/// `v` 由 `linalg.fill` 给出时取（填充值, init）
fn fill_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(ValueId, ValueId)> {
    let f = rw.ssa().value(v).defining_op().and_then(|d| rw.ssa().op(d).get::<linalg::Fill>())?;
    let p = f.parts(rw.ssa());
    Some((*p.inputs.first()?, *p.outputs.first()?))
}

/// 重排后的 init 上新建 `linalg.fill` 替换重排
fn refill<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, value: ValueId, init: ValueId) -> bool {
    let ty = rw.ssa().value(init).ty();
    rw.replace_with(op, &linalg::Fill { inputs: vec![value], outputs: vec![init], result_tensors: vec![ty], ..Default::default() })
}

struct FoldFillWithCollapse;

impl<'a> Rule<'a> for FoldFillWithCollapse {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, init)) = fill_of(rw, r.src) else { return false };
        let new_init = rw.create_value(&tensor::CollapseShapeOp { src: init, ..r.clone() }, op);
        refill(rw, op, value, new_init)
    }
}

struct FoldFillWithExpand;

impl<'a> Rule<'a> for FoldFillWithExpand {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, init)) = fill_of(rw, r.src) else { return false };
        let new_init = rw.create_value(&tensor::ExpandShapeOp { src: init, ..r.clone() }, op);
        refill(rw, op, value, new_init)
    }
}

struct FoldFillWithTensorExtract;

impl<'a> Rule<'a> for FoldFillWithTensorExtract {
    type Root = tensor::ExtractOp;

    fn rewrite(&self, r: &tensor::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, _)) = fill_of(rw, r.tensor) else { return false };
        rw.replace(op, &[value]);
        true
    }
}

struct EraseSelfCopy;

impl<'a> Rule<'a> for EraseSelfCopy {
    type Root = linalg::Copy;

    fn rewrite(&self, r: &linalg::Copy, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (inputs, outputs, tensors) = {
            let p = r.parts(rw.ssa());
            (p.inputs.to_vec(), p.outputs.to_vec(), !p.result_tensors.is_empty())
        };
        if inputs != outputs {
            return false;
        }
        if tensors {
            rw.replace(op, &inputs);
        } else {
            rw.erase(op);
        }
        true
    }
}

// ---------------------------------------------------------------- fill 与 copy / transpose / concat

struct FoldFillWithCopy;

impl<'a> Rule<'a> for FoldFillWithCopy {
    type Root = linalg::Copy;

    fn rewrite(&self, r: &linalg::Copy, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (input, output, results) = {
            let p = r.parts(rw.ssa());
            let (Some(&i), Some(&o)) = (p.inputs.first(), p.outputs.first()) else { return false };
            (i, o, p.result_tensors.to_vec())
        };
        if let Some((value, _)) = fill_of(rw, input) {
            return rw.replace_with(op, &linalg::Fill { inputs: vec![value], outputs: vec![output], result_tensors: results, ..Default::default() });
        }
        if let Some((_, init)) = fill_of(rw, output) {
            return rw.replace_with(op, &linalg::Copy { inputs: vec![input], outputs: vec![init], result_tensors: results, ..Default::default() });
        }
        false
    }
}

struct FoldFillWithTranspose;

impl<'a> Rule<'a> for FoldFillWithTranspose {
    type Root = linalg::Transpose;

    fn rewrite(&self, r: &linalg::Transpose, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, _)) = fill_of(rw, r.input) else { return false };
        rw.replace_with(op, &linalg::Fill { inputs: vec![value], outputs: vec![r.init], result_tensors: r.result.clone(), ..Default::default() })
    }
}

struct FoldConcatsOfFill;

impl<'a> Rule<'a> for FoldConcatsOfFill {
    type Root = tensor::ConcatOp;

    fn rewrite(&self, r: &tensor::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((first, _)) = r.inputs.first().and_then(|&v| fill_of(rw, v)) else { return false };
        let mut outs = Vec::new();
        for &v in &r.inputs {
            match fill_of(rw, v) {
                Some((x, init)) if x == first || same_constant(rw, x, first) => outs.push(init),
                _ => return false,
            }
        }
        let concat = rw.create_value(&tensor::ConcatOp { inputs: outs, ..r.clone() }, op);
        refill(rw, op, first, concat)
    }
}

/// 两个值是同一个常量（上游 `getAsOpFoldResult` 比较属性）
fn same_constant(rw: &Rewriter<'_, '_>, a: ValueId, b: ValueId) -> bool {
    let f = rw.behaviors().fold();
    match (f.constant_attr(rw.ctx(), rw.ssa(), a), f.constant_attr(rw.ctx(), rw.ssa(), b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

// ---------------------------------------------------------------- transpose / broadcast

fn dense(ctx: &Context, a: Attr) -> Vec<i64> {
    Const::ints_of(ctx, a).unwrap_or_default()
}

fn dense_attr(ctx: &Context, v: &[i64]) -> Attr {
    ctx.dense_array(64, &v[..])
}

fn is_tensor(ctx: &Context, t: Ty) -> bool {
    Shaped::tensor(t, ctx).is_some()
}

/// 新建 transpose / broadcast 的函数体：只交出输入的元素
fn yield_input_body(rw: &mut Rewriter<'_, '_>, op: OpId, input: ValueId, init: ValueId) {
    let ctx = rw.ctx();
    let r = rw.ssa().op(op).regions()[0];
    let ein = ctx.elem(rw.ssa().value(input).ty()).clone();
    let eout = ctx.elem(rw.ssa().value(init).ty()).clone();
    let b = rw.add_block(r);
    let h_ty = ein;
    let x = rw.add_arg(b, h_ty);
    let h_ty = eout;
    rw.add_arg(b, h_ty);
    rw.create_at(&linalg::Yield { values: vec![x], ..Default::default() }, At::End(b));
}

/// 张量语义下恒等排列（含一维）的 transpose 就是输入（`TransposeOp::fold`）
struct TransposeIdentity;

impl<'a> Rule<'a> for TransposeIdentity {
    type Root = linalg::Transpose;

    fn rewrite(&self, r: &linalg::Transpose, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !is_tensor(ctx, rw.ssa().value(r.input).ty()) || dense(ctx, r.permutation).iter().enumerate().any(|(i, &p)| p != i as i64) {
            return false;
        }
        rw.replace(op, &[r.input]);
        true
    }
}

struct FoldTransposeWithTranspose;

impl<'a> Rule<'a> for FoldTransposeWithTranspose {
    type Root = linalg::Transpose;

    fn rewrite(&self, r: &linalg::Transpose, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(def) = rw.ssa().value(r.input).defining::<linalg::Transpose>() else { return false };
        let (dp, p) = (dense(ctx, def.permutation), dense(ctx, r.permutation));
        let Some(folded) = p.iter().map(|&i| dp.get(i as usize).copied()).collect::<Option<Vec<i64>>>() else { return false };
        let new = linalg::Transpose { input: def.input, permutation: dense_attr(ctx, &folded), ..r.clone() };
        rw.update(op, &new)
    }
}

struct FoldTransposeSplatConstant;

impl<'a> Rule<'a> for FoldTransposeSplatConstant {
    type Root = linalg::Transpose;

    fn rewrite(&self, r: &linalg::Transpose, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let [ty] = &r.result[..] else { return false };
        let Some(s) = rw.ssa().const_splat(r.input) else { return false };
        let ty = ty.clone();
        rw.replace_with(op, &arith::Constant { value: Const::splat(s, ty.clone()).into_attr(ctx), result: ty, ..Default::default() })
    }
}

/// transpose(broadcast(x)) → broadcast(transpose(x))
struct SwapTransposeWithBroadcast;

impl<'a> Rule<'a> for SwapTransposeWithBroadcast {
    type Root = linalg::Transpose;

    fn rewrite(&self, r: &linalg::Transpose, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(b) = rw.ssa().value(r.input).defining::<linalg::Broadcast>() else { return false };
        if rw.ssa().value(r.input).uses().len() != 1 || r.result.len() != 1 {
            return false;
        }
        let dims = dense(ctx, b.dimensions);
        let perms = dense(ctx, r.permutation);
        // 去掉广播出的维后重新编号（上游 `dropDims`）
        let kept: Vec<i64> = perms.iter().copied().filter(|p| !dims.contains(p)).collect();
        let mut sorted = kept.clone();
        sorted.sort_unstable();
        let result_perms: Vec<i64> = kept.iter().map(|p| sorted.iter().position(|q| q == p).unwrap_or(0) as i64).collect();
        let mut invert = vec![0i64; perms.len()];
        for (i, &p) in perms.iter().enumerate() {
            if let Some(slot) = invert.get_mut(p as usize) {
                *slot = i as i64;
            }
        }
        let result_dims: Vec<i64> = dims.iter().map(|&d| invert.get(d as usize).copied().unwrap_or(0)).collect();
        let in_ty = rw.ssa().value(b.input).ty();
        let Some(shape) = Shaped::of(in_ty, ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec) else { return false };
        let elem = ctx.elem(in_ty).clone();
        // tensor.empty 的形状：输入各维（动态维依次取 tensor.dim）按新排列重排
        let mut sizes: Vec<(i64, Option<ValueId>)> = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            match d {
                Dim::Static(n) => sizes.push((*n, None)),
                _ => {
                    let c = super::bounds::index_constant(rw, i as i64, op);
                    let v = rw.create_value(&tensor::DimOp { source: b.input, index: c, result: Ty::INDEX, ..Default::default() }, op);
                    sizes.push((super::bounds::DYNAMIC, Some(v)));
                }
            }
        }
        let mut dyn_dims = Vec::new();
        let mut new_shape = Vec::new();
        for &p in &result_perms {
            let Some(&(n, v)) = sizes.get(p as usize) else { return false };
            new_shape.push(n);
            dyn_dims.extend(v);
        }
        let empty_ty = ctx.tensor(&new_shape, elem);
        let result_ty = empty_ty;
        let empty = rw.create_value(&tensor::EmptyOp { dynamic_sizes: dyn_dims, result: result_ty, ..Default::default() }, op);
        let result_ty: Vec<Ty> = (&vec![empty_ty]).iter().map(|t| t).copied().collect();
        let t = rw.create(&linalg::Transpose { input: b.input, init: empty, permutation: dense_attr(ctx, &result_perms), result: result_ty, ..Default::default() }, op);
        yield_input_body(rw, t, b.input, empty);
        let tv = rw.ssa().op(t).results()[0];
        let result_ty: Vec<Ty> = (&r.result).iter().map(|t| *t).collect();
        let nb = rw.create(&linalg::Broadcast { input: tv, init: r.init, dimensions: dense_attr(ctx, &result_dims), result: result_ty, ..Default::default() }, op);
        yield_input_body(rw, nb, tv, r.init);
        let v = rw.ssa().op(nb).results()[0];
        rw.replace(op, &[v]);
        true
    }
}

struct FoldBroadcasts;

impl<'a> Rule<'a> for FoldBroadcasts {
    type Root = linalg::Broadcast;

    fn rewrite(&self, r: &linalg::Broadcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(def) = rw.ssa().value(r.input).defining::<linalg::Broadcast>() else { return false };
        let dims = dense(ctx, r.dimensions);
        let rank = Shaped::of(rw.ssa().value(r.init).ty(), ctx).and_then(|s| s.shape).map_or(0, <[Dim]>::len) as i64;
        let map: Vec<i64> = (0..rank).filter(|d| !dims.contains(d)).collect();
        let mut folded = dims.clone();
        for d in dense(ctx, def.dimensions) {
            let Some(&m) = map.get(d as usize) else { return false };
            folded.push(m);
        }
        folded.sort_unstable();
        rw.update(op, &linalg::Broadcast { input: def.input, dimensions: dense_attr(ctx, &folded), ..r.clone() })
    }
}

struct FoldBroadcastSplatConstant;

impl<'a> Rule<'a> for FoldBroadcastSplatConstant {
    type Root = linalg::Broadcast;

    fn rewrite(&self, r: &linalg::Broadcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let [ty] = &r.result[..] else { return false };
        if Shaped::of(*ty, ctx).and_then(|s| s.shape).is_none_or(|s| s.iter().any(|d| !matches!(d, Dim::Static(_)))) {
            return false;
        }
        let Some(s) = rw.ssa().const_splat(r.input) else { return false };
        let ty = ty.clone();
        rw.replace_with(op, &arith::Constant { value: Const::splat(s, ty.clone()).into_attr(ctx), result: ty, ..Default::default() })
    }
}

// ---------------------------------------------------------------- 恒等 op

/// 函数体只有 `linalg.yield`、交出的都是块参数：各结果对应的操作数（类型不同时加 `tensor.cast`）。
/// 缓冲区语义：唯一的输入就是输出时删掉
fn erase_identity(rw: &mut Rewriter<'_, '_>, op: OpId, region: mlircontext::RegionId, operands: &[ValueId], inits: usize, results: &[Ty]) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let [b] = ssa.region(region).blocks() else { return false };
    let ops: Vec<OpId> = ssa.block(*b).ops().collect();
    let [y] = ops[..] else { return false };
    let Some(y) = ssa.op(y).get::<linalg::Yield>() else { return false };
    let args = ssa.block(*b).args().to_vec();
    let arg_no = |v: ValueId| args.iter().position(|a| *a == v);
    if results.is_empty() {
        let ins = operands.len() - inits;
        if ins != 1 || inits != 1 || operands[0] != operands[1] || y.values.first().and_then(|&v| arg_no(v)).is_none() {
            return false;
        }
        rw.erase(op);
        return true;
    }
    if y.values.len() != results.len() {
        return false;
    }
    let mut out = Vec::new();
    for (v, &res) in y.values.iter().zip(results) {
        let Some(n) = arg_no(*v) else { return false };
        let Some(&x) = operands.get(n) else { return false };
        let xt = rw.ssa().value(x).ty();
        let ty = res;
        if xt == ty {
            out.push(x);
        } else if Shaped::of(xt, ctx).and_then(|s| s.shape).map(<[Dim]>::len) == Shaped::of(ty, ctx).and_then(|s| s.shape).map(<[Dim]>::len) && ctx.elem(xt) == ctx.elem(ty) && is_tensor(ctx, xt) {
            out.push(rw.create_value(&tensor::CastOp { source: x, dest: res, ..Default::default() }, op));
        } else {
            return false;
        }
    }
    rw.replace(op, &out);
    true
}

/// 缓冲区与张量混用时不动
fn mixed(rw: &Rewriter<'_, '_>, vs: &[ValueId]) -> bool {
    let ctx = rw.ctx();
    let t = vs.iter().filter(|&&v| is_tensor(ctx, rw.ssa().value(v).ty())).count();
    let m = vs.iter().filter(|&&v| Shaped::memref(rw.ssa().value(v).ty(), ctx).is_some()).count();
    t > 0 && m > 0
}

struct EraseIdentityGeneric;

impl<'a> Rule<'a> for EraseIdentityGeneric {
    type Root = linalg::Generic;

    fn rewrite(&self, r: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(maps) = NamedParts::maps_of(ctx, &r.indexing_maps) else { return false };
        if maps.windows(2).any(|w| w[0] != w[1]) {
            return false;
        }
        let operands: Vec<ValueId> = r.inputs.iter().chain(&r.outputs).copied().collect();
        if mixed(rw, &operands) {
            return false;
        }
        erase_identity(rw, op, r.region, &operands, r.outputs.len(), &r.result_tensors)
    }
}

/// 没有广播维的 broadcast（各 map 相同）
struct EraseIdentityBroadcast;

impl<'a> Rule<'a> for EraseIdentityBroadcast {
    type Root = linalg::Broadcast;

    fn rewrite(&self, r: &linalg::Broadcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !dense(ctx, r.dimensions).is_empty() || mixed(rw, &[r.input, r.init]) {
            return false;
        }
        erase_identity(rw, op, r.region, &[r.input, r.init], 1, &r.result)
    }
}

// ---------------------------------------------------------------- linalg.index

/// 结构化 op 各循环维的静态次数（上游 `getStaticLoopRanges`：取第一个直接以该维为下标的操作数维）
fn static_loop_ranges(ssa: &StaticSingleAssignment<'_>, operands: &[ValueId], maps: &[AffineMap]) -> Vec<Option<i64>> {
    let ctx = ssa.ctx();
    let n = maps.first().map_or(0, |m| m.dims as usize);
    let mut out = vec![None; n];
    let mut seen = vec![false; n];
    for (v, m) in operands.iter().zip(maps) {
        let shape = Shaped::of(ssa.value(*v).ty(), ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec).unwrap_or_default();
        for (k, e) in m.results.iter().enumerate() {
            if let AffineExpr::Dim(d) = e {
                let d = *d as usize;
                if d < n && !seen[d] {
                    seen[d] = true;
                    out[d] = match shape.get(k) {
                        Some(Dim::Static(s)) => Some(s),
                        _ => None,
                    };
                }
            }
        }
    }
    out
}

/// 单次循环维的 `linalg.index` 是 0
struct FoldUnitIndex;

impl<'a> Rule<'a> for FoldUnitIndex {
    type Root = linalg::IndexOp;

    fn rewrite(&self, r: &linalg::IndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(dim) = ctx.attr_data(r.dim).as_i64() else { return false };
        let Some(parent) = rw.ssa().op(op).parent_op() else { return false };
        let Some(g) = rw.ssa().op(parent).get::<linalg::Generic>() else { return false };
        let Some(maps) = NamedParts::maps_of(ctx, &g.indexing_maps) else { return false };
        let operands: Vec<ValueId> = g.inputs.iter().chain(&g.outputs).copied().collect();
        if static_loop_ranges(rw.ssa(), &operands, &maps).get(dim as usize).copied().flatten() != Some(1) {
            return false;
        }
        let c = super::bounds::index_constant(rw, 0, op);
        rw.replace(op, &[c]);
        true
    }
}

// ---------------------------------------------------------------- 目标风格 op

/// `v` 是目标风格 op（MLIR `DestinationStyleOpInterface`）的第 n 个结果时，对应的 init：linalg 结构化 op 的 init
/// 是末尾那些操作数（与张量结果一一对应），`linalg.pack` / `linalg.unpack` / `tensor.insert_slice` 是 `dest`
pub(super) fn dps_init(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let d = ssa.value(v).defining_op()?;
    let o = ssa.op(d);
    let n = o.results().iter().position(|&x| x == v)?;
    if let Some(p) = o.get::<linalg::PackOp>() {
        return Some(p.dest);
    }
    if let Some(p) = o.get::<linalg::UnPackOp>() {
        return Some(p.dest);
    }
    if let Some(i) = o.get::<tensor::InsertSliceOp>() {
        return Some(i.dest);
    }
    let name = o.name();
    if !name.starts_with("linalg.") || matches!(name, "linalg.index" | "linalg.yield") || !is_tensor(ctx, ssa.value(v).ty()) {
        return None;
    }
    let operands = o.operands();
    let results = o.results().len();
    operands.get(operands.len().checked_sub(results)? + n).copied()
}

// ---------------------------------------------------------------- 结构化 op 与 tensor.cast

/// linalg 结构化 op（MLIR `LinalgOp`：`linalg.generic` 与命名 op）的（输入, init, 各操作数的 indexing map）
fn structured(table: &GeneralizeTable, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Vec<ValueId>, Vec<ValueId>, Vec<AffineMap>)> {
    let ctx = ssa.ctx();
    if let Some(g) = ssa.op(op).get::<linalg::Generic>() {
        let maps = NamedParts::maps_of(ctx, &g.indexing_maps)?;
        return Some((g.inputs, g.outputs, maps));
    }
    table.operand_maps(ssa, op)
}

/// 在 `op` 前克隆出一个操作数换成 `operands`、结果类型换成 `results` 的 op（MLIR 的 `clone(b, op, types, operands)`）
fn rebuild(rw: &mut Rewriter<'_, '_>, op: OpId, operands: &[ValueId], results: &[Ty]) -> OpId {
    let n = rw.clone(op, &mut Mapping::default(), At::Before(op));
    for (i, &v) in operands.iter().enumerate() {
        if rw.ssa().op(n).operands()[i] != v {
            rw.set_operand(n, i, v);
        }
    }
    let rs = rw.ssa().op(n).results().to_vec();
    for (r, t) in rs.into_iter().zip(results) {
        if rw.ssa().value(r).ty() != *t {
            let h_ty = t;
            rw.set_result_type(n, r, *h_ty);
        }
    }
    n
}

/// 新 op 的结果换回原来的类型（不同的加 `tensor.cast`），替换 `op`
fn replace_casting_back(rw: &mut Rewriter<'_, '_>, op: OpId, new: OpId) {
    let olds = rw.ssa().op(op).results().to_vec();
    let news = rw.ssa().op(new).results().to_vec();
    let mut out = Vec::new();
    for (o, n) in olds.into_iter().zip(news) {
        let ot_id = rw.ssa().value(o).ty();
        let ot = rw.ssa().value(o).ty();
        if rw.ssa().value(n).ty() == ot {
            out.push(n);
        } else {
            out.push(rw.create_value(&tensor::CastOp { source: n, dest: ot_id, ..Default::default() }, op));
        }
    }
    rw.replace(op, &out);
}

struct InferStaticShapeOfOperands;

impl<'a> Rule<'a> for InferStaticShapeOfOperands {
    type Root = linalg::Generic;

    fn rewrite(&self, r: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(maps) = NamedParts::maps_of(ctx, &r.indexing_maps) else { return false };
        let operands: Vec<ValueId> = r.inputs.iter().chain(&r.outputs).copied().collect();
        infer_static_shape(rw, op, &operands, &maps, r.inputs.len())
    }
}

/// 命名 op 的 [`InferStaticShapeOfOperands`]
struct InferStaticShapeOfNamed<T>(core::marker::PhantomData<fn() -> T>);

impl<'a, T: for<'b> mlircontext::Op + NamedStructured + 'static> Rule<'a> for InferStaticShapeOfNamed<T> {
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (operands, maps, inputs) = {
            let ssa = rw.ssa();
            let p = r.parts(ssa);
            let operands: Vec<ValueId> = p.inputs.iter().chain(p.outputs).copied().collect();
            let maps = match p.maps {
                Some(m) => m,
                // 逐元素 op：按秩取恒等 map（标量取空）
                None => {
                    let rank = operands.iter().filter_map(|&v| Shaped::of(ssa.value(v).ty(), ctx).and_then(|s| s.shape).map(<[Dim]>::len)).max().unwrap_or(0) as u32;
                    operands
                        .iter()
                        .map(|&v| if Shaped::of(ssa.value(v).ty(), ctx).and_then(|s| s.shape).is_some() { AffineMap::identity(rank) } else { AffineMap { dims: rank, syms: 0, results: Vec::new() } })
                        .collect()
                }
            };
            (operands, maps, p.inputs.len())
        };
        infer_static_shape(rw, op, &operands, &maps, inputs)
    }
}

/// 由别的操作数推出动态维的静态大小，补 `tensor.cast`（MLIR `InferStaticShapeOfOperands`）
fn infer_static_shape(rw: &mut Rewriter<'_, '_>, op: OpId, operands: &[ValueId], maps: &[AffineMap], inputs: usize) -> bool {
    let ctx = rw.ctx();
    {
        let operands = operands.to_vec();
        let maps = maps.to_vec();
        if operands.len() != maps.len() || mixed(rw, &operands) || !maps.iter().all(AffineMap::is_projected_permutation) {
            return false;
        }
        if operands.iter().any(|&v| Shaped::memref(rw.ssa().value(v).ty(), ctx).is_some()) {
            return false;
        }
        // 各循环维的静态大小（先到先得；操作数由静态的 cast 来时取 cast 源的形状）
        let mut sizes: Vec<(u32, i64)> = Vec::new();
        for (&v, m) in operands.iter().zip(&maps) {
            let Some(shape) = tensor_shape(ctx, rw.ssa().value(v).ty()) else { continue };
            let mut source_shape = shape.clone();
            if let Some(c) = rw.ssa().value(v).defining::<tensor::CastOp>()
                && let Some(cs) = tensor_shape(ctx, rw.ssa().value(c.source).ty())
                && !cs.contains(&DYNAMIC)
            {
                source_shape = cs;
            }
            for (i, e) in m.results.iter().enumerate() {
                if shape[i] == DYNAMIC {
                    continue;
                }
                if let AffineExpr::Dim(d) = e
                    && !sizes.iter().any(|(x, _)| x == d)
                {
                    sizes.push((*d, source_shape[i]));
                }
            }
        }
        let inits = inputs;
        let mut new_operands = operands.clone();
        let mut results = Vec::new();
        let mut changed = false;
        for (k, (&v, m)) in operands.iter().zip(&maps).enumerate() {
            let t = rw.ssa().value(v).ty().clone();
            let Some(shape) = tensor_shape(ctx, t) else { continue };
            let is_init = k >= inits;
            if !shape.contains(&DYNAMIC) {
                if is_init {
                    results.push(t);
                }
                continue;
            }
            let mut new_shape = shape.clone();
            let mut need = false;
            for (i, e) in m.results.iter().enumerate() {
                if shape[i] != DYNAMIC {
                    continue;
                }
                if let AffineExpr::Dim(d) = e
                    && let Some(&(_, n)) = sizes.iter().find(|(x, _)| x == d)
                {
                    new_shape[i] = n;
                    need = true;
                }
            }
            let Some(nt) = tensor_like(ctx, t, &new_shape, true) else { return false };
            if need {
                changed = true;
                new_operands[k] = rw.create_value(&tensor::CastOp { source: v, dest: nt, ..Default::default() }, op);
            }
            if is_init {
                results.push(nt);
            }
        }
        if !changed {
            return false;
        }
        let new = rebuild(rw, op, &new_operands, &results);
        replace_casting_back(rw, op, new);
        true
    }
}

/// `cast(linalg 结果)` 更静态：init 先 cast，新 op 的结果直接给 cast 的使用者
struct FoldTensorCastConsumerOp(GeneralizeTable);

impl<'a> Rule<'a> for FoldTensorCastConsumerOp {
    type Root = tensor::CastOp;

    fn rewrite(&self, r: &tensor::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !preserves_static_information(ctx, rw.ssa().value(r.source).ty(), r.dest) {
            return false;
        }
        let Some(producer) = rw.ssa().value(r.source).defining_op() else { return false };
        if rw.ssa().op(producer).parent_block() != rw.ssa().op(op).parent_block() {
            return false;
        }
        let Some((inputs, inits, _)) = structured(&self.0, rw.ssa(), producer) else { return false };
        let Some(n) = rw.ssa().op(producer).results().iter().position(|&x| x == r.source) else { return false };
        let Some(&init) = inits.get(n) else { return false };
        let dest_ty = r.dest;
        let new_init = rw.create_value(&tensor::CastOp { source: init, dest: dest_ty, ..Default::default() }, producer);
        let mut operands = rw.ssa().op(producer).operands().to_vec();
        operands[inputs.len() + n] = new_init;
        let mut results: Vec<Ty> = rw.ssa().op(producer).results().iter().map(|&v| rw.ssa().value(v).ty().clone()).collect();
        let old_ty = results[n].clone();
        results[n] = r.dest.clone();
        let new = rebuild(rw, producer, &operands, &results);
        let new_results = rw.ssa().op(new).results().to_vec();
        let dest_ty = old_ty;
        let back = rw.create_value(&tensor::CastOp { source: new_results[n], dest: dest_ty, ..Default::default() }, producer);
        let mut repl = new_results.clone();
        repl[n] = back;
        rw.replace(producer, &repl);
        rw.replace(op, &[new_results[n]]);
        true
    }
}

/// 结构化 op 的操作数是更静态的值 cast 来的：直接用源，结果类型跟着 init 变
struct FoldTensorCastProducerOp(GeneralizeTable);

impl<'a> Rule<'a> for FoldTensorCastProducerOp {
    type Root = tensor::CastOp;

    fn rewrite(&self, r: &tensor::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !preserves_static_information(ctx, r.dest, rw.ssa().value(r.source).ty()) {
            return false;
        }
        let result = rw.ssa().op(op).results()[0];
        let users: Vec<OpId> = rw.ssa().value(result).uses().iter().map(|u| u.op).collect();
        for user in users {
            let Some((inputs, inits, _)) = structured(&self.0, rw.ssa(), user) else { continue };
            let all: Vec<ValueId> = inputs.iter().chain(&inits).copied().collect();
            if mixed(rw, &all) {
                continue;
            }
            let mut operands = rw.ssa().op(user).operands().to_vec();
            for v in operands.iter_mut() {
                if let Some(c) = rw.ssa().value(*v).defining::<tensor::CastOp>()
                    && preserves_static_information(ctx, c.dest, rw.ssa().value(c.source).ty())
                {
                    *v = c.source;
                }
            }
            let first_init = operands.len() - inits.len();
            let mut results: Vec<Ty> = rw.ssa().op(user).results().iter().map(|&v| rw.ssa().value(v).ty().clone()).collect();
            let mut k = 0;
            for v in &operands[first_init..] {
                let t = rw.ssa().value(*v).ty();
                if is_tensor(ctx, t) {
                    if let Some(slot) = results.get_mut(k) {
                        *slot = t.clone();
                    }
                    k += 1;
                }
            }
            let new = rebuild(rw, user, &operands, &results);
            replace_casting_back(rw, user, new);
            return true;
        }
        false
    }
}

// ---------------------------------------------------------------- fill 与 tensor.pad

struct FoldFillWithPad;

impl<'a> Rule<'a> for FoldFillWithPad {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((value, _)) = fill_of(rw, r.source) else { return false };
        if super::tensor_pad::constant_padding_value(rw, r) != Some(value) {
            return false;
        }
        let result = rw.ssa().op(op).results()[0];
        let elem = ctx.elem(r.result).clone();
        let Some(shape) = Reifier::new(rw, op).shape(ctx, result) else { return false };
        let dims: Vec<i64> = shape.iter().map(|x| if let Ofr::C(k) = x { *k } else { DYNAMIC }).collect();
        let dynamic_sizes: Vec<ValueId> = shape.iter().filter_map(|x| if let Ofr::V(v) = x { Some(*v) } else { None }).collect();
        let empty_ty = ctx.tensor(&dims, elem);
        let result_ty = empty_ty;
        let empty = rw.create_value(&tensor::EmptyOp { dynamic_sizes, result: result_ty, ..Default::default() }, op);
        let filled = rw.create_value(&linalg::Fill { inputs: vec![value], outputs: vec![empty], result_tensors: vec![empty_ty], ..Default::default() }, op);
        let dest_ty = r.result;
        let v = if empty_ty == r.result { filled } else { rw.create_value(&tensor::CastOp { source: filled, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

/// insert_slice 各维的（偏移, 大小, 步长），动态的为 `None`
fn static_slice(ctx: &Context, s: &tensor::InsertSliceOp) -> Vec<Option<(i64, i64, i64)>> {
    let o = Const::ints_of(ctx, s.static_offsets).unwrap_or_default();
    let z = Const::ints_of(ctx, s.static_sizes).unwrap_or_default();
    let t = Const::ints_of(ctx, s.static_strides).unwrap_or_default();
    o.iter().zip(&z).zip(&t).map(|((&a, &b), &c)| (a != DYNAMIC && b != DYNAMIC && c != DYNAMIC).then_some((a, b, c))).collect()
}

fn same_rank(rw: &Rewriter<'_, '_>, s: &tensor::InsertSliceOp) -> bool {
    let ctx = rw.ctx();
    let a = tensor_shape(ctx, rw.ssa().value(s.source).ty()).map(|x| x.len());
    let b = tensor_shape(ctx, rw.ssa().value(s.dest).ty()).map(|x| x.len());
    a.is_some() && a == b
}

struct FoldInsertPadIntoFill;

impl<'a> Rule<'a> for FoldInsertPadIntoFill {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, r: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(pad) = rw.ssa().value(r.source).defining::<tensor::PadOp>() else { return false };
        if !same_rank(rw, r) {
            return false;
        }
        // 往前跳过与本次插入不相交的 insert_slice，找到最初的 dest
        let mine = static_slice(ctx, r);
        let mut first = r.dest;
        while let Some(prev) = rw.ssa().value(first).defining::<tensor::InsertSliceOp>() {
            if !same_rank(rw, &prev) {
                return false;
            }
            let theirs = static_slice(ctx, &prev);
            let disjoint = mine.iter().zip(&theirs).any(|(a, b)| match (a, b) {
                (Some((s1, n1, t1)), Some((s0, n0, t0))) => {
                    let (pe, ne) = (s0 + (n0 - 1) * t0, s1 + (n1 - 1) * t1);
                    pe < *s1 || ne < *s0
                }
                _ => false,
            });
            if !disjoint {
                break;
            }
            first = prev.dest;
        }
        let Some((value, _)) = fill_of(rw, first) else { return false };
        if super::tensor_pad::constant_padding_value(rw, &pad) != Some(value) {
            return false;
        }
        let lows = Ofr::mixed_attr(ctx, pad.static_low, &pad.low);
        let offsets = Ofr::mixed_attr(ctx, r.static_offsets, &r.offsets);
        let add = AffineMap { dims: 0, syms: 2, results: vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1))] };
        let mut ap = ComposedApply::new(rw, op);
        let new_offsets: Vec<Ofr> = lows.iter().zip(&offsets).map(|(&l, &o)| ap.apply(ctx, &add, &[l, o])).collect();
        let Some(src_shape) = tensor_shape(ctx, rw.ssa().value(pad.source).ty()) else { return false };
        let mut sizes = Vec::new();
        for (i, &d) in src_shape.iter().enumerate() {
            if d == DYNAMIC {
                let c = super::bounds::index_constant(rw, i as i64, op);
                sizes.push(Ofr::V(rw.create_value(&tensor::DimOp { source: pad.source, index: c, result: Ty::INDEX, ..Default::default() }, op)));
            } else {
                sizes.push(Ofr::C(d));
            }
        }
        let (offsets, static_offsets) = Ofr::split(ctx, &new_offsets);
        let (sizes, static_sizes) = Ofr::split(ctx, &sizes);
        let new = tensor::InsertSliceOp { source: pad.source, offsets, static_offsets, sizes, static_sizes, ..r.clone() };
        rw.replace_with(op, &new)
    }
}
