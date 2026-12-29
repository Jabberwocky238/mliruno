//! `TosaOptionalDecompositions`：把 `tosa.depthwise_conv2d`（1×1 核）拆成 `mul` + `add`，把 `tosa.transpose_conv2d`
//! 拆成普通 `conv2d` 配合 `reshape` / `transpose` / `reverse` / `pad` / `slice`（MLIR 的 `-tosa-optional-decompositions`，
//! `Dialect/Tosa/Transforms/TosaDecomposeDepthwise.cpp`、`TosaDecomposeTransposeConv.cpp`）。贪心驱动，只用这两条规则加折叠。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId};
use mlirformat::{ApFloat, ApInt, Const, Scalar};
use mlirformat::dialects::tosa;
use StaticSingleAssignment;

use crate::behaviors::{tosa_const_shape, tosa_equalize_ranks, tosa_storage};
use crate::passes::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct TosaOptionalDecompositions {
    driver: Canonicalize,
}

impl Default for TosaOptionalDecompositions {
    fn default() -> Self {
        Self::new()
    }
}

impl TosaOptionalDecompositions {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(TransposeConvNonStrided).add(TransposeConvStrided).add(DepthwiseConv2dIsMul);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for TosaOptionalDecompositions {
    fn name(&self) -> &str {
        "tosa-optional-decompositions"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

// ---------------------------------------------------------------- 辅助

const DYNAMIC: i64 = Dim::DYNAMIC;

/// 零点常量的值（`getInputZeroPoint` 等）
fn zero_point(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<i64> {
    let k = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v)?;
    match k.values.first()? {
        Scalar::Int(i) => i64::try_from(i.signed()).ok(),
        Scalar::Float(f) => Some(f.to_f64() as i64),
        _ => None,
    }
}

/// 非 i8 的零点必须为 0（`verifyZeroPoint`）
fn zero_point_ok(rw: &Rewriter<'_, '_>, v: ValueId, zp: i64) -> bool {
    zp == 0 || matches!(rw.ty_of(v).element_type(), TypeData::Integer { width: 8, .. })
}

/// 元素类型 `elem`、形状 `shape`、值为 `v` 的 splat `tosa.const`；`attr_elem` 是常量属性所用的（存储）元素类型
fn splat_const(rw: &mut Rewriter<'_, '_>, shape: &[i64], elem: Ty, attr_elem: Ty, v: i64, before: OpId) -> Option<ValueId> {
    let s = match attr_elem {
        TypeData::Float(kind) => Scalar::Float(ApFloat::from_f64(*kind, v as f64)?),
        TypeData::Integer { width, .. } => Scalar::Int(ApInt::new(*width, i128::from(v))),
        _ => return None,
    };
    let values = Attribute::from(Const::splat(s, Type::tensor(shape, attr_elem.clone()))).into_static();
    Some(rw.create_value(&tosa::ConstOp { values, output: rw.ssa().cfg().interners().legacy_ty(&rw.ssa().cfg().interners().legacy_type(rw.ssa().cfg().interners().legacy_ty(&Type::tensor(shape, elem.clone())))), ..Default::default() }, before))
}

/// 一元素的填充值常量（`createPadConstTensor`）：类型取 `src` 的元素类型，值用其存储类型
fn pad_const(rw: &mut Rewriter<'_, '_>, src: ValueId, v: i64, before: OpId) -> Option<ValueId> {
    let ty = rw.ty_of(src);
    splat_const(rw, &[1], &ty.element_type().clone(), &tosa_storage(&ty), v, before)
}

fn reshape(rw: &mut Rewriter<'_, '_>, v: ValueId, shape: &[i64], elem: Ty, before: OpId) -> ValueId {
    let s = tosa_const_shape(rw, shape, before);
    rw.create_value(&tosa::ReshapeOp { input1: v, shape: s, output: rw.ssa().cfg().interners().legacy_ty(&Type::tensor(shape, elem.clone())), ..Default::default() }, before)
}

fn reverse(rw: &mut Rewriter<'_, '_>, v: ValueId, axis: i64, before: OpId) -> ValueId {
    let output = rw.ty_of(v);
    rw.create_value(&tosa::ReverseOp { input1: v, axis: Attribute::integer(i128::from(axis), Ty::I32), output: rw.ssa().cfg().interners().legacy_ty(&output), ..Default::default() }, before)
}

fn transpose(rw: &mut Rewriter<'_, '_>, v: ValueId, perms: &[i64], before: OpId) -> ValueId {
    let ty = rw.ty_of(v);
    let shape = ty.dims().unwrap_or_default();
    let out: Vec<i64> = perms.iter().map(|&p| shape[p as usize]).collect();
    let output = Type::tensor(&out, ty.element_type().clone());
    rw.create_value(&tosa::TransposeOp { input1: v, perms: Attribute::dense_i32(perms), output: rw.ssa().cfg().interners().legacy_ty(&output), ..Default::default() }, before)
}

/// `tosa.pad`，结果形状按填充推出（动态维保持动态）
fn pad(rw: &mut Rewriter<'_, '_>, v: ValueId, padding: &[i64], value: ValueId, before: OpId) -> ValueId {
    let ty = rw.ty_of(v);
    let shape: Vec<i64> = ty.dims().unwrap_or_default().iter().enumerate().map(|(i, &d)| if d == DYNAMIC { d } else { d + padding[2 * i] + padding[2 * i + 1] }).collect();
    let p = tosa_const_shape(rw, padding, before);
    rw.create_value(&tosa::PadOp { input1: v, padding: p, pad_const: value, output: rw.ssa().cfg().interners().legacy_ty(&Type::tensor(&shape, ty.element_type().clone())), ..Default::default() }, before)
}

fn ints(a: Attr) -> Option<Vec<i64>> {
    a.ints()
}

/// 除批维外输入、结果都是静态的
fn static_but_batch(input: &[i64], result: &[i64]) -> bool {
    input.len() == 4 && result.len() == 4 && (1..4).all(|i| input[i] != DYNAMIC && result[i] != DYNAMIC)
}

// ---------------------------------------------------------------- depthwise

struct DepthwiseConv2dIsMul;

impl<'a> Rule<'a> for DepthwiseConv2dIsMul {
    type Root = tosa::DepthwiseConv2dOp;

    fn rewrite(&self, r: &tosa::DepthwiseConv2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (in_ty, w_ty) = (rw.ty_of(r.input), rw.ty_of(r.weight));
        let (Some(in_shape), Some(w_shape), Some(out_shape)) = (in_ty.dims(), w_ty.dims(), rw.ssa().cfg().interners().legacy_type(r.output).dims()) else { return false };
        if !static_but_batch(&in_shape, &out_shape) || w_shape.contains(&DYNAMIC) || w_shape.len() != 4 {
            return false;
        }
        if !ints(&r.stride).is_some_and(|s| s.iter().all(|&v| v == 1)) || w_shape[0] != 1 || w_shape[1] != 1 {
            return false;
        }
        let int_or_float = |t: Ty| matches!(t, TypeData::Integer { .. } | TypeData::Float(_));
        let (in_e, w_e, res_e) = (in_ty.element_type().clone(), w_ty.element_type().clone(), rw.ssa().cfg().interners().legacy_type(r.output).element_type().clone());
        if !int_or_float(&in_e) || !int_or_float(&w_e) {
            return false;
        }
        let (Some(izp), Some(wzp)) = (zero_point(rw, r.input_zp), zero_point(rw, r.weight_zp)) else { return false };
        if !zero_point_ok(rw, r.input_zp, izp) || !zero_point_ok(rw, r.weight_zp, wzp) {
            return false;
        }
        let Some(pads) = ints(&r.pad) else { return false };
        // [N, H, W, C] → [N, H, W, C, 1]
        let mut in_shape5 = in_shape.clone();
        in_shape5.push(1);
        let mut input = reshape(rw, r.input, &in_shape5, &in_e, op);
        let mut weight = r.weight;
        if in_e != res_e {
            input = rw.create_value(&tosa::CastOp { input, output: rw.ssa().cfg().interners().legacy_ty(&Type::tensor(&in_shape5, res_e.clone())), ..Default::default() }, op);
        }
        if w_e != res_e {
            weight = rw.create_value(&tosa::CastOp { input: weight, output: rw.ssa().cfg().interners().legacy_ty(&w_ty.with_element(res_e.clone())), ..Default::default() }, op);
        }
        let apply_zp = |rw: &mut Rewriter<'_, 'a>, v: ValueId, zp: i64| -> Option<ValueId> {
            if zp == 0 {
                return Some(v);
            }
            let ty = rw.ty_of(v);
            let e = ty.element_type().clone();
            let ones = vec![1i64; ty.dims()?.len()];
            let c = splat_const(rw, &ones, &e, &e, zp, op)?;
            Some(rw.create_value(&tosa::SubOp { input1: v, input2: c, output: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, op))
        };
        let (Some(i2), Some(w2)) = (apply_zp(rw, input, izp), apply_zp(rw, weight, wzp)) else { return false };
        (input, weight) = (i2, w2);
        let mut padding = vec![0i64; 10];
        for (i, &p) in pads.iter().enumerate() {
            padding[i + 2] = p;
        }
        if padding.iter().any(|&p| p != 0) {
            let Some(zero) = splat_const(rw, &[1], &in_e, &in_e, 0, op) else { return false };
            let cur = rw.ty_of(input).dims().unwrap_or_default();
            let shape: Vec<i64> = cur.iter().enumerate().map(|(i, &d)| if d == DYNAMIC { d } else { d + padding[2 * i] + padding[2 * i + 1] }).collect();
            let p = tosa_const_shape(rw, &padding, op);
            input = rw.create_value(&tosa::PadOp { input1: input, padding: p, pad_const: zero, output: rw.ssa().cfg().interners().legacy_ty(&Type::tensor(&shape, in_e.clone())), ..Default::default() }, op);
        }
        let in_now = rw.ty_of(input);
        let d = in_now.dims().unwrap_or_default();
        let mul_shape = [d[0], d[1], d[2], d[3], w_shape[3]];
        let mul_ty = Type::tensor(&mul_shape, rw.ty_of(weight).element_type().clone());
        let Some((input, weight)) = tosa_equalize_ranks(rw, input, weight, op) else { return false };
        let Some(shift) = splat_const(rw, &[1], Ty::I8, Ty::I8, 0, op) else { return false };
        let output_ty = rw.ssa().cfg().interners().legacy_ty(&mul_ty);
        let mul = rw.create_value(&tosa::MulOp { input1: input, input2: weight, shift, output: output_ty, ..Default::default() }, op);
        let out_e = in_now.element_type().clone();
        let out = reshape(rw, mul, &out_shape, &out_e, op);
        let Some((out, bias)) = tosa_equalize_ranks(rw, out, r.bias, op) else { return false };
        rw.replace_with(op, &tosa::AddOp { input1: out, input2: bias, output: rw.ssa().cfg().interners().legacy_ty(&Type::tensor(&out_shape, out_e)), ..Default::default() })
    }
}

// ---------------------------------------------------------------- transpose_conv2d

struct TransposeConvNonStrided;

impl<'a> Rule<'a> for TransposeConvNonStrided {
    type Root = tosa::TransposeConv2dOp;

    fn rewrite(&self, r: &tosa::TransposeConv2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(stride), Some(out_pad)) = (ints(&r.stride), ints(&r.out_pad)) else { return false };
        if stride.iter().any(|&s| s != 1) || out_pad.len() != 4 {
            return false;
        }
        let (Some(i), Some(o), Some(w), Some(b)) = (rw.ty_of(r.input).dims(), rw.ssa().cfg().interners().legacy_type(r.output).dims(), rw.ty_of(r.weight).dims(), rw.ty_of(r.bias).dims()) else { return false };
        if !static_but_batch(&i, &o) || w.contains(&DYNAMIC) || b.contains(&DYNAMIC) || w.len() != 4 {
            return false;
        }
        let (kh, kw) = (w[1], w[2]);
        let conv_pad = [kh - 1 + out_pad[0], kh - 1 + out_pad[1], kw - 1 + out_pad[2], kw - 1 + out_pad[3]];
        let r1 = reverse(rw, r.weight, 1, op);
        let r2 = reverse(rw, r1, 2, op);
        let conv = tosa::Conv2dOp {
            input: r.input,
            weight: r2,
            bias: r.bias,
            input_zp: r.input_zp,
            weight_zp: r.weight_zp,
            pad: Attribute::dense_i64(&conv_pad),
            stride: Attribute::dense_i64(&stride),
            dilation: Attribute::dense_i64(&[1, 1]),
            acc_type: r.acc_type.clone(),
            local_bound: None,
            output: r.output.clone(),
            ..Default::default()
        };
        rw.replace_with(op, &conv)
    }
}

struct TransposeConvStrided;

impl<'a> Rule<'a> for TransposeConvStrided {
    type Root = tosa::TransposeConv2dOp;

    fn rewrite(&self, r: &tosa::TransposeConv2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(stride), Some(out_pad)) = (ints(&r.stride), ints(&r.out_pad)) else { return false };
        if stride.iter().all(|&s| s == 1) || stride.len() != 2 || out_pad.len() != 4 {
            return false;
        }
        let (in_ty, w_ty, b_ty) = (rw.ty_of(r.input), rw.ty_of(r.weight), rw.ty_of(r.bias));
        let (Some(i), Some(o), Some(w), Some(b)) = (in_ty.dims(), rw.ssa().cfg().interners().legacy_type(r.output).dims(), w_ty.dims(), b_ty.dims()) else { return false };
        if !static_but_batch(&i, &o) || w.contains(&DYNAMIC) || b.contains(&DYNAMIC) || w.len() != 4 {
            return false;
        }
        let (w_e, b_e, res_e) = (w_ty.element_type().clone(), b_ty.element_type().clone(), rw.ssa().cfg().interners().legacy_type(r.output).element_type().clone());
        let batch = i[0];
        let (oc, wh, ww, ic) = (w[0], w[1], w[2], w[3]);
        let (s0, s1) = (stride[0], stride[1]);
        let mut weight_padding = [0i64; 8];
        weight_padding[3] = if wh % s0 != 0 { s0 - wh % s0 } else { 0 };
        weight_padding[5] = if ww % s1 != 0 { s1 - ww % s1 } else { 0 };
        let (Some(izp), Some(wzp)) = (zero_point(rw, r.input_zp), zero_point(rw, r.weight_zp)) else { return false };
        if !zero_point_ok(rw, r.input_zp, izp) || !zero_point_ok(rw, r.weight_zp, wzp) {
            return false;
        }
        let (Some(input_pad_const), Some(weight_pad_const)) = (pad_const(rw, r.input, izp, op), pad_const(rw, r.input, wzp, op)) else { return false };
        let mut weight = pad(rw, r.weight, &weight_padding, weight_pad_const, op);
        let (wh, ww) = (wh + weight_padding[3], ww + weight_padding[5]);
        weight = reshape(rw, weight, &[oc, wh / s0, s0, ww / s1, s1, ic], &w_e, op);
        weight = transpose(rw, weight, &[2, 4, 0, 1, 3, 5], op);
        let restrided = [oc * s0 * s1, wh / s0, ww / s1, ic];
        weight = reshape(rw, weight, &restrided, &w_e, op);
        weight = reverse(rw, weight, 1, op);
        weight = reverse(rw, weight, 2, op);
        let mut input_padding = [0i64; 8];
        input_padding[2] = restrided[1] - 1;
        input_padding[3] = restrided[1] - 1;
        input_padding[4] = restrided[2] - 1;
        input_padding[5] = restrided[2] - 1;
        let input = pad(rw, r.input, &input_padding, input_pad_const, op);
        let Some(zero_bias) = splat_const(rw, &[oc * s0 * s1], &b_e, &b_e, 0, op) else { return false };
        let in_padded = rw.ty_of(input);
        let Some(input_zp) = splat_const(rw, &[1], &tosa_storage(&in_padded), &tosa_storage(&in_padded), izp, op) else { return false };
        let w_now = rw.ty_of(weight);
        let Some(weight_zp) = splat_const(rw, &[1], &tosa_storage(&w_now), &tosa_storage(&w_now), wzp, op) else { return false };
        let ip = in_padded.dims().unwrap_or_default();
        let (conv_h, conv_w) = (ip[1] - restrided[1] + 1, ip[2] - restrided[2] + 1);
        let conv_ty = Type::tensor(&[ip[0], conv_h, conv_w, restrided[0]], res_e.clone());
        let conv = tosa::Conv2dOp {
            input,
            weight,
            bias: zero_bias,
            input_zp,
            weight_zp,
            pad: Attribute::dense_i64(&[0, 0, 0, 0]),
            stride: Attribute::dense_i64(&[1, 1]),
            dilation: Attribute::dense_i64(&[1, 1]),
            acc_type: r.acc_type.clone(),
            local_bound: None,
            output: rw.ssa().cfg().interners().legacy_ty(&conv_ty),
            ..Default::default()
        };
        let mut conv = rw.create_value(&conv, op);
        conv = reshape(rw, conv, &[batch, conv_h, conv_w, s0, s1, oc], &res_e, op);
        conv = transpose(rw, conv, &[0, 1, 3, 2, 4, 5], op);
        let dims1 = [batch, conv_h * s0, conv_w * s1, oc];
        conv = reshape(rw, conv, &dims1, &res_e, op);
        let (slice_top, slice_left) = ((-out_pad[0]).max(0), (-out_pad[2]).max(0));
        let (pad_top, pad_left) = (out_pad[0].max(0), out_pad[2].max(0));
        let slice_h = (dims1[1] - slice_top).min(o[1] - pad_top);
        let slice_w = (dims1[2] - slice_left).min(o[2] - pad_left);
        let begin = [0, slice_top, slice_left, 0];
        let size = [dims1[0], slice_h, slice_w, dims1[3]];
        let start = tosa_const_shape(rw, &begin, op);
        let size_v = tosa_const_shape(rw, &size, op);
        let output_ty = rw.ssa().cfg().interners().legacy_ty(&Type::tensor(&size, res_e.clone()));
        let slice = rw.create_value(&tosa::SliceOp { input1: conv, start, size: size_v, output: output_ty, ..Default::default() }, op);
        let mut result_padding = [0i64; 8];
        result_padding[2] = pad_top;
        result_padding[3] = o[1] - pad_top - slice_h;
        result_padding[4] = pad_left;
        result_padding[5] = o[2] - pad_left - slice_w;
        let Some(zero) = pad_const(rw, slice, 0, op) else { return false };
        let result_pad = pad(rw, slice, &result_padding, zero, op);
        let Some((result_pad, bias)) = tosa_equalize_ranks(rw, result_pad, r.bias, op) else { return false };
        rw.replace_with(op, &tosa::AddOp { input1: result_pad, input2: bias, output: r.output, ..Default::default() })
    }
}
