//! `LowerQuantOps`：`quant.qcast` / `quant.dcast` 展开成 arith 运算（MLIR 的 `--lower-quant-ops`，`LowerQuantOps.cpp`）。
//!
//! 量化值先用 `quant.scast` 取出存储整数。每层量化（`!quant.uniform<i8:f32, s:z>`）在标量或张量上直接算（张量的 scale /
//! zero point 用 `tensor.splat` 铺开；无秩张量先用 `shape` 方言摊平成一维、算完再 `tensor.reshape` 回去）；每通道量化与
//! sub-channel 量化把 scale / zero point 做成常量张量，用 `linalg.generic` 按通道（或块）取（无秩张量按通道轴摊平成三维）。
//! 量化：`x / s (+ z)` 转整数，存储类型带范围时再夹到范围内；反量化：`(q (- z)) * s`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, TypeData, OpId, ShapedKind, Sym, Ty, ValueId, Context, AttrTrait, TypeTrait};
use mlirformat::{AffineExpr, AffineMap, Scalar, Shaped};
use mlirformat::dialects::quant::{QuantParams, UniformQuantized};
use mlirformat::dialects::{arith, linalg, quant, shape, tensor};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 展开 `quant.qcast` / `quant.dcast`
pub struct LowerQuantOps {
    behaviors: Behaviors,
}

impl Default for LowerQuantOps {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl LowerQuantOps {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LowerQuantOps {
    fn name(&self) -> &str {
        "lower-quant-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<quant::QuantizeCastOp>() || ssa.op(o).is::<quant::DequantizeCastOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            let quantize = rw.ssa().op(o).is::<quant::QuantizeCastOp>();
            if !(Lower { rw: &mut rw, at: At::Before(o), quantize }).op(ctx, o) {
                return Err(PassError::new(self.name(), "量化类型不认识（只支持 !quant.uniform）").at(o));
            }
        }
        Ok(())
    }
}

fn tensor_of(ctx: &Context, shape: Vec<Dim>, elem: Ty) -> Ty {
    ctx.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(shape.into()), elem: elem, extras: Default::default() })
}

fn statics(dims: &[i64]) -> Vec<Dim> {
    dims.iter().map(|&d| Dim::Static(d)).collect()
}

/// 元素换成 `elem`（标量就是 `elem`）
fn with_elem(ctx: &Context, t: Ty, elem: Ty) -> Ty {
    match Shaped::of(t, ctx) {
        Some(s) => ctx.ty(TypeData::Shaped { kind: s.kind, shape: s.shape.clone(), elem: elem, extras: Default::default() }),
        None => elem.clone(),
    }
}

/// `[..]` 按 `shape` 嵌套；元素全相同时写成 splat（`<v>`，同 MLIR 打印）
fn dense_body(shape: &[i64], leaves: &[String]) -> String {
    if let Some(first) = leaves.first()
        && leaves.iter().all(|l| l == first)
    {
        return format!("<{first}>");
    }
    fn go(shape: &[i64], leaves: &[String], at: &mut usize) -> String {
        let Some((&n, rest)) = shape.split_first() else {
            *at += 1;
            return leaves[*at - 1].clone();
        };
        let items: Vec<String> = (0..n).map(|_| go(rest, leaves, at)).collect();
        format!("[{}]", items.join(", "))
    }
    let mut at = 0;
    format!("<{}>", go(shape, leaves, &mut at))
}

/// 在 `at` 处建 op 的小工具
struct Lower<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: At,
    quantize: bool,
}

impl<'a> Lower<'_, '_, 'a> {
    fn val<T: mlircontext::Op>(&mut self, t: &T) -> ValueId {
        let o = self.rw.create_at(t, self.at);
        self.rw.ssa().op(o).results()[0]
    }

    fn ty(&self, v: ValueId) -> Ty {
        self.rw.ssa().value(v).ty().clone()
    }

    fn constant(&mut self, value: Attr, ty: Ty) -> ValueId {
        self.val(&arith::Constant { value, result: ty, ..Default::default() })
    }

    fn index(&mut self, ctx: &Context, k: i64) -> ValueId {
        self.constant(ctx.attr(AttrData::int(i128::from(k), Some(Ty::INDEX))), Ty::INDEX)
    }

    /// 上游 `tensor::getMixedSizes` 里的动态维（`tensor.dim`）
    fn dynamic_sizes(&mut self, ctx: &Context, v: ValueId) -> Vec<ValueId> {
        let shape = Shaped::of(self.ty(v), ctx).and_then(|s| s.shape.clone()).unwrap_or_default();
        let mut out = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            if matches!(d, Dim::Dynamic) {
                let c = self.index(ctx, i as i64);
                out.push(self.val(&tensor::DimOp { source: v, index: c, result: Ty::INDEX, ..Default::default() }));
            }
        }
        out
    }

    /// 上游 `getScalarOrTensorConstant`：`reference` 是张量时把标量 `s` 铺成同形状
    fn splat(&mut self, ctx: &Context, s: ValueId, reference: Ty, sizes: &[ValueId]) -> ValueId {
        if Shaped::of(reference, ctx).is_none() {
            return s;
        }
        let t = with_elem(ctx, reference, self.ty(s));
        self.val(&tensor::SplatOp { input: s, dynamic_sizes: sizes.to_vec(), aggregate: t, ..Default::default() })
    }

    fn int_to_float(&mut self, v: ValueId, to: Ty, signed: bool) -> ValueId {
        if signed { self.val(&arith::SIToFP { input: v, out: to, ..Default::default() }) } else { self.val(&arith::UIToFP { input: v, out: to, ..Default::default() }) }
    }

    fn is_zero(&self, ctx: &Context, v: ValueId) -> bool {
        self.rw.ssa().value(v).defining::<arith::Constant>().is_some_and(|c| (matches!(ctx.attr_data(c.value), AttrData::Int { .. }) && ctx.attr_data(c.value).as_i64() == Some(0)))
    }

    /// 上游 `quantizeValue` / `dequantizeValue`
    fn convert(&mut self, ctx: &Context, q: &UniformQuantized, input: ValueId, sizes: &[ValueId], scale: ValueId, zero: ValueId) -> ValueId {
        let in_ty = self.ty(input);
        let scale = self.splat(ctx, scale, in_ty, sizes);
        let scale_ty = self.ty(scale);
        if self.quantize {
            let scaled = self.val(&arith::DivF { lhs: input, rhs: scale, result: in_ty, ..Default::default() });
            let mut stored = scaled;
            if !self.is_zero(ctx, zero) {
                let z = self.splat(ctx, zero, in_ty, sizes);
                let z = self.int_to_float(z, scale_ty.clone(), q.signed);
                stored = self.val(&arith::AddF { lhs: scaled, rhs: z, result: in_ty, ..Default::default() });
            }
            let st = with_elem(ctx, in_ty, &q.storage);
            let int = if q.signed { self.val(&arith::FPToSI { input: stored, out: st, ..Default::default() }) } else { self.val(&arith::FPToUI { input: stored, out: st, ..Default::default() }) };
            let Some((lo, hi)) = q.bounds else { return int };
            let lo = self.constant(ctx.attr(AttrData::int(i128::from(lo), Some(q.storage))), q.storage);
            let hi = self.constant(ctx.attr(AttrData::int(i128::from(hi), Some(q.storage))), q.storage);
            let lo = self.splat(ctx, lo, st, sizes);
            let hi = self.splat(ctx, hi, st, sizes);
            return if q.signed {
                let m = self.val(&arith::MaxSI { lhs: int, rhs: lo, result: st, ..Default::default() });
                self.val(&arith::MinSI { lhs: m, rhs: hi, result: st, ..Default::default() })
            } else {
                let m = self.val(&arith::MaxUI { lhs: int, rhs: lo, result: st, ..Default::default() });
                self.val(&arith::MinUI { lhs: m, rhs: hi, result: st, ..Default::default() })
            };
        }
        let mut r = self.int_to_float(input, scale_ty.clone(), q.signed);
        if !self.is_zero(ctx, zero) {
            let z = self.splat(ctx, zero, in_ty, sizes);
            let z = self.int_to_float(z, scale_ty.clone(), q.signed);
            r = self.val(&arith::SubF { lhs: r, rhs: z, result: scale_ty, ..Default::default() });
        }
        self.val(&arith::MulF { lhs: r, rhs: scale, result: scale_ty, ..Default::default() })
    }

    /// 无秩张量摊平：`axis` 为 `Some((轴, 长))` 时摊成 `?x长x?`，否则摊成一维；返回摊平后的值与原形状
    fn flatten(&mut self, ctx: &Context, input: ValueId, axis: Option<(usize, i64)>) -> (ValueId, ValueId) {
        let extent = tensor_of(ctx, vec![Dim::Dynamic], Ty::INDEX);
        let elem = Shaped::of(self.ty(input), ctx).map(|s| s.elem.as_ref().clone()).unwrap_or(Ty::NONE);
        let extent = extent;
        let shape = self.val(&shape::ShapeOfOp { arg: input, result: extent, ..Default::default() });
        let (sizes, flat) = match axis {
            None => {
                let n = self.val(&shape::NumElementsOp { shape, result: Ty::INDEX, ..Default::default() });
                (vec![n], vec![Dim::Dynamic])
            }
            Some((axis, len)) => {
                let a = self.index(ctx, axis as i64);
                let a1 = self.index(ctx, axis as i64 + 1);
                let l = self.rw.create_at(&shape::SplitAtOp { operand: shape, index: a, head: extent, tail: extent, ..Default::default() }, self.at);
                let left = self.rw.ssa().op(l).results()[0];
                let nl = self.val(&shape::NumElementsOp { shape: left, result: Ty::INDEX, ..Default::default() });
                let r = self.rw.create_at(&shape::SplitAtOp { operand: shape, index: a1, head: extent, tail: extent, ..Default::default() }, self.at);
                let right = self.rw.ssa().op(r).results()[1];
                let nr = self.val(&shape::NumElementsOp { shape: right, result: Ty::INDEX, ..Default::default() });
                let n = self.index(ctx, len);
                (vec![nl, n, nr], vec![Dim::Dynamic, Dim::Static(len), Dim::Dynamic])
            }
        };
        let st = tensor_of(ctx, vec![Dim::Static(sizes.len() as i64)], Ty::INDEX);
        let s = self.val(&tensor::FromElementsOp { elements: sizes, result: st, ..Default::default() });
        let v = self.val(&tensor::ReshapeOp { source: input, shape: s, result: tensor_of(flat, elem), ..Default::default() });
        (v, shape)
    }

    fn unflatten(&mut self, ctx: &Context, v: ValueId, shape: ValueId) -> ValueId {
        let elem = Shaped::of(self.ty(v), ctx).map(|s| s.elem.as_ref().clone()).unwrap_or(Ty::NONE);
        let t = ctx.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: None, elem: elem, extras: Default::default() });
        self.val(&tensor::ReshapeOp { source: v, shape, result: t, ..Default::default() })
    }

    /// 常量张量（`leaves` 是元素的文字）
    fn dense(&mut self, ctx: &Context, shape: &[i64], leaves: &[String], elem: Ty) -> ValueId {
        let t = tensor_of(ctx, statics(shape), elem);
        let a = AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&dense_body(shape, leaves)), ty: Some(t.clone()) };
        self.constant(ctx.attr(a), t)
    }

    /// 按通道 / 块取 scale 与 zero point 的 `linalg.generic`（`map` 是 scale / zero point 的索引映射）
    fn generic(&mut self, ctx: &Context, q: &UniformQuantized, input: ValueId, scales: ValueId, zeros: ValueId, map: AffineMap) -> ValueId {
        let in_ty = self.ty(input);
        let rank = Shaped::of(in_ty, ctx).and_then(|s| s.shape.as_ref()).map_or(0, Vec::len) as u32;
        let elem = if self.quantize { q.storage } else { q.expressed.clone() };
        let sizes = self.dynamic_sizes(ctx, input);
        let out_ty = with_elem(ctx, in_ty, &elem);
        let init = self.val(&tensor::EmptyOp { dynamic_sizes: sizes, result: out_ty, ..Default::default() });
        let id = AffineMap { dims: rank, syms: 0, results: (0..rank).map(AffineExpr::Dim).collect() };
        let par = crate::consts::raw_attr(ctx, "linalg.iterator_type", "<parallel>");
        let g = self.rw.create_at(
            &linalg::Generic {
                inputs: vec![input, scales, zeros],
                outputs: vec![init],
                indexing_maps: ctx.attr(AttrData::Array((vec![id.attr(ctx), map.attr(ctx), map.attr(ctx), id.attr(ctx)]).into())),
                iterator_types: ctx.attr(AttrData::Array((vec![par; rank as usize]).into())),
                result_tensors: vec![out_ty],
                ..Default::default()
            },
            self.at,
        );
        let r = self.rw.ssa().op(g).regions()[0];
        let b = self.rw.add_block(r);
        let in_elem = Shaped::of(in_ty, ctx).map(|s| s.elem.as_ref().clone()).unwrap_or(Ty::NONE);
        let h_ty = in_elem;
        let a_in = self.rw.add_arg(b, h_ty);
        let h_ty = q.expressed;
        let a_s = self.rw.add_arg(b, h_ty);
        let h_ty = q.storage;
        let a_z = self.rw.add_arg(b, h_ty);
        let h_ty = elem;
        self.rw.add_arg(b, h_ty);
        let saved = self.at;
        self.at = At::End(b);
        let res = self.convert(ctx, q, a_in, &[], a_s, a_z);
        self.rw.create_at(&linalg::Yield { values: vec![res], ..Default::default() }, At::End(b));
        self.at = saved;
        self.rw.ssa().op(g).results()[0]
    }

    /// 上游 `convertQuantized`
    fn quantized(&mut self, ctx: &Context, q: &UniformQuantized, input: ValueId) -> Option<ValueId> {
        let unranked = Shaped::of(self.ty(input), ctx).is_some_and(|s| s.shape.is_none());
        match &q.params {
            QuantParams::Layer(s, z) => {
                let (input, shape) = if unranked { let (v, s) = self.flatten(ctx, input, None); (v, Some(s)) } else { (input, None) };
                let scale = self.constant(Scalar::parse(ctx, s, &q.expressed)?.into_attr(ctx, q.expressed.clone()), q.expressed.clone());
                let zero = self.constant(ctx.attr(AttrData::int(i128::from(z), Some(q.storage))), q.storage);
                let sizes = self.dynamic_sizes(ctx, input);
                let r = self.convert(ctx, q, input, &sizes, scale, zero);
                Some(match shape {
                    Some(s) => self.unflatten(ctx, r, s),
                    None => r,
                })
            }
            QuantParams::Axis(axis, ps) => {
                let (input, shape, axis) = if unranked {
                    let (v, s) = self.flatten(ctx, input, Some((axis, ps.len() as i64)));
                    (v, Some(s), 1)
                } else {
                    (input, None, axis)
                };
                let n = [ps.len() as i64];
                let scales: Vec<String> = ps.iter().map(|p| p.0.clone()).collect();
                let zeros: Vec<String> = ps.iter().map(|p| format!("{}", p.1)).collect();
                let sv = self.dense(ctx, &n, &scales, q.expressed.clone());
                let zv = self.dense(ctx, &n, &zeros, q.storage);
                let rank = Shaped::of(self.ty(input), ctx).and_then(|s| s.shape.as_ref()).map_or(0, Vec::len) as u32;
                let map = AffineMap { dims: rank, syms: 0, results: vec![AffineExpr::Dim(axis as u32)] };
                let r = self.generic(ctx, q, input, sv, zv, map);
                Some(match shape {
                    Some(s) => self.unflatten(ctx, r, s),
                    None => r,
                })
            }
            QuantParams::Sub(blocks, shape, ps) => {
                if unranked {
                    return None;
                }
                let scales: Vec<String> = ps.iter().map(|p| p.0.clone()).collect();
                let zeros: Vec<String> = ps.iter().map(|p| format!("{}", p.1)).collect();
                let sv = self.dense(shape, &scales, q.expressed.clone());
                let zv = self.dense(shape, &zeros, q.storage);
                let rank = Shaped::of(self.ty(input), ctx).and_then(|s| s.shape.as_ref()).map_or(0, Vec::len);
                let mut results = vec![AffineExpr::Const(0); rank];
                for &(d, size) in blocks {
                    *results.get_mut(d)? = AffineExpr::Dim(d as u32).floor_div(AffineExpr::Const(size));
                }
                let map = AffineMap { dims: rank as u32, syms: 0, results };
                Some(self.generic(ctx, q, input, sv, zv, map))
            }
        }
    }

    /// 换掉一个 `quant.qcast` / `quant.dcast`；量化类型不认识时为假
    fn op(mut self, ctx: &Context, o: OpId) -> bool {
        let input = self.rw.ssa().op(o).operands()[0];
        let result = self.rw.ssa().op(o).results()[0];
        let qty = if self.quantize { self.ty(result) } else { self.ty(input) };
        let scalar = Shaped::of(qty, ctx).map_or(qty.clone(), |s| s.elem.as_ref().clone());
        let Some(q) = UniformQuantized::of(scalar, ctx) else { return false };
        // 本 pass 只展开表达类型是 f16 / bf16 / f32 / f64 的
        if !matches!(ctx.ty_data(q.expressed), TypeData::Float(mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16 | mlircontext::FloatKind::F32 | mlircontext::FloatKind::F64)) {
            return false;
        }
        let res_ty = self.ty(result);
        if self.quantize {
            let Some(r) = self.quantized(ctx, &q, input) else { return false };
            let result = res_ty;
            let s = self.val(&quant::StorageCastOp { input: r, result, ..Default::default() });
            self.rw.replace(o, &[s]);
        } else {
            let st = with_elem(ctx, qty, &q.storage);
            let result = st;
            let stored = self.val(&quant::StorageCastOp { input, result, ..Default::default() });
            let Some(r) = self.quantized(ctx, &q, stored) else { return false };
            self.rw.replace(o, &[r]);
        }
        true
    }
}
