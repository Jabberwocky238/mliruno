//! `TosaDowngrade1p1To1p0`：把 TOSA 1.1 才有的写法改成 1.0 能表示的（MLIR 的 `-tosa-downgrade-1-1-to-1-0`，
//! `Dialect/Tosa/Transforms/TosaDowngrade1p1To1p0.cpp`）：
//!
//! - `i1` 与 `f32` 互转的 `cast` 经 `i8` 中转；
//! - 布尔值、`i32` 下标的 `gather` / `scatter` 先转 `i8` 再转回；
//! - `matmul_t` 换成 `transpose` 后的 `matmul`，`b` 的批维为 1 而 `a` 不为 1 时再 `tile` 广播。

use crate::consts::CtxBuild;
use mlirformat::Shaped;
use functable::MultiThreadExecutor;
use mlircontext::{FloatKind, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::tosa;
use mlircontext::StaticSingleAssignment;

use crate::behaviors::{tosa_const_shape, tosa_storage};
use crate::passes::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct TosaDowngrade1p1To1p0 {
    driver: Canonicalize,
}

impl Default for TosaDowngrade1p1To1p0 {
    fn default() -> Self {
        Self::new()
    }
}

impl TosaDowngrade1p1To1p0 {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(BoolFp32CastRewrite).add(BoolGatherRewrite).add(BoolScatterRewrite).add(MatMulTRewrite);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for TosaDowngrade1p1To1p0 {
    fn name(&self) -> &str {
        "tosa-downgrade-1-1-to-1-0"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

fn is_i1(ctx: &Context, t: Ty) -> bool {
    ctx.elem(t) == Ty::I1
}

fn is_i32(ctx: &Context, t: Ty) -> bool {
    ctx.elem(t) == Ty::I32
}

fn is_f32(ctx: &Context, t: Ty) -> bool {
    ctx.elem(t) == Ty::F32
}

fn to_i8(ctx: &Context, t: Ty) -> Ty {
    Shaped::with_elem(t, Ty::I8, ctx)
}

fn cast(rw: &mut Rewriter<'_, '_>, v: ValueId, to: Ty, before: OpId) -> ValueId {
    rw.create_value(&tosa::CastOp { input: v, output: to, ..Default::default() }, before)
}

struct BoolFp32CastRewrite;

impl<'a> Rule<'a> for BoolFp32CastRewrite {
    type Root = tosa::CastOp;

    fn rewrite(&self, r: &tosa::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let in_ty = rw.ty_of(r.input);
        if !((is_f32(ctx, in_ty) && is_i1(ctx, r.output)) || (is_i1(ctx, in_ty) && is_f32(ctx, r.output))) {
            return false;
        }
        let inner = cast(rw, r.input, to_i8(ctx, r.output), op);
        rw.replace_with(op, &tosa::CastOp { input: inner, output: r.output, ..Default::default() })
    }
}

struct BoolGatherRewrite;

impl<'a> Rule<'a> for BoolGatherRewrite {
    type Root = tosa::GatherOp;

    fn rewrite(&self, r: &tosa::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let values_ty = rw.ty_of(r.values);
        if !is_i1(ctx, values_ty) || !is_i32(ctx, rw.ty_of(r.indices)) {
            return false;
        }
        let values = cast(rw, r.values, to_i8(ctx, values_ty), op);
        let output_ty = to_i8(ctx, r.output);
        let gather = rw.create_value(&tosa::GatherOp { values, indices: r.indices, output: output_ty, ..Default::default() }, op);
        rw.replace_with(op, &tosa::CastOp { input: gather, output: r.output, ..Default::default() })
    }
}

struct BoolScatterRewrite;

impl<'a> Rule<'a> for BoolScatterRewrite {
    type Root = tosa::ScatterOp;

    fn rewrite(&self, r: &tosa::ScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let values_ty = rw.ty_of(r.values_in);
        if !is_i1(ctx, values_ty) || !is_i32(ctx, rw.ty_of(r.indices)) {
            return false;
        }
        let input_ty = rw.ty_of(r.input);
        let values_in = cast(rw, r.values_in, to_i8(ctx, values_ty), op);
        let input = cast(rw, r.input, to_i8(ctx, input_ty), op);
        let values_out_ty = to_i8(ctx, r.values_out);
        let scatter = rw.create_value(&tosa::ScatterOp { values_in, indices: r.indices, input, values_out: values_out_ty, ..Default::default() }, op);
        rw.replace_with(op, &tosa::CastOp { input: scatter, output: r.values_out, ..Default::default() })
    }
}

/// TOSA 1.0 的 `matmul` 支持的 (a / b 元素, 结果元素) 组合
fn matmul_types_ok(ctx: &Context, a: Ty, b: Ty, out: Ty) -> bool {
    use FloatKind::{BF16, F8E4M3FN, F8E5M2, F16, F32};
    if a != b {
        return false;
    }
    matches!((ctx.ty_data(a), ctx.ty_data(out)),
        (TypeData::Float(F16), TypeData::Float(F16 | F32))
            | (TypeData::Float(F32), TypeData::Float(F32))
            | (TypeData::Float(BF16), TypeData::Float(F32))
            | (TypeData::Float(F8E5M2 | F8E4M3FN), TypeData::Float(F16))
            | (TypeData::Integer { width: 8, .. }, TypeData::Integer { width: 32, .. })
            | (TypeData::Integer { width: 16, .. }, TypeData::Integer { width: 48, .. })
    )
}

struct MatMulTRewrite;

impl<'a> Rule<'a> for MatMulTRewrite {
    type Root = tosa::MatmulTOp;

    fn rewrite(&self, r: &tosa::MatmulTOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (a_ty, b_ty) = (rw.ty_of(r.a), rw.ty_of(r.b));
        if !matmul_types_ok(ctx, tosa_storage(ctx, a_ty), tosa_storage(ctx, b_ty), tosa_storage(ctx, r.output)) {
            return false;
        }
        let (Some(a), Some(b)) = (Shaped::dims_of(a_ty, ctx), Shaped::dims_of(b_ty, ctx)) else { return false };
        if a.is_empty() || b.len() != 3 {
            return false;
        }
        let (d, n) = (b[0], a[0]);
        if d == Shaped::DYNAMIC || (d == 1 && n == Shaped::DYNAMIC) {
            return false;
        }
        let (w, c) = (b[1], b[2]);
        let elem = ctx.elem(b_ty).clone();
        let transposed = ctx.tensor(&[d, c, w], elem.clone());
        let output_ty = transposed;
        let mut mb = rw.create_value(&tosa::TransposeOp { input1: r.b, perms: ctx.dense_array(32, &[0, 2, 1]), output: output_ty, ..Default::default() }, op);
        if d == 1 && n != 1 {
            let multiples = tosa_const_shape(rw, &[n, 1, 1], op);
            mb = rw.create_value(&tosa::TileOp { input1: mb, multiples, output: ctx.tensor(&[n, c, w], elem), ..Default::default() }, op);
        }
        rw.replace_with(op, &tosa::MatmulOp { a: r.a, b: mb, a_zp: r.a_zp, b_zp: r.b_zp, output: r.output, ..Default::default() })
    }
}
