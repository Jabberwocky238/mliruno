//! tosa 方言的规范化规则（MLIR `Dialect/Tosa/IR/TosaCanonicalizations.cpp` 的 `getCanonicalizationPatterns`）：
//!
//! - 池化 / 卷积：前面的 `tosa.pad` 并进 op 自带的 `pad`（`FoldPadToTensorOp`）；单位核的池化取输入；自适应池化的常量参数换成静态池化；
//! - `clamp`：覆盖整个值域取输入，连用合并；
//! - `concat`：单输入取输入（类型不同插 `tensor.cast`），同轴连用展平；
//! - `transpose`：连用合并，不改内存布局的换成 `reshape`；
//! - `slice`：取自 `concat` 的一段改成直接切那个输入；切 `pad` 时收缩填充；`size` 中 -1 对应静态结果维的补成静态；
//! - `cast`：不变窄的连用合并；块缩放来回转换抵消；
//! - `select`：谓词是 `logical_not` 时去掉它并交换两支；`row_gather` 行数为 1 换成 `gather`；
//! - `tile`：只做广播的 `tile` 喂给二元逐元素 op 时去掉。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, TypeData, FloatKind, OpId, Signedness, Sym, Ty, ValueId, Context};
use mlirformat::{ApFloat, Const, Scalar, Shaped};
use mlircontext::Mapping;
use mlirformat::dialects::{tensor, tosa};

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(PadIntoConv2d);
    t.add(PadIntoDepthwiseConv2d);
    t.add(PadIntoMaxPool2d);
    t.add(AvgPool2dIsNoOp);
    t.add(MaxPool2dIsNoOp);
    t.add(AvgPool2dAdaptiveToAvgPool2d);
    t.add(MaxPool2dAdaptiveToMaxPool2d);
    t.add(ConcatOptimization);
    t.add(ConsecutiveConcatOptimization);
    t.add(SelectNotPredicate);
    t.add(ConsolidateTransposeOptimization);
    t.add(TransposeIsReshape);
    t.add(ClampIsNoOp);
    t.add(ClampClampOptimization);
    t.add(ConcatSliceOptimization);
    t.add(PadSliceOptimization);
    t.add(SliceDynamicSizeCanonicalization);
    t.add(NonNarrowingCastsOptimization);
    t.add(CancellingBlockScaledCastsOptimization);
    t.add(CancellingCastToFromBlockScaledOptimization);
    t.add(RowGatherToGather);
    t.add(RemoveBroadcastTileFromBinaryElementwise);
}

// ---------------------------------------------------------------- 辅助

const DYNAMIC: i64 = Shaped::DYNAMIC;

/// 值的元素常量（定义它的 op 能折成常量）
fn konst(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Const> {
    let k = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).filter(|k| k.elements)?;
    Some(Const { ty: k.ty, values: k.values, elements: true })
}

/// 值的整数常量各元素
fn konst_ints(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Vec<i64>> {
    let ctx = rw.ctx();
    konst(rw, v)?.ints(ctx)
}

/// `tosa.const_shape` 给出的各值（`tosa::getConstShapeValues`）
fn const_shape(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Vec<i64>> {
    let ctx = rw.ctx();
    let c = rw.ssa().value(v).defining_op().and_then(|d| rw.ssa().op(d).get::<tosa::ConstShapeOp>())?;
    Const::elements(ctx, c.values)?.ints(ctx)
}

/// 定义 `v` 的 op
fn def_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<OpId> {
    rw.ssa().value(v).defining_op()
}

/// `!tosa.shape<n>`
fn shape_type(ctx: &Context, n: usize) -> Ty {
    crate::consts::raw_type(ctx, "tosa.shape", &alloc::format!("<{n}>"))
}

/// 建 `tosa.const_shape`（`getTosaConstShape`）：动态维写成 -1，全相同时写成 splat
pub(crate) fn tosa_const_shape(rw: &mut Rewriter<'_, '_>, values: &[i64], before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let values: Vec<i64> = values.iter().map(|&v| if v == DYNAMIC { -1 } else { v }).collect();
    let ty = ctx.tensor(&[values.len() as i64], Ty::INDEX);
    let k = Const { ty, values: values.iter().map(|&v| Scalar::Int(mlirformat::ApInt::new(64, i128::from(v)))).collect(), elements: true };
    let values_attr = if values.len() > 1 && values.iter().all(|&v| v == values[0]) { Const::splat(k.at(0), k.ty.clone()) } else { k };
    let op = tosa::ConstShapeOp { values: values_attr.into_attr(ctx), output: shape_type(ctx, values.len()), ..Default::default() };
    rw.create_value(&op, before)
}

/// 秩不同时把低秩的一边在前面补 1 维 `tosa.reshape` 成同秩（`EqualizeRanks`）；形状不兼容返回 `None`
pub(crate) fn tosa_equalize_ranks(rw: &mut Rewriter<'_, '_>, a: ValueId, b: ValueId, before: OpId) -> Option<(ValueId, ValueId)> {
    let ctx = rw.ctx();
    let (ta, tb) = (rw.ty_of(a), rw.ty_of(b));
    let (sa, sb) = (Shaped::dims_of(ta, ctx)?, Shaped::dims_of(tb, ctx)?);
    if sa.len() == sb.len() {
        return Some((a, b));
    }
    let (high, low, low_ty) = if sa.len() > sb.len() { (&sa, &sb, &tb) } else { (&sb, &sa, &ta) };
    let diff = high.len() - low.len();
    let mut shape = vec![1i64; high.len()];
    let fixed = |d: i64| d != 1 && d != DYNAMIC;
    for i in (0..low.len()).rev() {
        let (h, l) = (high[i + diff], low[i]);
        if fixed(l) && fixed(h) && l != h {
            return None;
        }
        shape[i + diff] = l;
    }
    let s = tosa_const_shape(rw, &shape, before);
    let lower = if sa.len() > sb.len() { b } else { a };
    let r = rw.create_value(&tosa::ReshapeOp { input1: lower, shape: s, output: ctx.tensor(&shape, ctx.elem(*low_ty).clone()), ..Default::default() }, before);
    Some(if sa.len() > sb.len() { (a, r) } else { (r, b) })
}

fn ints_attr(ctx: &Context, a: Attr) -> Option<Vec<i64>> {
    Const::ints_of(ctx, a)
}

// ---------------------------------------------------------------- pad 并进池化 / 卷积

/// 前面 `tosa.pad` 的 H / W 填充并进 op 的 `pad`：返回 (pad 的输入, 新的 pad, pad 的填充值)
fn fold_pad(rw: &Rewriter<'_, '_>, input: ValueId, pad: Attr) -> Option<(ValueId, Vec<i64>, ValueId)> {
    let ctx = rw.ctx();
    let (_, p) = def_of(rw, input).and_then(|d| rw.ssa().op(d).get::<tosa::PadOp>().map(|t| (d, t)))?;
    let own = ints_attr(ctx, pad)?;
    if own.len() != 4 {
        return None;
    }
    let padding = konst_ints(rw, p.padding)?;
    if padding.len() != 8 {
        return None;
    }
    if padding[0] != 0 || padding[1] != 0 || padding[6] != 0 || padding[7] != 0 {
        return None;
    }
    let folded = vec![padding[2] + own[0], padding[3] + own[1], padding[4] + own[2], padding[5] + own[3]];
    if folded.iter().any(|&v| v > 8192) {
        return None;
    }
    Some((p.input1, folded, p.pad_const))
}

/// 填充值与输入零点相同（`checkMatchingPadConstAndZp`）
fn pad_const_matches_zp(rw: &Rewriter<'_, '_>, pad_const: ValueId, zp: ValueId) -> bool {
    let (Some(p), Some(z)) = (konst(rw, pad_const), konst(rw, zp)) else { return false };
    if !p.is_splat() || !z.is_splat() {
        return false;
    }
    match (p.at(0), z.at(0)) {
        (Scalar::Float(a), Scalar::Float(b)) => a.to_f64() == b.to_f64(),
        (Scalar::Int(a), Scalar::Int(b)) => a.signed() == b.signed(),
        (Scalar::Int(a), Scalar::Float(b)) | (Scalar::Float(b), Scalar::Int(a)) => a.signed() as f64 == b.to_f64(),
        _ => false,
    }
}

struct PadIntoConv2d;

impl<'a> Rule<'a> for PadIntoConv2d {
    type Root = tosa::Conv2dOp;

    fn rewrite(&self, r: &tosa::Conv2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((input, pad, pad_const)) = fold_pad(rw, r.input, r.pad) else { return false };
        if !pad_const_matches_zp(rw, pad_const, r.input_zp) {
            return false;
        }
        rw.replace_with(op, &tosa::Conv2dOp { input, pad: ctx.dense_i64(&pad), ..r.clone() })
    }
}

struct PadIntoDepthwiseConv2d;

impl<'a> Rule<'a> for PadIntoDepthwiseConv2d {
    type Root = tosa::DepthwiseConv2dOp;

    fn rewrite(&self, r: &tosa::DepthwiseConv2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((input, pad, pad_const)) = fold_pad(rw, r.input, r.pad) else { return false };
        if !pad_const_matches_zp(rw, pad_const, r.input_zp) {
            return false;
        }
        rw.replace_with(op, &tosa::DepthwiseConv2dOp { input, pad: ctx.dense_i64(&pad), ..r.clone() })
    }
}

struct PadIntoMaxPool2d;

impl<'a> Rule<'a> for PadIntoMaxPool2d {
    type Root = tosa::MaxPool2dOp;

    fn rewrite(&self, r: &tosa::MaxPool2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((input, pad, pad_const)) = fold_pad(rw, r.input, r.pad) else { return false };
        let Some(kernel) = ints_attr(ctx, r.kernel) else { return false };
        if kernel.len() != 2 || pad[2] >= kernel[1] || pad[3] >= kernel[1] || pad[0] >= kernel[0] || pad[1] >= kernel[0] {
            return false;
        }
        // 填充值须是元素类型的最小值
        let Some(k) = konst(rw, pad_const) else { return false };
        if ctx.element_count(k.ty) != Some(1) {
            return false;
        }
        let lowest = match (ctx.elem(k.ty), k.at(0)) {
            (TypeData::Float(kind), Scalar::Float(f)) => f == ApFloat::largest(kind, true),
            (TypeData::Integer { signedness: Signedness::Unsigned, .. }, Scalar::Int(i)) => i.is_zero(),
            (TypeData::Integer { width, .. }, Scalar::Int(i)) => i.signed() == -(1i128 << (width - 1)),
            _ => false,
        };
        if !lowest {
            return false;
        }
        rw.replace_with(op, &tosa::MaxPool2dOp { input, pad: ctx.dense_i64(&pad), ..r.clone() })
    }
}

// ---------------------------------------------------------------- 池化

fn all(ctx: &Context, a: Attr, v: i64) -> bool {
    ints_attr(ctx, a).is_some_and(|xs| xs.iter().all(|&x| x == v))
}

struct AvgPool2dIsNoOp;

impl<'a> Rule<'a> for AvgPool2dIsNoOp {
    type Root = tosa::AvgPool2dOp;

    fn rewrite(&self, r: &tosa::AvgPool2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.input);
        if ty != r.output || !matches!(ctx.ty_data(ctx.elem(ty)), TypeData::Float(_)) {
            return false;
        }
        if konst(rw, r.input_zp).is_none() || konst(rw, r.output_zp).is_none() {
            return false;
        }
        if !all(ctx, r.kernel, 1) || !all(ctx, r.stride, 1) || !all(ctx, r.pad, 0) {
            return false;
        }
        rw.replace(op, &[r.input]);
        true
    }
}

struct MaxPool2dIsNoOp;

impl<'a> Rule<'a> for MaxPool2dIsNoOp {
    type Root = tosa::MaxPool2dOp;

    fn rewrite(&self, r: &tosa::MaxPool2dOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.input);
        if ty == r.output && all(ctx, r.kernel, 1) && all(ctx, r.stride, 1) && all(ctx, r.pad, 0) && r.nan_mode == tosa::NanPropagationMode::PROPAGATE {
            rw.replace(op, &[r.input]);
            return true;
        }
        let (Some(i), Some(o)) = (Shaped::dims_of(ty, ctx), Shaped::dims_of(r.output, ctx)) else { return false };
        if i.contains(&DYNAMIC) || o.contains(&DYNAMIC) || i.len() < 3 || o.len() < 3 {
            return false;
        }
        if o[1] != 1 || o[2] != 1 || i[1] != 1 || i[2] != 1 {
            return false;
        }
        rw.replace(op, &[r.input]);
        true
    }
}

struct AvgPool2dAdaptiveToAvgPool2d;

impl<'a> Rule<'a> for AvgPool2dAdaptiveToAvgPool2d {
    type Root = tosa::AvgPool2dAdaptiveOp;

    fn rewrite(&self, r: &tosa::AvgPool2dAdaptiveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (Some(kernel), Some(stride), Some(pad)) = (const_shape(rw, r.kernel), const_shape(rw, r.stride), const_shape(rw, r.pad)) else { return false };
        let new = tosa::AvgPool2dOp {
            input: r.input,
            input_zp: r.input_zp,
            output_zp: r.output_zp,
            kernel: ctx.dense_i64(&kernel),
            stride: ctx.dense_i64(&stride),
            pad: ctx.dense_i64(&pad),
            acc_type: r.acc_type.clone(),
            output: r.output.clone(),
            ..Default::default()
        };
        rw.replace_with(op, &new)
    }
}

struct MaxPool2dAdaptiveToMaxPool2d;

impl<'a> Rule<'a> for MaxPool2dAdaptiveToMaxPool2d {
    type Root = tosa::MaxPool2dAdaptiveOp;

    fn rewrite(&self, r: &tosa::MaxPool2dAdaptiveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (Some(kernel), Some(stride), Some(pad)) = (const_shape(rw, r.kernel), const_shape(rw, r.stride), const_shape(rw, r.pad)) else { return false };
        let new = tosa::MaxPool2dOp {
            input: r.input,
            kernel: ctx.dense_i64(&kernel),
            stride: ctx.dense_i64(&stride),
            pad: ctx.dense_i64(&pad),
            nan_mode: r.nan_mode,
            output: r.output.clone(),
            ..Default::default()
        };
        rw.replace_with(op, &new)
    }
}

// ---------------------------------------------------------------- concat

struct ConcatOptimization;

impl<'a> Rule<'a> for ConcatOptimization {
    type Root = tosa::ConcatOp;

    fn rewrite(&self, r: &tosa::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let [x] = *r.input1 else { return false };
        let xt = rw.ssa().value(x).ty();
        if xt != r.output {
            return rw.replace_with(op, &tensor::CastOp { source: x, dest: r.output, ..Default::default() });
        }
        rw.replace(op, &[x]);
        true
    }
}

/// 外层 `tosa.target_env` 所定级别的张量列表长度上限（`TosaLevel::MAX_TENSOR_LIST_SIZE`）
fn max_tensor_list_size(rw: &Rewriter<'_, '_>, op: OpId) -> Option<usize> {
    let ssa = rw.ssa();
    let env = ssa.op(op).ancestors().find_map(|a| ssa.op(a).data().attr(ssa.ctx(), "tosa.target_env"))?;
    match env.struct_param("level")? {
        "\"8k\"" => Some(64),
        "\"none\"" => Some(256),
        _ => None,
    }
}

struct ConsecutiveConcatOptimization;

impl<'a> Rule<'a> for ConsecutiveConcatOptimization {
    type Root = tosa::ConcatOp;

    fn rewrite(&self, r: &tosa::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let axis = ctx.attr_data(r.axis).as_i64();
        let mut operands = Vec::with_capacity(2 * r.input1.len());
        let mut found = false;
        for &x in &r.input1 {
            match def_of(rw, x).and_then(|d| rw.ssa().op(d).get::<tosa::ConcatOp>().map(|t| (d, t))) {
                Some((_, p)) if ctx.attr_data(p.axis).as_i64() == axis => {
                    found = true;
                    operands.extend_from_slice(&p.input1);
                }
                _ => operands.push(x),
            }
        }
        if !found {
            return false;
        }
        if max_tensor_list_size(rw, op).is_some_and(|m| operands.len() > m) {
            return false;
        }
        rw.replace_with(op, &tosa::ConcatOp { input1: operands, ..r.clone() })
    }
}

// ---------------------------------------------------------------- select

struct SelectNotPredicate;

impl<'a> Rule<'a> for SelectNotPredicate {
    type Root = tosa::SelectOp;

    fn rewrite(&self, r: &tosa::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((_, not)) = def_of(rw, r.input1).and_then(|d| rw.ssa().op(d).get::<tosa::LogicalNotOp>().map(|t| (d, t))) else { return false };
        rw.update(op, &tosa::SelectOp { input1: not.input1, input2: r.input3, input3: r.input2, ..r.clone() })
    }
}

// ---------------------------------------------------------------- transpose

fn perms(ctx: &Context, a: Attr) -> Option<Vec<i64>> {
    Const::ints_of(ctx, a)
}

struct ConsolidateTransposeOptimization;

impl<'a> Rule<'a> for ConsolidateTransposeOptimization {
    type Root = tosa::TransposeOp;

    fn rewrite(&self, r: &tosa::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((_, inner)) = def_of(rw, r.input1).and_then(|d| rw.ssa().op(d).get::<tosa::TransposeOp>().map(|t| (d, t))) else { return false };
        let (Some(outer_p), Some(inner_p)) = (perms(ctx, r.perms), perms(ctx, inner.perms)) else { return false };
        if outer_p.len() != inner_p.len() || outer_p.is_empty() {
            return false;
        }
        let Some(p) = outer_p.iter().map(|&i| usize::try_from(i).ok().and_then(|i| inner_p.get(i).copied())).collect::<Option<Vec<i64>>>() else { return false };
        rw.replace_with(op, &tosa::TransposeOp { input1: inner.input1, perms: ctx.dense_array(32, &p), output: r.output, ..Default::default() })
    }
}

struct TransposeIsReshape;

impl<'a> Rule<'a> for TransposeIsReshape {
    type Root = tosa::TransposeOp;

    fn rewrite(&self, r: &tosa::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if def_of(rw, r.input1).and_then(|d| rw.ssa().op(d).get::<tosa::TransposeOp>().map(|t| (d, t))).is_some() {
            return false;
        }
        let ssa = rw.ssa();
        let result = ssa.op(op).results()[0];
        if ssa.value(result).uses().iter().any(|u| ssa.op(u.op).is::<tosa::TransposeOp>()) {
            return false;
        }
        let Some(shape) = Shaped::dims_of(rw.ty_of(r.input1), ctx) else { return false };
        if shape.iter().filter(|&&d| d == DYNAMIC).count() > 1 {
            return false;
        }
        let Some(p) = perms(ctx, r.perms) else { return false };
        let Some(p) = p.iter().map(|&i| usize::try_from(i).ok().filter(|&i| i < shape.len())).collect::<Option<Vec<usize>>>() else { return false };
        let non_unit: Vec<usize> = p.iter().copied().filter(|&i| shape[i] != 1).collect();
        if non_unit.windows(2).any(|w| w[0] > w[1]) {
            return false;
        }
        let new_shape: Vec<i64> = p.iter().map(|&i| shape[i]).collect();
        let s = tosa_const_shape(rw, &new_shape, op);
        rw.replace_with(op, &tosa::ReshapeOp { input1: r.input1, shape: s, output: r.output, ..Default::default() })
    }
}

// ---------------------------------------------------------------- clamp

/// 属性的标量值
fn scalar(ctx: &Context, a: Attr) -> Option<Scalar> {
    let k = Const::of(ctx, a)?;
    (!k.elements).then(|| k.at(0))
}

/// 存储用的元素类型：量化类型取其存储整数类型（`getStorageElementTypeOrSelf`）
pub(crate) fn tosa_storage(ctx: &Context, ty: Ty) -> Ty {
    let e = ctx.elem(ty);
    if let TypeData::Extended(x) = e
        && x.name == "quant.uniform"
        && let Some(body) = &x.body
    {
        let inner = body.trim_start_matches('<');
        let st = inner.split(|c| c == ':' || c == '<' || c == '>').next().unwrap_or("");
        let unsigned = st.starts_with('u');
        if let Ok(w) = st.trim_start_matches(['u', 'i']).parse::<u32>() {
            return ctx.ty(TypeData::Integer { signedness: if unsigned { Signedness::Unsigned } else { Signedness::Signless }, width: w });
        }
    }
    e.clone()
}

struct ClampIsNoOp;

impl<'a> Rule<'a> for ClampIsNoOp {
    type Root = tosa::ClampOp;

    fn rewrite(&self, r: &tosa::ClampOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.input);
        let elem = ctx.elem(ty);
        let (Some(lo), Some(hi)) = (scalar(ctx, r.min_val), scalar(ctx, r.max_val)) else { return false };
        let no_op = match (elem, lo, hi) {
            (TypeData::Float(_), Scalar::Float(lo), Scalar::Float(hi)) => lo.is_inf() && lo.to_f64() < 0.0 && hi.is_inf() && hi.to_f64() > 0.0,
            (TypeData::Integer { signedness, width }, Scalar::Int(lo), Scalar::Int(hi)) if signedness == Signedness::Unsigned || width == 1 => {
                lo.unsigned() == 0 && hi.unsigned() >= (1u128 << width) - 1
            }
            (TypeData::Integer { width, .. }, Scalar::Int(lo), Scalar::Int(hi)) => lo.signed() <= -(1i128 << (width - 1)) && hi.signed() >= (1i128 << (width - 1)) - 1,
            _ => false,
        };
        if !no_op {
            return false;
        }
        rw.replace(op, &[r.input]);
        true
    }
}

struct ClampClampOptimization;

impl<'a> Rule<'a> for ClampClampOptimization {
    type Root = tosa::ClampOp;

    fn rewrite(&self, r: &tosa::ClampOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use tosa::NanPropagationMode::{IGNORE, PROPAGATE};
        let Some((_, inner)) = def_of(rw, r.input).and_then(|d| rw.ssa().op(d).get::<tosa::ClampOp>().map(|t| (d, t))) else { return false };
        if r.nan_mode == IGNORE && inner.nan_mode == PROPAGATE {
            return false;
        }
        let elem = tosa_storage(ctx, rw.ty_of(r.input));
        let vals = [&r.min_val, &r.max_val, &inner.min_val, &inner.max_val].map(scalar);
        let [Some(a_lo), Some(a_hi), Some(b_lo), Some(b_hi)] = vals else { return false };
        // 以 f64 / i128 比较；取较大的下界、较小的上界（沿用原属性）
        let key = |s: Scalar| -> Option<f64> {
            match s {
                Scalar::Float(f) => Some(f.to_f64()),
                Scalar::Int(i) if matches!(ctx.ty_data(elem), TypeData::Integer { signedness: Signedness::Unsigned, .. }) => Some(i.unsigned() as f64),
                Scalar::Int(i) => Some(i.signed() as f64),
                _ => None,
            }
        };
        let (Some(al), Some(ah), Some(bl), Some(bh)) = (key(a_lo), key(a_hi), key(b_lo), key(b_hi)) else { return false };
        if !(al < bh && bl < ah) {
            return false;
        }
        let min_val = if al >= bl { r.min_val.clone() } else { inner.min_val.clone() };
        let max_val = if ah <= bh { r.max_val.clone() } else { inner.max_val.clone() };
        let nan_mode = if r.nan_mode != inner.nan_mode { IGNORE } else { r.nan_mode };
        rw.replace_with(op, &tosa::ClampOp { input: inner.input, min_val, max_val, nan_mode, output: r.output, ..Default::default() })
    }
}

// ---------------------------------------------------------------- slice

struct ConcatSliceOptimization;

impl<'a> Rule<'a> for ConcatSliceOptimization {
    type Root = tosa::SliceOp;

    fn rewrite(&self, r: &tosa::SliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((_, concat)) = def_of(rw, r.input1).and_then(|d| rw.ssa().op(d).get::<tosa::ConcatOp>().map(|t| (d, t))) else { return false };
        let Some(cs) = Shaped::dims_of(concat.output, ctx) else { return false };
        if cs.contains(&DYNAMIC) {
            return false;
        }
        let Some(axis) = ctx.attr_data(concat.axis).as_i64().and_then(|a| usize::try_from(a).ok()) else { return false };
        let (Some(mut starts), Some(sizes)) = (konst_ints(rw, r.start), konst_ints(rw, r.size)) else { return false };
        if axis >= starts.len() || axis >= sizes.len() {
            return false;
        }
        for &x in &concat.input1 {
            let Some(s) = Shaped::dims_of(rw.ty_of(x), ctx) else { return false };
            if s.contains(&DYNAMIC) {
                return false;
            }
            if starts[axis] >= 0 && starts[axis] + sizes[axis] <= s[axis] {
                let start = tosa_const_shape(rw, &starts, op);
                let size = tosa_const_shape(rw, &sizes, op);
                return rw.replace_with(op, &tosa::SliceOp { input1: x, start, size, output: r.output, ..Default::default() });
            }
            starts[axis] -= s[axis];
        }
        false
    }
}

struct PadSliceOptimization;

impl<'a> Rule<'a> for PadSliceOptimization {
    type Root = tosa::SliceOp;

    fn rewrite(&self, r: &tosa::SliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((pad_op, pad)) = def_of(rw, r.input1).and_then(|d| rw.ssa().op(d).get::<tosa::PadOp>().map(|t| (d, t))) else { return false };
        if rw.ssa().value(r.input1).uses().len() != 1 {
            return false;
        }
        let in_ty = rw.ty_of(pad.input1);
        let (Some(shape), Some(_)) = (Shaped::dims_of(in_ty, ctx), Shaped::dims_of(pad.output, ctx)) else { return false };
        let (Some(paddings), Some(starts), Some(sizes)) = (konst_ints(rw, pad.padding), konst_ints(rw, r.start), konst_ints(rw, r.size)) else { return false };
        let rank = shape.len();
        if paddings.len() != 2 * rank || starts.len() != rank || sizes.len() != rank {
            return false;
        }
        if (0..rank).any(|i| shape[i] == DYNAMIC && (starts[i] != 0 || sizes[i] != -1)) {
            return false;
        }
        let mut new_starts = vec![0i64; rank];
        let mut new_pads = vec![0i64; 2 * rank];
        let mut new_shape = vec![DYNAMIC; rank];
        let mut updated = false;
        for i in 0..rank {
            let (lo, hi) = (paddings[2 * i], paddings[2 * i + 1]);
            let (start, size) = (starts[i], sizes[i]);
            let end = start + size;
            if shape[i] == DYNAMIC {
                new_pads[2 * i] = lo;
                new_pads[2 * i + 1] = hi;
                new_starts[i] = start;
                continue;
            }
            let total = lo + shape[i] + hi;
            if start < 0 || end > total {
                return false;
            }
            new_starts[i] = (start - lo).max(0);
            updated |= new_starts[i] != start;
            let new_lo = (lo - start).max(0);
            let new_hi = (end - (lo + shape[i])).max(0);
            new_pads[2 * i] = new_lo;
            new_pads[2 * i + 1] = new_hi;
            updated |= new_lo != lo || new_hi != hi;
            new_shape[i] = new_lo + shape[i] + new_hi;
        }
        if !updated {
            return false;
        }
        let padding = tosa_const_shape(rw, &new_pads, pad_op);
        let new_pad_ty = ctx.tensor(&new_shape, ctx.elem(in_ty).clone());
        let output_ty = new_pad_ty;
        let new_pad = rw.create_value(&tosa::PadOp { input1: pad.input1, padding, pad_const: pad.pad_const, output: output_ty, ..Default::default() }, pad_op);
        let start = tosa_const_shape(rw, &new_starts, op);
        rw.replace_with(op, &tosa::SliceOp { input1: new_pad, start, size: r.size, output: r.output, ..Default::default() })
    }
}

struct SliceDynamicSizeCanonicalization;

impl<'a> Rule<'a> for SliceDynamicSizeCanonicalization {
    type Root = tosa::SliceOp;

    fn rewrite(&self, r: &tosa::SliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(out) = Shaped::dims_of(r.output, ctx) else { return false };
        let Some(mut sizes) = konst_ints(rw, r.size) else { return false };
        let mut changed = false;
        for (i, s) in sizes.iter_mut().enumerate() {
            if *s == -1 && out.get(i).is_some_and(|&d| d != DYNAMIC) {
                *s = out[i];
                changed = true;
            }
        }
        if !changed {
            return false;
        }
        let size = tosa_const_shape(rw, &sizes, op);
        rw.replace_with(op, &tosa::SliceOp { size, ..r.clone() })
    }
}

// ---------------------------------------------------------------- cast

/// 支持的浮点的 (最大指数, 最小指数, 精度, 有 NaN, 有无穷)
fn float_semantics(k: FloatKind) -> Option<(i32, i32, u32, bool, bool)> {
    Some(match k {
        FloatKind::F8E4M3FN => (8, -6, 4, true, false),
        FloatKind::F8E5M2 => (15, -14, 3, true, true),
        FloatKind::BF16 => (127, -126, 8, true, true),
        FloatKind::F16 => (15, -14, 11, true, true),
        FloatKind::F32 => (127, -126, 24, true, true),
        _ => return None,
    })
}

fn is_narrowing(i: Ty, o: Ty) -> bool {
    match (i, o) {
        (TypeData::Integer { signedness: si, width: wi }, TypeData::Integer { signedness: so, width: wo }) => si != so || wi > wo,
        (TypeData::Float(a), TypeData::Float(b)) => {
            let (Some(a), Some(b)) = (float_semantics(a), float_semantics(b)) else { return true };
            a.0 > b.0 || a.1 < b.1 || a.2 > b.2 || (a.3 && !b.3) || (a.4 && !b.4)
        }
        _ => true,
    }
}

struct NonNarrowingCastsOptimization;

impl<'a> Rule<'a> for NonNarrowingCastsOptimization {
    type Root = tosa::CastOp;

    fn rewrite(&self, r: &tosa::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((_, inner)) = def_of(rw, r.input).and_then(|d| rw.ssa().op(d).get::<tosa::CastOp>().map(|t| (d, t))) else { return false };
        let in_ty = rw.ty_of(inner.input);
        let (a, b, c) = (ctx.elem(in_ty), ctx.elem(inner.output), ctx.elem(r.output));
        let ok = |t: Ty| matches!(ctx.ty_data(t), TypeData::Integer { .. }) || matches!(ctx.ty_data(t), TypeData::Float(k) if float_semantics(*k).is_some());
        if !ok(a) || !ok(b) || !ok(c) {
            return false;
        }
        let f8 = |t: Ty| matches!(ctx.ty_data(t), TypeData::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2));
        let int = |t: Ty| matches!(ctx.ty_data(t), TypeData::Integer { .. });
        let int_of = |t: Ty, w1: u32, w2: u32| matches!(ctx.ty_data(t), TypeData::Integer { width, .. } if width == w1 || width == w2);
        let fk = |t: Ty| if let TypeData::Float(k) = ctx.ty_data(t) { Some(k) } else { None };
        match (fk(a), fk(c)) {
            (Some(FloatKind::F8E5M2), Some(FloatKind::F8E4M3FN)) | (Some(FloatKind::F8E4M3FN), Some(FloatKind::F8E5M2)) => return false,
            (Some(FloatKind::F16), Some(FloatKind::BF16)) | (Some(FloatKind::BF16), Some(FloatKind::F16)) => return false,
            _ => {}
        }
        if (f8(a) && int(c)) || (int(a) && f8(c)) {
            return false;
        }
        if int_of(a, 8, 16) && int_of(c, 64, 64) {
            return false;
        }
        if int_of(a, 1, 64) && !int(c) {
            return false;
        }
        if !int(a) && int_of(c, 1, 64) {
            return false;
        }
        if is_narrowing(a, b) {
            return false;
        }
        rw.replace_with(op, &tosa::CastOp { input: inner.input, output: r.output, ..Default::default() })
    }
}

fn is_block_scaled(t: Ty) -> bool {
    matches!(t, TypeData::Extended(e) if e.name == "tosa.block_scaled")
}

struct CancellingBlockScaledCastsOptimization;

impl<'a> Rule<'a> for CancellingBlockScaledCastsOptimization {
    type Root = tosa::CastOp;

    fn rewrite(&self, r: &tosa::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((_, inner)) = def_of(rw, r.input).and_then(|d| rw.ssa().op(d).get::<tosa::CastOp>().map(|t| (d, t))) else { return false };
        let in_ty = rw.ty_of(inner.input);
        if !is_block_scaled(ctx.elem(in_ty)) || in_ty != r.output {
            return false;
        }
        if !matches!(ctx.elem(inner.output), Ty::F32) {
            return false;
        }
        rw.replace(op, &[inner.input]);
        true
    }
}

struct CancellingCastToFromBlockScaledOptimization;

impl<'a> Rule<'a> for CancellingCastToFromBlockScaledOptimization {
    type Root = tosa::CastToBlockScaledOp;

    fn rewrite(&self, r: &tosa::CastToBlockScaledOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((_, from)) = def_of(rw, r.input_data).and_then(|d| rw.ssa().op(d).get::<tosa::CastFromBlockScaledOp>().map(|t| (d, t))) else { return false };
        if rw.ty_of(from.input_data) != r.output_data || rw.ty_of(from.input_scale) != r.output_scale {
            return false;
        }
        if from.block_size != r.block_size {
            return false;
        }
        rw.replace(op, &[from.input_data, from.input_scale]);
        true
    }
}

// ---------------------------------------------------------------- gather / tile

struct RowGatherToGather;

impl<'a> Rule<'a> for RowGatherToGather {
    type Root = tosa::RowGatherOp;

    fn rewrite(&self, r: &tosa::RowGatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(k) = konst(rw, r.row_count) else { return false };
        if !k.is_splat() || k.at(0).int().map(|i| i.signed()) != Some(1) {
            return false;
        }
        rw.replace_with(op, &tosa::GatherOp { values: r.values, indices: r.indices, output: r.output, ..Default::default() })
    }
}

/// 带 `TosaElementwiseOperator` 特性的二元 op
const BINARY_ELEMENTWISE: &[&str] = &[
    "tosa.add",
    "tosa.arithmetic_right_shift",
    "tosa.bitwise_and",
    "tosa.bitwise_or",
    "tosa.bitwise_xor",
    "tosa.intdiv",
    "tosa.logical_and",
    "tosa.logical_left_shift",
    "tosa.logical_right_shift",
    "tosa.logical_or",
    "tosa.logical_xor",
    "tosa.maximum",
    "tosa.minimum",
    "tosa.pow",
    "tosa.sub",
    "tosa.equal",
    "tosa.greater",
    "tosa.greater_equal",
];

/// 两形状广播后的形状（`OpTrait::util::getBroadcastedShape`）
fn broadcast(a: &[i64], b: &[i64]) -> Option<Vec<i64>> {
    let n = a.len().max(b.len());
    let mut out = vec![0; n];
    for i in 0..n {
        let x = if i < n - a.len() { 1 } else { a[i - (n - a.len())] };
        let y = if i < n - b.len() { 1 } else { b[i - (n - b.len())] };
        out[i] = if x == y {
            x
        } else if x == 1 {
            y
        } else if y == 1 {
            x
        } else if x == DYNAMIC || y == DYNAMIC {
            DYNAMIC
        } else {
            return None;
        };
    }
    Some(out)
}

struct RemoveBroadcastTileFromBinaryElementwise;

impl<'a> Rule<'a> for RemoveBroadcastTileFromBinaryElementwise {
    type Root = tosa::TileOp;

    fn rewrite(&self, r: &tosa::TileOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let out = ssa.op(op).results()[0];
        let [u] = ssa.value(out).uses() else { return false };
        let user = u.op;
        let uref = ssa.op(user);
        let binary = uref.operands().len() == 2 && BINARY_ELEMENTWISE.contains(&uref.name());
        if !binary && !uref.is::<tosa::MulOp>() {
            return false;
        }
        // tile 只展开静态的单位维
        let (Some(i), Some(o)) = (Shaped::dims_of(rw.ty_of(r.input1), ctx), Shaped::dims_of(r.output, ctx)) else { return false };
        let Some(m) = const_shape(rw, r.multiples) else { return false };
        for (k, &x) in m.iter().enumerate() {
            if x == 1 {
                continue;
            }
            if o.get(k) == Some(&DYNAMIC) || i.get(k) != Some(&1) {
                return false;
            }
        }
        let ops = uref.operands();
        let other = if ops[0] == out { ops[1] } else { ops[0] };
        let (Some(other_shape), Some(user_out)) = (Shaped::dims_of(rw.ty_of(other), ctx), uref.results().first().and_then(|&v| Shaped::dims_of(ssa.value(v).ty(), ctx))) else { return false };
        if broadcast(&other_shape, &i).as_deref() != Some(&user_out[..]) {
            return false;
        }
        let mut map = Mapping::new();
        map.map_value(out, r.input1);
        let new = rw.clone(user, &mut map, mlircontext::At::Before(user));
        let results = rw.ssa().op(new).results().to_vec();
        rw.replace(user, &results);
        true
    }
}
