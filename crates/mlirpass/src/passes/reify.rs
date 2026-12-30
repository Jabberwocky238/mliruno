//! 由 op 的操作数推出结果的各维大小（上游 `ReifyRankedShapedTypeOpInterface::reifyResultShapes`），
//! 以及用它的规则：
//! - `tensor.dim` / `memref.dim` 改成推出的大小（上游 `memref::populateResolve(Ranked)ShapedTypeResultDimsPatterns`）；
//! - `collapse_shape` / `expand_shape` / `extract_slice` 的源是 `tensor.empty` 时直接建结果形状的 `tensor.empty`
//!   （上游 `tensor::populateFoldTensorEmptyPatterns`）。
//!
//! 覆盖：`linalg.generic`（按循环与操作数维的对应，同上游 `LinalgOp::reifyResultShapes`）、其它 linalg 结构化 op（取 init 的维）、
//! `tensor.empty` / `collapse_shape` / `expand_shape` / `pad` / `extract_slice` / `insert_slice`、
//! `memref.collapse_shape` / `expand_shape` / `subview`。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, ValueId, Context};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const, Shaped};
use mlirformat::dialects::{amdgpu, arith, linalg, memref, tensor, tosa};

use super::affine_apply::{ComposedApply, Ofr};
use super::memref_view::Reassociation;
use super::GeneralizeTable;
use crate::behaviors::{concat_maps, inverse_permutation};
use crate::{Rewriter, Rule, RuleTable};

/// 在 `before` 之前建 op，推结果的维
pub(crate) struct Reifier<'r, 's, 'a> {
    ap: ComposedApply<'r, 's, 'a>,
}

impl<'r, 's, 'a> Reifier<'r, 's, 'a> {
    pub(crate) fn new(rw: &'r mut Rewriter<'s, 'a>, before: OpId) -> Self {
        Self { ap: ComposedApply::new(rw, before) }
    }

    /// `resolve-shaped-type-result-dims` 的规则：`tensor.dim` / `memref.dim` 改成推出的大小
    pub(crate) fn register_resolve(t: &mut RuleTable) {
        t.add(ResolveTensorDim).add(ResolveMemRefDim);
    }

    /// `tensor.empty` 经重排、切片后直接建新的 `tensor.empty`
    pub(crate) fn register_fold_empty(t: &mut RuleTable) {
        t.add(FoldEmptyTensorWithCollapse).add(FoldEmptyTensorWithExpand).add(FoldEmptyTensorWithExtractSlice);
    }

    fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.ap.rw()
    }

    /// 常量或值，常量就地建 `arith.constant : index`
    pub(crate) fn value(&mut self, ctx: &Context, x: Ofr) -> ValueId {
        match x {
            Ofr::V(v) => v,
            Ofr::C(k) => {
                let before = self.ap.before();
                let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
                self.rw().create_value(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, before)
            }
        }
    }

    /// `v` 的第 `d` 维：静态的取常量，动态的建 `tensor.dim` / `memref.dim`（上游 `createOrFoldDimOp`）
    fn size_of(&mut self, ctx: &Context, v: ValueId, d: usize) -> Option<Ofr> {
        let ty = self.ap.rw().ty_of(v);
        let k = *Shaped::dims_of(ty, ctx)?.get(d)?;
        if k != DYNAMIC {
            return Some(Ofr::C(k));
        }
        // 同 `tensor.dim` 的折叠：不降秩的 extract_slice 的动态维就是它的 size 操作数
        if let Some(x) = self.ap.rw().ssa().value(v).defining::<tensor::ExtractSliceOp>() {
            let src_rank = Shaped::dims_of(self.ap.rw().ssa().value(x.source).ty(), ctx).map(|s| s.len());
            if src_rank == Some(Shaped::dims_of(ty, ctx)?.len())
                && let Some(&Ofr::V(s)) = Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes).get(d)
            {
                return Some(Ofr::V(s));
            }
        }
        let index = self.value(ctx, Ofr::C(d as i64));
        let before = self.ap.before();
        Some(Ofr::V(if Shaped::memref(ty, ctx).is_some() {
            self.rw().create_value(&memref::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before)
        } else {
            self.rw().create_value(&tensor::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before)
        }))
    }

    /// `s0 + s1 + ..`（`add`）或 `s0 * s1 * ..` 折叠后的值
    fn fold(&mut self, ctx: &Context, xs: &[Ofr], add: bool) -> Ofr {
        let mut e = AffineExpr::Sym(0);
        for i in 1..xs.len() as u32 {
            e = if add { e.add(AffineExpr::Sym(i)) } else { e.mul(AffineExpr::Sym(i)) };
        }
        let map = AffineMap { dims: 0, syms: xs.len() as u32, results: vec![e] };
        self.ap.apply(ctx, &map, xs)
    }

    /// 结果 `v` 的各维
    pub(crate) fn shape(&mut self, ctx: &Context, v: ValueId) -> Option<Vec<Ofr>> {
        let rank = Shaped::dims_of(self.ap.rw().ssa().value(v).ty(), ctx)?.len();
        (0..rank).map(|d| self.dim(ctx, v, d)).collect()
    }

    /// 结果 `v` 的第 `d` 维
    pub(crate) fn dim(&mut self, ctx: &Context, v: ValueId, d: usize) -> Option<Ofr> {
        let ssa = self.ap.rw().ssa();
        let k = *Shaped::dims_of(ssa.value(v).ty(), ctx)?.get(d)?;
        if k != DYNAMIC {
            return Some(Ofr::C(k));
        }
        let op = ssa.value(v).defining_op()?;
        let res = ssa.op(op).results().iter().position(|&r| r == v)?;
        let o = ssa.op(op);
        if let Some(g) = o.get::<linalg::Generic>() {
            let maps = linalg::NamedParts::maps_of(ctx, g.indexing_maps)?;
            return self.structured(ctx, &maps, &g.inputs, &g.outputs, res, d);
        }
        // 结果与输入同形（上游 `SoftmaxOp::reifyResultShapes` 取输入的维）
        if let Some(x) = o.get::<linalg::SoftmaxOp>() {
            return self.size_of(ctx, x.input, d);
        }
        if let Some(x) = o.get::<tensor::EmptyOp>() {
            let shape = Shaped::dims_of(x.result, ctx)?;
            let k = shape[..d].iter().filter(|&&s| s == DYNAMIC).count();
            return x.dynamic_sizes.get(k).map(|&s| Ofr::V(s));
        }
        if let Some(x) = o.get::<tensor::CollapseShapeOp>() {
            return self.collapsed(ctx, x.src, x.reassociation, d);
        }
        if let Some(x) = o.get::<memref::CollapseShapeOp>() {
            return self.collapsed(ctx, x.src, x.reassociation, d);
        }
        if let Some(x) = o.get::<tensor::ExpandShapeOp>() {
            return Ofr::mixed_attr(ctx, x.static_output_shape, &x.output_shape).get(d).copied();
        }
        if let Some(x) = o.get::<memref::ExpandShapeOp>() {
            return Ofr::mixed_attr(ctx, x.static_output_shape, &x.output_shape).get(d).copied();
        }
        // 拼接维是各输入该维之和；其余维取某个输入的静态大小，都动态时取第一个输入的（上游 `ConcatOp::reifyResultShapes`）
        if let Some(x) = o.get::<tensor::ConcatOp>() {
            let cat = ctx.attr_data(x.dim).as_i64()? as usize;
            if d == cat {
                let mut xs = Vec::new();
                for &i in &x.inputs {
                    xs.push(self.size_of(ctx, i, d)?);
                }
                return Some(self.fold(ctx, &xs, true));
            }
            let ssa = self.ap.rw().ssa();
            if let Some(k) = x.inputs.iter().find_map(|&i| Shaped::dims_of(ssa.value(i).ty(), ctx)?.get(d).copied().filter(|&k| k != DYNAMIC)) {
                return Some(Ofr::C(k));
            }
            return self.size_of(ctx, *x.inputs.first()?, d);
        }
        if let Some(x) = o.get::<tensor::PadOp>() {
            let low = *Ofr::mixed_attr(ctx, x.static_low, &x.low).get(d)?;
            let high = *Ofr::mixed_attr(ctx, x.static_high, &x.high).get(d)?;
            let src = self.size_of(ctx, x.source, d)?;
            return Some(self.fold(ctx, &[src, low, high], true));
        }
        if let Some(x) = o.get::<tensor::ExtractSliceOp>() {
            return kept_sizes(ctx, &Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes), x.result).get(d).copied();
        }
        if let Some(x) = o.get::<memref::SubViewOp>() {
            return kept_sizes(ctx, &Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes), x.result).get(d).copied();
        }
        if let Some(x) = o.get::<tensor::InsertSliceOp>() {
            return self.size_of(ctx, x.dest, d);
        }
        // 结果与源同形
        if let Some(x) = o.get::<memref::AssumeAlignmentOp>() {
            return self.size_of(ctx, x.memref, d);
        }
        if let Some(x) = o.get::<amdgpu::FatRawBufferCastOp>() {
            return self.size_of(ctx, x.source, d);
        }
        // 结果第 d 维是输入第 perms[d] 维
        if let Some(x) = o.get::<tosa::TransposeOp>() {
            let perms: Vec<i64> = match ctx.attr_data(x.perms) {
                AttrData::DenseArray { values, .. } => values.to_vec(),
                _ => Const::ints_of(ctx, x.perms)?,
            };
            let p = usize::try_from(*perms.get(d)?).ok()?;
            return self.size_of(ctx, x.input1, p);
        }
        // 命名结构化 op：按各操作数的 indexing map，同 generic
        if o.dialect() == "linalg"
            && let Some((inputs, outputs, maps)) = GeneralizeTable::upstream().operand_maps(ssa, op)
        {
            return self.structured(ctx, &maps, &inputs, &outputs, res, d);
        }
        // 其它 linalg op：结果与 init 同形
        if o.dialect() == "linalg" {
            let operands = o.operands();
            let n = o.results().len();
            let init = *operands.get(operands.len().checked_sub(n)? + res)?;
            return self.size_of(ctx, init, d);
        }
        None
    }

    /// `collapse_shape` 结果第 `d` 组：源这组各维之积
    fn collapsed(&mut self, ctx: &Context, src: ValueId, reassociation: Attr, d: usize) -> Option<Ofr> {
        let r = Reassociation::parse(ctx, reassociation)?;
        let group = r.groups().get(d)?.clone();
        let sizes: Vec<Ofr> = group.iter().map(|&k| self.size_of(ctx, src, k)).collect::<Option<_>>()?;
        Some(self.fold(ctx, &sizes, false))
    }

    /// 结构化 op（`linalg.generic` 或命名 op）第 `res` 个结果的第 `d` 维：输出 map 的这个结果式里，各循环换成最先给出它的
    /// 操作数维；用到输出自己的维时直接取 init 的维（上游 `LinalgOp::reifyResultShapes`）
    fn structured(&mut self, ctx: &Context, maps: &[AffineMap], inputs: &[ValueId], outputs: &[ValueId], res: usize, d: usize) -> Option<Ofr> {
        let operands: Vec<ValueId> = inputs.iter().chain(outputs).copied().collect();
        let n_in = inputs.len();
        let init = *outputs.get(res)?;
        let inverse = inverse_permutation(&concat_maps(maps))?;
        // 扁平位置 → (操作数, 维)
        let mut flat = Vec::new();
        for (i, m) in maps.iter().enumerate() {
            for k in 0..m.results.len() {
                flat.push((i, k));
            }
        }
        let expr = maps.get(n_in + res)?.results.get(d)?.replace(&inverse.results, &[]);
        let mut used = Vec::new();
        expr.walk(&mut |e| {
            if let AffineExpr::Dim(p) = e {
                used.push(*p as usize);
            }
        });
        if used.iter().any(|&p| flat.get(p).is_none_or(|&(i, _)| i >= n_in)) {
            return self.size_of(ctx, init, d);
        }
        let mut values = vec![Ofr::C(0); flat.len()];
        for &p in &used {
            let (i, k) = flat[p];
            values[p] = self.size_of(ctx, operands[i], k)?;
        }
        if let AffineExpr::Dim(p) = expr {
            return Some(values[p as usize]);
        }
        let map = AffineMap { dims: flat.len() as u32, syms: 0, results: vec![expr] };
        Some(self.ap.apply(ctx, &map, &values))
    }
}

const DYNAMIC: i64 = Shaped::DYNAMIC;

/// 降秩切片保留下来的各维大小（上游 `getDroppedDims`）：从后往前与结果的维对齐，静态 1 对不上结果的 1 时去掉
fn kept_sizes(ctx: &Context, sizes: &[Ofr], result: Ty) -> Vec<Ofr> {
    let shape = Shaped::dims_of(result, ctx).unwrap_or_default();
    let mut pos = shape.len();
    let mut kept = Vec::new();
    for &s in sizes.iter().rev() {
        if pos == 0 {
            continue;
        }
        if s != Ofr::C(1) || shape[pos - 1] == 1 {
            pos -= 1;
            kept.push(s);
        }
    }
    kept.reverse();
    kept
}

/// `dim` 的源由可推形状的 op 给出：换成推出的大小
fn resolve<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, source: ValueId, index: ValueId) -> bool {
    let ctx = rw.ctx();
    if rw.ssa().value(source).defining_op().is_none() {
        return false;
    }
    let Some(d) = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), index).and_then(|k| k.scalar_i64()) else { return false };
    let Ok(d) = usize::try_from(d) else { return false };
    let out = rw.ssa().op(op).results()[0];
    let mut r = Reifier::new(rw, op);
    let Some(x) = r.dim(ctx, source, d) else { return false };
    if x == Ofr::V(out) {
        return false;
    }
    let v = r.value(ctx, x);
    rw.replace(op, &[v]);
    true
}

struct ResolveTensorDim;

impl<'a> Rule<'a> for ResolveTensorDim {
    type Root = tensor::DimOp;

    fn rewrite(&self, x: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resolve(rw, op, x.source, x.index)
    }
}

struct ResolveMemRefDim;

impl<'a> Rule<'a> for ResolveMemRefDim {
    type Root = memref::DimOp;

    fn rewrite(&self, x: &memref::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resolve(rw, op, x.source, x.index)
    }
}

/// 源是 `tensor.empty` 的重排：按推出的结果形状建 `tensor.empty`，类型更静态时再 `tensor.cast`
fn empty_of_reshape<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, src: ValueId, result: Ty) -> bool {
    let ctx = rw.ctx();
    if rw.ssa().value(src).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::EmptyOp>()).is_none() {
        return false;
    }
    let out = rw.ssa().op(op).results()[0];
    let mut r = Reifier::new(rw, op);
    let Some(shape) = r.shape(ctx, out) else { return false };
    let dims: Vec<i64> = shape.iter().map(|&s| if let Ofr::C(k) = s { k } else { DYNAMIC }).collect();
    let dynamic_sizes: Vec<ValueId> = shape.iter().filter_map(|&s| if let Ofr::V(v) = s { Some(v) } else { None }).collect();
    let shape: Vec<mlircontext::Dim> = dims.iter().map(|&k| Shaped::dim(k)).collect();
    let ty = Shaped::of(result, ctx).map_or(result, |s| ctx.shaped(Shaped { shape: Some(&shape), ..s }));
    let result_ty = ty;
    let e = rw.create_value(&tensor::EmptyOp { dynamic_sizes, result: result_ty, ..Default::default() }, op);
    if ty == result {
        rw.replace(op, &[e]);
    } else {
        let dest_ty = result;
        let c = rw.create_value(&tensor::CastOp { source: e, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[c]);
    }
    true
}

struct FoldEmptyTensorWithCollapse;

impl<'a> Rule<'a> for FoldEmptyTensorWithCollapse {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, x: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let rty = x.result.clone();
        empty_of_reshape(rw, op, x.src, rty)
    }
}

struct FoldEmptyTensorWithExpand;

impl<'a> Rule<'a> for FoldEmptyTensorWithExpand {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, x: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let rty = x.result.clone();
        empty_of_reshape(rw, op, x.src, rty)
    }
}

/// `extract_slice(empty)`：直接建切片形状的 `tensor.empty`，动态大小沿用切片的
struct FoldEmptyTensorWithExtractSlice;

impl<'a> Rule<'a> for FoldEmptyTensorWithExtractSlice {
    type Root = tensor::ExtractSliceOp;

    fn rewrite(&self, x: &tensor::ExtractSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.ssa().value(x.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::EmptyOp>()).is_none() {
            return false;
        }
        rw.replace_with(op, &tensor::EmptyOp { dynamic_sizes: x.sizes.clone(), result: x.result, ..Default::default() })
    }
}
