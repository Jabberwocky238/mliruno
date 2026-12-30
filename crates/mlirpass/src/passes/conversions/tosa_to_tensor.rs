//! `TosaToTensor`：`tosa.reshape` / `slice` / `pad` / `concat` → tensor 方言（MLIR 的 `-tosa-to-tensor`，
//! `Conversion/TosaToTensor/TosaToTensor.cpp`）。
//!
//! 部分转换：其余 tosa op（`const_shape` 等）原样留着。上游 `createOrFold` 的地方照样先建、能折就折
//! （同类型的 `tensor.cast` / 重排直接取源，`divsi x, 1` 取 `x`，`tensor.extract` 常量取标量常量）；op 的创建顺序与上游一致。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, OpId, Signedness, Ty, TypeData, ValueId, Context};
use mlirformat::{ApInt, Const, Shaped};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::{arith, tensor, tosa};
use mlircontext::{At, StaticSingleAssignment};

use super::Lowering;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// tosa 的形状类 op → tensor
pub struct TosaToTensor {
    lowering: Lowering,
}

impl Default for TosaToTensor {
    fn default() -> Self {
        Self::new()
    }
}

impl TosaToTensor {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(Concat).add(Pad).add(Reshape).add(Slice);
        Self { lowering: Lowering::partial(rules, &["tosa"]) }
    }
}

impl<E: Executor + Sync> Pass<E> for TosaToTensor {
    fn name(&self) -> &str {
        "tosa-to-tensor"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.lowering.run((exec, cx), Pass::<E>::name(self), ssa, op)
    }
}

const DYNAMIC: i64 = Shaped::DYNAMIC;

// ---------------------------------------------------------------- 辅助

fn shape_of(ctx: &Context, ty: Ty) -> Vec<i64> {
    Shaped::dims_of(ty, ctx).unwrap_or_default()
}

/// 同元素类型、形状为 `shape` 的张量
fn with_shape(ctx: &Context, ty: Ty, shape: &[i64]) -> Ty {
    ctx.tensor(shape, ctx.elem(ty).clone())
}

/// `tosa.const_shape` 的各值
pub(super) fn const_shape(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Vec<i64>> {
    let ctx = rw.ctx();
    let c = rw.ssa().value(v).defining_op().and_then(|d| rw.ssa().op(d).get::<tosa::ConstShapeOp>())?;
    Const::elements(ctx, c.values)?.ints(ctx)
}

pub(super) fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
    rw.create_value(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, before)
}

/// `tensor.dim v, d`（下标常量先建）
pub(super) fn dim(rw: &mut Rewriter<'_, '_>, v: ValueId, d: usize, before: OpId) -> ValueId {
    let index = index(rw, d as i64, before);
    rw.create_value(&tensor::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before)
}

/// 静态大小或值
#[derive(Clone, Copy, PartialEq, Eq)]
enum Size {
    C(i64),
    V(ValueId),
}

impl Size {
    fn value(self, rw: &mut Rewriter<'_, '_>, before: OpId) -> ValueId {
        match self {
            Size::V(v) => v,
            Size::C(k) => index(rw, k, before),
        }
    }
}

/// 各维大小，动态的建 `tensor.dim`（MLIR `tensor::getMixedSizes`）
fn mixed_sizes(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> Vec<Size> {
    let ctx = rw.ctx();
    let shape = shape_of(ctx, rw.ty_of(v));
    shape.iter().enumerate().map(|(d, &k)| if k == DYNAMIC { Size::V(dim(rw, v, d, before)) } else { Size::C(k) }).collect()
}

/// 拆成动态值与静态数组
fn split(ctx: &Context, xs: &[Size]) -> (Vec<ValueId>, Attr) {
    let dynamic = xs.iter().filter_map(|x| if let Size::V(v) = x { Some(*v) } else { None }).collect();
    let statics: Vec<i64> = xs.iter().map(|x| if let Size::C(k) = x { *k } else { DYNAMIC }).collect();
    (dynamic, ctx.dense_i64(&statics))
}

pub(super) fn groups_attr(ctx: &Context, gs: &[Vec<usize>]) -> Attr {
    let int = |i: usize| ctx.attr(AttrData::Int { value: i as i64, ty: None });
    ctx.attr(AttrData::Array(gs.iter().map(|g| AttrData::Array(g.iter().map(|&i| int(i)).collect())).map(|a| ctx.attr(a)).collect()))
}

/// 类型不同才建 `tensor.cast`（`createOrFold`）
fn cast(rw: &mut Rewriter<'_, '_>, v: ValueId, to: Ty, before: OpId) -> ValueId {
    if rw.ty_of(v) == to {
        return v;
    }
    rw.create_value(&tensor::CastOp { source: v, dest: to, ..Default::default() }, before)
}

// ---------------------------------------------------------------- tosa.reshape

/// 元素是无符号整数的换成同宽的无符号位整数
fn signless(ctx: &Context, ty: Ty) -> Ty {
    match ctx.ty_data(ctx.elem(ty)) {
        TypeData::Integer { signedness: Signedness::Unsigned, width } => Shaped::with_elem(ty, ctx.int(*width), ctx),
        _ => ty.clone(),
    }
}

/// 类型不同时插 `builtin.unrealized_conversion_cast`
fn materialize(rw: &mut Rewriter<'_, '_>, v: ValueId, to: Ty, before: OpId) -> ValueId {
    if rw.ty_of(v) == to {
        return v;
    }
    rw.create_value(&UnrealizedConversionCast { inputs: vec![v], outputs: (&vec![to.clone()]).iter().map(|t| t).copied().collect(), ..Default::default() }, before)
}

/// 目标形状为空时，输入先 cast 成同秩全 1（避免动态形状直接收成零秩）
fn reshape_input_type(ctx: &Context, input: Ty, new_shape: &[i64]) -> Ty {
    if !new_shape.is_empty() {
        return input.clone();
    }
    with_shape(ctx, input, &vec![1; shape_of(ctx, input).len()])
}

/// `expand_shape` 的结果类型：解出 `-1` 占位
fn reshape_expanded_type(ctx: &Context, input: Ty, new_shape: &[i64]) -> Ty {
    if new_shape.is_empty() {
        return with_shape(ctx, input, &[]);
    }
    let in_shape = shape_of(ctx, input);
    let is_static = !in_shape.contains(&DYNAMIC);
    let total: i64 = in_shape.iter().product();
    let mut out: Vec<i64> = new_shape
        .iter()
        .map(|&s| {
            if s >= 0 {
                return s;
            }
            if !is_static {
                return DYNAMIC;
            }
            let rest = -new_shape.iter().product::<i64>();
            if rest == 0 { 0 } else { total / rest }
        })
        .collect();
    if !is_static && !out.contains(&DYNAMIC) {
        out[0] = DYNAMIC;
    }
    with_shape(ctx, input, &out)
}

/// `collapse_shape` 的中间类型
fn reshape_collapsed_type(ctx: &Context, lhs: Ty, rhs: Ty) -> Ty {
    let (l, r) = (shape_of(ctx, lhs), shape_of(ctx, rhs));
    if l.is_empty() || r.is_empty() {
        return with_shape(ctx, lhs, &[]);
    }
    if l.contains(&DYNAMIC) || r.contains(&DYNAMIC) {
        return with_shape(ctx, lhs, &[DYNAMIC]);
    }
    let mut mid = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < l.len() && j < r.len() {
        let (mut ls, mut rs) = (l[i], r[j]);
        while ls != rs && i < l.len() && j < r.len() {
            if ls < rs {
                i += 1;
                if i < l.len() {
                    ls *= l[i];
                }
            } else {
                j += 1;
                if j < r.len() {
                    rs *= r[j];
                }
            }
        }
        if ls == rs {
            mid.push(ls);
        }
        i += 1;
        j += 1;
    }
    with_shape(ctx, lhs, &mid)
}

/// 由大形状 `src` 收到小形状 `dst` 的分组（MLIR `createReassociationMapForCollapse`）
fn collapse_groups(src: &[i64], dst: &[i64]) -> Vec<Vec<usize>> {
    if src.is_empty() || dst.is_empty() {
        return Vec::new();
    }
    if src.contains(&DYNAMIC) || dst.contains(&DYNAMIC) {
        return vec![(0..src.len()).collect()];
    }
    let mut out = vec![Vec::new(); dst.len()];
    let (mut s, mut d) = (0, 0);
    while s < src.len() && d < dst.len() {
        let want = dst[d];
        let mut have = src[s];
        while have < want && s < src.len() {
            out[d].push(s);
            s += 1;
            have *= src.get(s).copied().unwrap_or(1);
        }
        if have == want {
            out[d].push(s);
            s += 1;
            if d == dst.len() - 1 || dst[d + 1] != 1 {
                while s < src.len() && src[s] == 1 {
                    out[d].push(s);
                    s += 1;
                }
            }
        }
        d += 1;
    }
    out
}

/// `collapse_shape`，同类型就是源（`createOrFold`）
fn collapse(rw: &mut Rewriter<'_, '_>, input: ValueId, to: Ty, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let from = rw.ty_of(input);
    if from == to {
        return input;
    }
    let groups = collapse_groups(&shape_of(ctx, from), &shape_of(ctx, to));
    rw.create_value(&tensor::CollapseShapeOp { src: input, reassociation: groups_attr(ctx, &groups), result: to, ..Default::default() }, before)
}

/// `expand_shape`，输出形状由结果类型推（MLIR `inferExpandShapeOutputShape`）；同类型取源，`expand(collapse(x))` 同 x 类型取 x
fn expand(rw: &mut Rewriter<'_, '_>, input: ValueId, to: Ty, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let from = rw.ty_of(input);
    let out = shape_of(ctx, to);
    let groups = collapse_groups(&out, &shape_of(ctx, from));
    let in_sizes = mixed_sizes(rw, input, before);
    let shape: Vec<Size> = if in_sizes.is_empty() {
        vec![Size::C(1); out.len()]
    } else if !out.contains(&DYNAMIC) {
        out.iter().map(|&k| Size::C(k)).collect()
    } else {
        let mut shape: Vec<Size> = out.iter().map(|&k| Size::C(k)).collect();
        for (g, group) in groups.iter().enumerate() {
            let Some(&dyn_dim) = group.iter().find(|&&d| out[d] == DYNAMIC) else { continue };
            let product: i64 = group.iter().filter(|&&d| out[d] != DYNAMIC).map(|&d| out[d]).product();
            let Size::V(size) = in_sizes[g] else { continue };
            let c = index(rw, product, before);
            shape[dyn_dim] = Size::V(if product == 1 { size } else { rw.create_value(&arith::DivSI { lhs: size, rhs: c, result: Ty::INDEX, ..Default::default() }, before) });
        }
        shape
    };
    if from == to {
        return input;
    }
    if let Some(c) = rw.ssa().value(input).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::CollapseShapeOp>())
        && rw.ty_of(c.src) == to
    {
        return c.src;
    }
    let (output_shape, static_output_shape) = split(ctx, &shape);
    rw.create_value(&tensor::ExpandShapeOp { src: input, output_shape, reassociation: groups_attr(ctx, &groups), static_output_shape, result: to, ..Default::default() }, before)
}

/// `tosa.reshape` → `cast`? + `collapse_shape` + `expand_shape` + `cast`?
struct Reshape;

impl<'a> Rule<'a> for Reshape {
    type Root = tosa::ReshapeOp;

    fn rewrite(&self, r: &tosa::ReshapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let input_ty = rw.ty_of(r.input1);
        if Shaped::dims_of(input_ty, ctx).is_none() {
            return false;
        }
        let Some(new_shape) = const_shape(rw, r.shape) else { return false };
        // 类型转换（MLIR `populateTosaTypeConversion`）：无符号整数元素换成无符号位的，两头用 unrealized_conversion_cast 接上
        let input = materialize(rw, r.input1, signless(ctx, input_ty), op);
        let input_ty = rw.ty_of(input);
        let result_ty = signless(ctx, r.output);
        let in_ty = reshape_input_type(ctx, input_ty, &new_shape);
        let expanded_ty = reshape_expanded_type(ctx, in_ty, &new_shape);
        let collapsed_ty = reshape_collapsed_type(ctx, in_ty, expanded_ty);
        let cast_input = cast(rw, input, in_ty, op);
        let collapsed = collapse(rw, cast_input, collapsed_ty, op);
        let expanded = expand(rw, collapsed, expanded_ty, op);
        let result = cast(rw, expanded, result_ty, op);
        let h1 = r.output.clone();
        let result = materialize(rw, result, h1, op);
        rw.replace(op, &[result]);
        true
    }
}

// ---------------------------------------------------------------- tosa.slice

/// `tosa.slice` → `tensor.extract_slice`（大小 -1 即到末尾：`dim - start`）
struct Slice;

impl<'a> Rule<'a> for Slice {
    type Root = tosa::SliceOp;

    fn rewrite(&self, s: &tosa::SliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(rank) = Shaped::dims_of(s.output, ctx).map(|d| d.len()) else { return false };
        let (Some(starts), Some(sizes)) = (const_shape(rw, s.start), const_shape(rw, s.size)) else { return false };
        let mut statics = Vec::new();
        let mut dynamic = Vec::new();
        for (i, &size) in sizes.iter().enumerate() {
            if size != -1 {
                statics.push(size);
                continue;
            }
            statics.push(DYNAMIC);
            let d = dim(rw, s.input1, i, op);
            let offset = index(rw, starts[i], op);
            dynamic.push(rw.create_value(&arith::SubI { lhs: d, rhs: offset, result: Ty::INDEX, ..Default::default() }, op));
        }
        let slice = tensor::ExtractSliceOp {
            source: s.input1,
            sizes: dynamic,
            static_offsets: ctx.dense_i64(&starts),
            static_sizes: ctx.dense_i64(&statics),
            static_strides: ctx.dense_i64(&vec![1; rank]),
            result: s.output,
            ..Default::default()
        };
        let new = rw.create_value(&slice, op);
        rw.replace(op, &[new]);
        // 只给这个 slice 用的 const_shape 一并删掉
        for v in [s.start, s.size] {
            if let Some(d) = rw.ssa().value(v).defining_op()
                && rw.ssa().value(v).uses().is_empty()
            {
                rw.erase(d);
            }
        }
        true
    }
}

// ---------------------------------------------------------------- tosa.pad

/// `tosa.pad` → `tensor.pad`，填充值取 `pad_const` 的第 0 个元素
struct Pad;

impl<'a> Rule<'a> for Pad {
    type Root = tosa::PadOp;

    fn rewrite(&self, p: &tosa::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(padding) = const_shape(rw, p.padding) else { return false };
        let rank = shape_of(ctx, rw.ty_of(p.input1)).len();
        if padding.len() < 2 * rank {
            return false;
        }
        let zero = index(rw, 0, op);
        let pad_ty = rw.ty_of(p.pad_const);
        let elem = ctx.elem(pad_ty).clone();
        let folded = rw
            .ssa()
            .value(p.pad_const)
            .defining_op()
            .and_then(|d| rw.ssa().op(d).get::<tosa::ConstOp>())
            .and_then(|c| Const::elements(ctx, c.values))
            .map(|c| c.at(0));
        let pad_value = match folded {
            Some(s) => rw.create_value(&arith::Constant { value: Const::scalar(s, elem.clone()).into_attr(ctx), result: elem, ..Default::default() }, op),
            None => rw.create_value(&tensor::ExtractOp { tensor: p.pad_const, indices: vec![zero], result: elem, ..Default::default() }, op),
        };
        let (mut low, mut high) = (Vec::new(), Vec::new());
        for i in 0..rank {
            low.push(index(rw, padding[2 * i], op));
            high.push(index(rw, padding[2 * i + 1], op));
        }
        let pad = tensor::PadOp {
            source: p.input1,
            low,
            high,
            static_low: ctx.dense_i64(&vec![DYNAMIC; rank]),
            static_high: ctx.dense_i64(&vec![DYNAMIC; rank]),
            result: p.output,
            ..Default::default()
        };
        let new = rw.create(&pad, op);
        let region = rw.ssa().op(new).regions()[0];
        let block = rw.add_block(region);
        for _ in 0..rank {
            rw.add_arg(block, mlircontext::Ty::INDEX);
        }
        rw.create_at(&tensor::YieldOp { value: pad_value, ..Default::default() }, At::End(block));
        let result = rw.ssa().op(new).results()[0];
        rw.replace(op, &[result]);
        true
    }
}

// ---------------------------------------------------------------- tosa.concat

/// `tosa.concat` → `tensor.empty` + 逐个 `tensor.insert_slice`
struct Concat;

impl<'a> Rule<'a> for Concat {
    type Root = tosa::ConcatOp;

    fn rewrite(&self, c: &tosa::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(result_shape) = Shaped::dims_of(c.output, ctx) else { return false };
        let Some(axis) = ctx.attr_data(c.axis).as_i64() else { return false };
        let axis = axis as usize;
        let rank = result_shape.len();
        let Some(&first) = c.input1.first() else { return false };
        let axis_value = index(rw, axis as i64, op);
        let mut sizes = mixed_sizes(rw, first, op);
        let mut offsets = vec![Size::C(0), sizes[axis]];
        for &arg in &c.input1[1..] {
            let k = shape_of(ctx, rw.ty_of(arg))[axis];
            let size = if k == DYNAMIC { Size::V(rw.create_value(&tensor::DimOp { source: arg, index: axis_value, result: Ty::INDEX, ..Default::default() }, op)) } else { Size::C(k) };
            let total = match (*offsets.last().expect("非空"), size) {
                (Size::C(a), Size::C(b)) => Size::C(a + b),
                (cur, size) => {
                    let (l, r) = (cur.value(rw, op), size.value(rw, op));
                    Size::V(rw.create_value(&arith::AddI { lhs: l, rhs: r, result: Ty::INDEX, ..Default::default() }, op))
                }
            };
            offsets.push(total);
        }
        sizes[axis] = *offsets.last().expect("非空");
        let mut dynamic_sizes = Vec::new();
        for i in 0..rank {
            if result_shape[i] == DYNAMIC {
                dynamic_sizes.push(sizes[i].value(rw, op));
            }
        }
        let result_ty = c.output;
        let mut result = rw.create_value(&tensor::EmptyOp { dynamic_sizes, result: result_ty, ..Default::default() }, op);
        for (&arg, &offset) in c.input1.iter().zip(&offsets) {
            let arg_sizes = mixed_sizes(rw, arg, op);
            let mut offs = vec![Size::C(0); rank];
            offs[axis] = offset;
            let (offsets_v, static_offsets) = split(ctx, &offs);
            let (sizes_v, static_sizes) = split(ctx, &arg_sizes);
            let ty = rw.ty_of(result);
            result = rw.create_value(
                &tensor::InsertSliceOp {
                    source: arg,
                    dest: result,
                    offsets: offsets_v,
                    sizes: sizes_v,
                    static_offsets,
                    static_sizes,
                    static_strides: ctx.dense_i64(&vec![1; rank]),
                    result: ty,
                    ..Default::default()
                },
                op,
            );
        }
        rw.replace(op, &[result]);
        true
    }
}
