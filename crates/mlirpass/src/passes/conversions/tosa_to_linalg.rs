//! `TosaToLinalg`：tosa 的逐元素 / 数据搬运类 op → `linalg.generic`（MLIR 的 `-tosa-to-linalg`，
//! `Conversion/TosaToLinalg/TosaToLinalg.cpp`）。
//!
//! 目前做了 `tosa.resize`，三条规则按上游的收益依次尝试：
//! - 高 / 宽从 1 广播出去的先缩成不广播的 `resize`，再 `linalg.generic` 显式广播（`MaterializeResizeBroadcast`）；
//! - 1×1 → 1×1 的只做类型转换与缩放（`ResizeUnaryConverter`）；
//! - 其余按最近邻 / 双线性逐点算（`GenericResizeConverter`）。
//!
//! 部分转换：其余 tosa op 原样留着。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, TypeData, OpId, Sym, Ty, ValueId};
use mlirformat::{AffineExpr, AffineMap, ApFloat, ApInt, Scalar};
use mlirformat::dialects::{arith, linalg, tensor, tosa};
use mlircontext::{At, StaticSingleAssignment};

use super::Lowering;
use super::tosa_to_tensor::{const_shape, dim, groups_attr};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// tosa → linalg
pub struct TosaToLinalg {
    lowering: Lowering,
}

impl Default for TosaToLinalg {
    fn default() -> Self {
        Self::new()
    }
}

impl TosaToLinalg {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        // 同上游的收益：广播 300 > 单元 200 > 通用 100
        rules.add(MaterializeResizeBroadcast).add(ResizeUnary).add(GenericResize);
        Self { lowering: Lowering::partial(rules, &["tosa"]) }
    }
}

impl Pass for TosaToLinalg {
    fn name(&self) -> &str {
        "tosa-to-linalg"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

const DYNAMIC: i64 = Dim::DYNAMIC;

// ---------------------------------------------------------------- 辅助

/// `#linalg.iterator_type<parallel>` × n
fn parallel(n: usize) -> Attr {
    let one = AttrData::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("linalg.iterator_type"), body: Some(Str::from("<parallel>")), params: Vec::new() }), ty: None };
    AttrData::Array(vec![one; n])
}

fn identity(n: u32) -> AffineMap {
    AffineMap { dims: n, syms: 0, results: (0..n).map(AffineExpr::Dim).collect() }
}

fn maps(ms: &[AffineMap]) -> Attr {
    AttrData::Array(ms.iter().map(Attribute::from).collect())
}

/// 只有批维（第 0 维）动态时取 `tensor.dim v, 0`（`checkHasDynamicBatchDims`）；其余维动态返回 `None`
fn dynamic_batch(rw: &mut Rewriter<'_, '_>, values: &[ValueId], output: Ty, before: OpId) -> Option<Vec<ValueId>> {
    let mut tys: Vec<Ty> = values.iter().map(|&v| rw.ty_of(v).clone()).collect();
    tys.push(output.clone());
    let dyn_tys: Vec<Vec<i64>> = tys.iter().filter_map(|t| t.dims()).filter(|d| d.contains(&DYNAMIC)).collect();
    if dyn_tys.is_empty() {
        return Some(Vec::new());
    }
    if dyn_tys.iter().any(|d| d[1..].contains(&DYNAMIC)) {
        return None;
    }
    Some(vec![dim(rw, values[0], 0, before)])
}

/// 在某个 op 之前逐个建 op 的游标（函数体里放在 `linalg.yield` 之前）
struct Body<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
}

impl<'a> Body<'_, '_, 'a> {
    fn i32(&mut self, v: i64) -> ValueId {
        let ty = Ty::I32;
        self.rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(v), ty.clone()), result: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, self.at)
    }

    fn index(&mut self, v: i64) -> ValueId {
        self.rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(v), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, self.at)
    }

    /// 元素类型 `ty` 的常量 `v`（整数或浮点）
    fn scalar(&mut self, ty: Ty, v: f64) -> Option<ValueId> {
        let s = match ty {
            TypeData::Float(k) => Scalar::Float(ApFloat::from_f64(*k, v)?),
            TypeData::Integer { width, .. } => Scalar::Int(ApInt::new(*width, v as i128)),
            _ => return None,
        };
        Some(self.rw.create_value(&arith::Constant { value: s.into_attr(ty.clone()), result: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, self.at))
    }

    fn linalg_index(&mut self, d: i64) -> ValueId {
        self.rw.create_value(&linalg::IndexOp { dim: Attribute::integer(i128::from(d), Ty::I64), result: Ty::INDEX, ..Default::default() }, self.at)
    }

    fn ty(&self, v: ValueId) -> Ty {
        self.rw.ty_of(v).clone()
    }

    fn muli(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MulI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn addi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::AddI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn subi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::SubI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn shli(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::ShLI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn floordivsi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::FloorDivSI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn maxsi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MaxSI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn minsi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MinSI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn mulf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MulF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn addf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::AddF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn subf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::SubF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn divf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::DivF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn sitofp(&mut self, input: ValueId, out: Ty) -> ValueId {
        self.rw.create_value(&arith::SIToFP { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn uitofp(&mut self, input: ValueId, out: Ty) -> ValueId {
        self.rw.create_value(&arith::UIToFP { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn extsi(&mut self, input: ValueId, out: Ty) -> ValueId {
        self.rw.create_value(&arith::ExtSI { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn index_cast(&mut self, input: ValueId, out: Ty) -> ValueId {
        self.rw.create_value(&arith::IndexCast { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn cmpf_oge(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.rw.create_value(&arith::CmpF { predicate: arith::CmpFPredicate::oge, lhs, rhs, result: mlircontext::Ty::I1, ..Default::default() }, self.at)
    }

    fn cmpi_sge(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.rw.create_value(&arith::CmpI { predicate: arith::CmpIPredicate::sge, lhs, rhs, result: mlircontext::Ty::I1, ..Default::default() }, self.at)
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let result = self.ty(true_value);
        self.rw.create_value(&arith::Select { condition, true_value, false_value, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn extract(&mut self, t: ValueId, indices: Vec<ValueId>) -> ValueId {
        let result = self.ty(t).element_type().clone();
        self.rw.create_value(&tensor::ExtractOp { tensor: t, indices, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    /// 夹到 `[min, max]`（`clampIntHelper`，有符号）
    fn clamp(&mut self, v: ValueId, min: ValueId, max: ValueId) -> ValueId {
        let lo = self.maxsi(min, v);
        self.minsi(max, lo)
    }
}

/// 建 `linalg.generic`：`args` 为函数体入口参数的类型；函数体由 `body` 在 `linalg.yield` 前建出，返回让 yield 的值
fn generic<'a>(
    rw: &mut Rewriter<'_, 'a>,
    g: linalg::Generic,
    args: &[Ty],
    before: OpId,
    body: impl FnOnce(&mut Body<'_, '_, 'a>, &[ValueId]) -> Option<ValueId>,
) -> Option<ValueId> {
    let new = rw.create(&g, before);
    let region = rw.ssa().op(new).region(0);
    let block = rw.add_block(region);
    let block_args: Vec<ValueId> = args.iter().map(|t| { let h_ty = rw.ssa().cfg().interners().legacy_ty(&t); rw.add_arg(block, h_ty) }).collect();
    let y = rw.create_at(&linalg::Yield { values: Vec::new(), ..Default::default() }, At::End(block));
    let v = body(&mut Body { rw, at: y }, &block_args)?;
    rw.update(y, &linalg::Yield { values: vec![v], ..Default::default() });
    Some(rw.ssa().op(new).results()[0])
}

/// `tensor.expand_shape`；动态维的大小取源的同一组的 `tensor.dim`
fn expand(rw: &mut Rewriter<'_, '_>, src: ValueId, groups: &[Vec<usize>], result: Ty, before: OpId) -> ValueId {
    let shape = result.dims().unwrap_or_default();
    let mut output_shape = Vec::new();
    for (gi, g) in groups.iter().enumerate() {
        for &d in g {
            if shape[d] == DYNAMIC {
                output_shape.push(dim(rw, src, gi, before));
            }
        }
    }
    let e = tensor::ExpandShapeOp { src, output_shape, reassociation: groups_attr(groups), static_output_shape: Attribute::dense_i64(&shape), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() };
    rw.create_value(&e, before)
}

fn collapse(rw: &mut Rewriter<'_, '_>, src: ValueId, groups: &[Vec<usize>], result: Ty, before: OpId) -> ValueId {
    rw.create_value(&tensor::CollapseShapeOp { src, reassociation: groups_attr(groups), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before)
}

fn empty(rw: &mut Rewriter<'_, '_>, result: Ty, dynamic_sizes: Vec<ValueId>, before: OpId) -> ValueId {
    rw.create_value(&tensor::EmptyOp { dynamic_sizes, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before)
}

// ---------------------------------------------------------------- resize

fn image_dims(rw: &Rewriter<'_, '_>, r: &tosa::ResizeOp) -> Option<(Vec<i64>, Vec<i64>)> {
    let (i, o) = (rw.ty_of(r.input).dims()?, rw.ssa().cfg().interners().legacy_type(r.output).dims()?);
    (i.len() == 4 && o.len() == 4).then_some((i, o))
}

fn supported_mode(r: &tosa::ResizeOp) -> bool {
    matches!(r.mode, tosa::ResizeMode::NEAREST_NEIGHBOR | tosa::ResizeMode::BILINEAR)
}

struct MaterializeResizeBroadcast;

impl<'a> Rule<'a> for MaterializeResizeBroadcast {
    type Root = tosa::ResizeOp;

    fn rewrite(&self, r: &tosa::ResizeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((i, o)) = image_dims(rw, r) else { return false };
        let (batch, channels, ih, iw, oh, ow) = (i[0], i[3], i[1], i[2], o[1], o[2]);
        if (ih != 1 || oh == 1) && (iw != 1 || ow == 1) {
            return false;
        }
        let elem = rw.ssa().cfg().interners().legacy_type(r.output).element_type().clone();
        let resize_shape = [batch, if ih == 1 { 1 } else { oh }, if iw == 1 { 1 } else { ow }, channels];
        let output_ty = rw.ssa().cfg().interners().legacy_ty(&Type::tensor(&resize_shape, elem.clone()));
        let resize = rw.create_value(&tosa::ResizeOp { output: output_ty, ..r.clone() }, op);
        // 合掉单位维
        let mut groups: Vec<Vec<usize>> = vec![vec![0, 1]];
        if ih != 1 {
            groups.push(Vec::new());
        }
        groups.last_mut().map(|g| g.push(2));
        if iw != 1 {
            groups.push(Vec::new());
        }
        groups.last_mut().map(|g| g.push(3));
        let mut collapse_shape = vec![batch];
        if ih != 1 {
            collapse_shape.push(oh);
        }
        if iw != 1 {
            collapse_shape.push(ow);
        }
        collapse_shape.push(channels);
        let collapsed = collapse(rw, resize, &groups, Type::tensor(&collapse_shape, elem.clone()), op);
        // 广播回结果形状
        let mut dyn_sizes = Vec::new();
        if i[0] == DYNAMIC {
            dyn_sizes.push(dim(rw, r.input, 0, op));
        }
        if i[3] == DYNAMIC {
            dyn_sizes.push(dim(rw, r.input, 3, op));
        }
        let init = empty(rw, rw.ssa().cfg().interners().legacy_type(r.output).clone(), dyn_sizes, op);
        let mut in_exprs = vec![AffineExpr::Dim(0)];
        if ih != 1 {
            in_exprs.push(AffineExpr::Dim(1));
        }
        if iw != 1 {
            in_exprs.push(AffineExpr::Dim(2));
        }
        in_exprs.push(AffineExpr::Dim(3));
        let g = linalg::Generic {
            inputs: vec![collapsed],
            outputs: vec![init],
            indexing_maps: maps(&[AffineMap { dims: 4, syms: 0, results: in_exprs }, identity(4)]),
            iterator_types: parallel(4),
            result_tensors: vec![r.output],
            ..Default::default()
        };
        let Some(v) = generic(rw, g, &[elem.clone(), elem], op, |_, args| Some(args[0])) else { return false };
        rw.replace(op, &[v]);
        true
    }
}

struct ResizeUnary;

impl<'a> Rule<'a> for ResizeUnary {
    type Root = tosa::ResizeOp;

    fn rewrite(&self, r: &tosa::ResizeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((i, o)) = image_dims(rw, r) else { return false };
        if i[1] != 1 || i[2] != 1 || o[1] != 1 || o[2] != 1 || !supported_mode(r) {
            return false;
        }
        let in_ty = rw.ty_of(r.input);
        if *in_ty == *rw.ssa().cfg().interners().legacy_type(r.output) {
            rw.replace(op, &[r.input]);
            return true;
        }
        let Some(scale) = const_shape(rw, r.scale) else { return false };
        let bilinear = r.mode == tosa::ResizeMode::BILINEAR;
        let groups = vec![vec![0], vec![1, 2, 3]];
        let (in_e, out_e) = (in_ty.element_type().clone(), rw.ssa().cfg().interners().legacy_type(r.output).element_type().clone());
        let collapsed = collapse(rw, r.input, &groups, Type::tensor(&[i[0], i[3]], in_e.clone()), op);
        let mut dyn_sizes = Vec::new();
        if i[0] == DYNAMIC {
            dyn_sizes.push(dim(rw, r.input, 0, op));
        }
        if i[3] == DYNAMIC {
            dyn_sizes.push(dim(rw, r.input, 3, op));
        }
        let generic_ty = Type::tensor(&[i[0], i[3]], out_e.clone());
        let init = empty(rw, generic_ty.clone(), dyn_sizes, op);
        let g = linalg::Generic {
            inputs: vec![collapsed],
            outputs: vec![init],
            indexing_maps: maps(&[identity(2), identity(2)]),
            iterator_types: parallel(2),
            result_tensors: vec![rw.ssa().cfg().interners().legacy_ty(&generic_ty)],
            ..Default::default()
        };
        let out_e2 = out_e.clone();
        let body = |b: &mut Body<'_, '_, 'a>, args: &[ValueId]| {
            let mut v = args[0];
            if in_e != out_e2 {
                v = b.extsi(v, &out_e2);
                if bilinear && scale[0] != 0 {
                    let s = b.i32(scale[0]);
                    v = b.muli(v, s);
                }
                if bilinear && scale[2] != 0 {
                    let s = b.i32(scale[2]);
                    v = b.muli(v, s);
                }
            }
            Some(v)
        };
        let Some(v) = generic(rw, g, &[in_ty.element_type().clone(), out_e], op, body) else { return false };
        let h2 = rw.ssa().cfg().interners().legacy_type(r.output).clone();
        let e = expand(rw, v, &groups, &h2, op);
        rw.replace(op, &[e]);
        true
    }
}

struct GenericResize;

impl<'a> Rule<'a> for GenericResize {
    type Root = tosa::ResizeOp;

    fn rewrite(&self, r: &tosa::ResizeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((i, _)) = image_dims(rw, r) else { return false };
        let res_e = rw.ssa().cfg().interners().legacy_type(r.output).element_type().clone();
        let float_mode = matches!(res_e, TypeData::Float(_));
        let (image_h, image_w) = (i[1], i[2]);
        let h1 = rw.ssa().cfg().interners().legacy_type(r.output).clone();
        let Some(dyn_sizes) = dynamic_batch(rw, &[r.input], &h1, op) else { return false };
        if !supported_mode(r) {
            return false;
        }
        let (Some(scale), Some(offset), Some(border)) = (const_shape(rw, r.scale), const_shape(rw, r.offset), const_shape(rw, r.border)) else { return false };
        if scale.len() != 4 || offset.len() != 2 || border.len() != 2 {
            return false;
        }
        let init = empty(rw, rw.ssa().cfg().interners().legacy_type(r.output).clone(), dyn_sizes, op);
        let g = linalg::Generic {
            inputs: Vec::new(),
            outputs: vec![init],
            indexing_maps: maps(&[identity(4)]),
            iterator_types: parallel(4),
            result_tensors: vec![r.output],
            ..Default::default()
        };
        let input = r.input;
        let nearest = r.mode == tosa::ResizeMode::NEAREST_NEIGHBOR;
        let body = |b: &mut Body<'_, '_, 'a>, _: &[ValueId]| -> Option<ValueId> {
            let i32t = Ty::I32;
            let batch = b.linalg_index(0);
            let y = b.linalg_index(1);
            let x = b.linalg_index(2);
            let channel = b.linalg_index(3);
            let zero_i32 = b.i32(0);
            let zero_fp = b.scalar(&res_e, 0.0)?;
            let h_max = b.i32(image_h - 1);
            let w_max = b.i32(image_w - 1);
            let in_y = b.index_cast(y, i32t.clone());
            let in_x = b.index_cast(x, i32t.clone());
            let y_scale_n = b.i32(scale[0]);
            let y_scale_d = b.i32(scale[1]);
            let x_scale_n = b.i32(scale[2]);
            let x_scale_d = b.i32(scale[3]);
            let y_offset = b.i32(offset[0]);
            let x_offset = b.i32(offset[1]);
            let _y_border = b.i32(border[0]);
            let _x_border = b.i32(border[1]);
            // 下标与小数部分
            let index_and_delta = |b: &mut Body<'_, '_, 'a>, inv: ValueId, scale_n: ValueId, scale_d: ValueId, off: ValueId, size: i64| -> (ValueId, ValueId) {
                if size == 1 {
                    return (zero_i32, if float_mode { zero_fp } else { zero_i32 });
                }
                let v = b.muli(inv, scale_d);
                let v = b.addi(v, off);
                let index = b.floordivsi(v, scale_n);
                let scaled = b.muli(index, scale_n);
                let rem = b.subi(v, scaled);
                if !float_mode {
                    return (index, rem);
                }
                let r_fp = b.sitofp(rem, &res_e);
                let n_fp = b.uitofp(scale_n, &res_e);
                (index, b.divf(r_fp, n_fp))
            };
            let (iy, dy) = index_and_delta(b, in_y, y_scale_n, y_scale_d, y_offset, image_h);
            let (ix, dx) = index_and_delta(b, in_x, x_scale_n, x_scale_d, x_offset, image_w);
            if nearest {
                let one = b.i32(1);
                let nearest_index = |b: &mut Body<'_, '_, 'a>, val: ValueId, dval: ValueId, scale: ValueId, max: ValueId, size: i64| -> Option<ValueId> {
                    if size == 1 {
                        return Some(b.index(0));
                    }
                    let pred = if float_mode {
                        let h = b.scalar(&res_e, 0.5)?;
                        b.cmpf_oge(dval, h)
                    } else {
                        let twice = b.shli(dval, one);
                        b.cmpi_sge(twice, scale)
                    };
                    let off = b.select(pred, one, zero_i32);
                    let v = b.addi(val, off);
                    let v = b.clamp(v, zero_i32, max);
                    Some(b.index_cast(v, Ty::INDEX))
                };
                let iy = nearest_index(b, iy, dy, y_scale_n, h_max, image_h)?;
                let ix = nearest_index(b, ix, dx, x_scale_n, w_max, image_w)?;
                return Some(b.extract(input, vec![batch, iy, ix, channel]));
            }
            // 双线性
            let one = b.i32(1);
            let clamped = |b: &mut Body<'_, '_, 'a>, v: ValueId, max: ValueId| -> (ValueId, ValueId) {
                let v1 = b.addi(v, one);
                let v0 = b.clamp(v, zero_i32, max);
                let v1 = b.clamp(v1, zero_i32, max);
                (b.index_cast(v0, Ty::INDEX), b.index_cast(v1, Ty::INDEX))
            };
            let (y0, y1) = clamped(b, iy, h_max);
            let (x0, x1) = clamped(b, ix, w_max);
            let mut y0x0 = b.extract(input, vec![batch, y0, x0, channel]);
            let mut y0x1 = b.extract(input, vec![batch, y0, x1, channel]);
            let mut y1x0 = b.extract(input, vec![batch, y1, x0, channel]);
            let mut y1x1 = b.extract(input, vec![batch, y1, x1, channel]);
            if float_mode {
                let one_f = b.scalar(&res_e, 1.0)?;
                let interpolate = |b: &mut Body<'_, '_, 'a>, v0: ValueId, v1: ValueId, delta: ValueId, size: i64| -> ValueId {
                    if size == 1 {
                        return v0;
                    }
                    let om = b.subf(one_f, delta);
                    let m0 = b.mulf(v0, om);
                    let m1 = b.mulf(v1, delta);
                    b.addf(m0, m1)
                };
                let top = interpolate(b, y0x0, y0x1, dx, image_w);
                let bottom = interpolate(b, y1x0, y1x1, dx, image_w);
                return Some(interpolate(b, top, bottom, dy, image_h));
            }
            y0x0 = b.extsi(y0x0, &res_e);
            y0x1 = b.extsi(y0x1, &res_e);
            y1x0 = b.extsi(y1x0, &res_e);
            y1x1 = b.extsi(y1x1, &res_e);
            let res_w = res_e.bit_width()?;
            let (mut dx, mut dy) = (dx, dy);
            if res_w > 32 {
                dx = b.extsi(dx, &res_e);
                dy = b.extsi(dy, &res_e);
            }
            let (mut ysn, mut xsn) = (y_scale_n, x_scale_n);
            if res_w > 32 {
                ysn = b.extsi(y_scale_n, &res_e);
                xsn = b.extsi(x_scale_n, &res_e);
            }
            let interpolate = |b: &mut Body<'_, '_, 'a>, v0: ValueId, v1: ValueId, w1: ValueId, scale: ValueId, size: i64| -> ValueId {
                if size == 1 {
                    return b.muli(v0, scale);
                }
                let w0 = b.subi(scale, w1);
                let m0 = b.muli(v0, w0);
                let m1 = b.muli(v1, w1);
                b.addi(m0, m1)
            };
            let top = interpolate(b, y0x0, y0x1, dx, xsn, image_w);
            let bottom = interpolate(b, y1x0, y1x1, dx, xsn, image_w);
            Some(interpolate(b, top, bottom, dy, ysn, image_h))
        };
        let Some(v) = generic(rw, g, &[res_e.clone()], op, body) else { return false };
        rw.replace(op, &[v]);
        true
    }
}
