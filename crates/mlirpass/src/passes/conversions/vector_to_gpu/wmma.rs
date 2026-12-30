//! 换成 `gpu.subgroup_mma_*`（MLIR `convertVectorToMMAOps`）

use crate::consts::CtxBuild;
use alloc::string::String;

use mlircontext::{TypeData, OpId, Traits, Ty, Context, TypeTrait};
use mlirformat::{AffineExpr, Const, Shaped};
use mlirformat::dialects::{arith, gpu, vector};

use super::slice::row_stride;
use super::{Mapping, fixed_dims, perm_map};
use crate::{PassCx, Rewriter};

/// 能映射成 `gpu.subgroup_mma_elementwise` 的 op 与其种类名（MLIR `convertElementwiseOpToMMA`）
pub(super) fn elementwise_kind(name: &str) -> Option<gpu::MMAElementwiseOp> {
    Some(match name {
        "arith.addf" => gpu::MMAElementwiseOp::addf,
        "arith.addi" => gpu::MMAElementwiseOp::addi,
        "arith.divf" => gpu::MMAElementwiseOp::divf,
        "arith.divsi" => gpu::MMAElementwiseOp::divs,
        "arith.divui" => gpu::MMAElementwiseOp::divu,
        "arith.extf" => gpu::MMAElementwiseOp::extf,
        "arith.maximumf" => gpu::MMAElementwiseOp::maxf,
        "arith.minimumf" => gpu::MMAElementwiseOp::minf,
        "arith.mulf" => gpu::MMAElementwiseOp::mulf,
        "arith.muli" => gpu::MMAElementwiseOp::muli,
        "arith.negf" => gpu::MMAElementwiseOp::negatef,
        "arith.subf" => gpu::MMAElementwiseOp::subf,
        "arith.subi" => gpu::MMAElementwiseOp::subi,
        "arith.truncf" => gpu::MMAElementwiseOp::truncf,
        _ => return None,
    })
}

/// `!gpu.mma_matrix<形状x元素, "片段">`
fn mma_type(ctx: &Context, shape: &[i64], elem: Ty, frag: &str) -> Ty {
    gpu::MmaMatrix { shape: shape.to_vec(), elem, operand: String::from(frag) }.ty(ctx)
}

/// 片段种类（MLIR `inferFragType`）：唯一使用者是逐元素 op 时看它；是 contract 的左 / 右操作数为 A / B，否则 C
fn frag_type(cx: PassCx<'_>, rw: &Rewriter<'_, '_>, op: OpId) -> &'static str {
    let ssa = rw.ssa();
    let r = ssa.op(op);
    let users: alloc::vec::Vec<OpId> = r.results().iter().flat_map(|&v| ssa.value(v).uses().iter().map(|u| u.op).collect::<alloc::vec::Vec<_>>()).collect();
    if users.len() == 1 && cx.ctx().has_trait(ssa.op(users[0]).data(), Traits::ELEMENTWISE) {
        return frag_type(cx, rw, users[0]);
    }
    let res = r.results().first().copied();
    for &u in &users {
        let Some(c) = ssa.op(u).get::<vector::ContractionOp>() else { continue };
        if Some(c.lhs) == res {
            return "AOp";
        }
        if Some(c.rhs) == res {
            return "BOp";
        }
    }
    "COp"
}

pub(super) fn convert(cx: PassCx<'_>, rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) {
    let ctx = rw.ctx();
    let r = rw.ssa().op(op);
    if let Some(t) = r.get::<vector::TransferReadOp>() {
        let Some(pm) = perm_map(ctx, t.permutation_map) else { return };
        let Some(stride) = row_stride(rw.ssa(), t.base, &pm) else { return };
        let transpose = pm.dims > 0 && pm.results.first() == Some(&AffineExpr::Dim(pm.dims - 1));
        let res = r.results()[0];
        let mut mapped = res;
        let mut elem = ctx.elem(t.vector);
        let frag = frag_type(cx, rw, op);
        let users: alloc::vec::Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
        if users.len() == 1 {
            let u = rw.ssa().op(users[0]);
            let signed = u.is::<arith::ExtSI>();
            if signed || u.is::<arith::ExtUI>() {
                let w = Shaped::int_width_of(ctx.elem(t.vector), ctx).map_or(8, |x| x.0);
                elem = ctx.ty(TypeData::Integer { signedness: if signed { mlircontext::Signedness::Signed } else { mlircontext::Signedness::Unsigned }, width: w });
                mapped = u.results()[0];
            }
        }
        let shape = fixed_dims(ctx, t.vector).unwrap_or_default();
        let load = gpu::SubgroupMmaLoadMatrixOp {
            src_memref: t.base,
            indices: t.indices.clone(),
            lead_dimension: ctx.integer(i128::from(stride), Ty::INDEX),
            transpose,
            res: mma_type(ctx, &shape, elem, frag),
            ..Default::default()
        };
        let v = rw.create_value(&load, op);
        map.set(mapped, v);
    } else if let Some(w) = r.get::<vector::TransferWriteOp>() {
        let Some(pm) = perm_map(ctx, w.permutation_map) else { return };
        let Some(stride) = row_stride(rw.ssa(), w.base, &pm) else { return };
        let Some(m) = map.get(w.value_to_store) else { return };
        let st = gpu::SubgroupMmaStoreMatrixOp {
            src: m,
            dst_memref: w.base,
            indices: w.indices.clone(),
            lead_dimension: ctx.integer(i128::from(stride), Ty::INDEX),
            transpose: false,
            ..Default::default()
        };
        rw.create(&st, op);
        rw.erase(op);
    } else if let Some(c) = r.get::<vector::ContractionOp>() {
        let (Some(a), Some(b), Some(acc)) = (map.get(c.lhs), map.get(c.rhs), map.get(c.acc)) else { return };
        let res = rw.ty_of(acc);
        let old = r.results()[0];
        let res_ty = res;
        let v = rw.create_value(&gpu::SubgroupMmaComputeOp { op_a: a, op_b: b, op_c: acc, res: res_ty, ..Default::default() }, op);
        map.set(old, v);
    } else if let Some(k) = r.get::<arith::Constant>() {
        let Some(cv) = Const::of(ctx, k.value) else { return };
        let elem = ctx.elem(k.result);
        let scalar = Const { ty: elem.clone(), values: alloc::vec![cv.values[0]], elements: false }.into_attr(ctx);
        let h_result = elem;
        let s = rw.create_value(&arith::Constant { value: scalar, result: h_result, ..Default::default() }, op);
        let frag = frag_type(cx, rw, op);
        let shape = fixed_dims(ctx, k.result).unwrap_or_default();
        let res_ty = mma_type(ctx, &shape, elem, frag);
        let v = rw.create_value(&gpu::SubgroupMmaConstantMatrixOp { value: s, res: res_ty, ..Default::default() }, op);
        map.set(rw.ssa().op(op).results()[0], v);
    } else if let Some(b) = r.get::<vector::BroadcastOp>() {
        let frag = frag_type(cx, rw, op);
        let shape = fixed_dims(ctx, b.vector).unwrap_or_default();
        let ty = mma_type(ctx, &shape, ctx.elem(b.vector), frag);
        let old = r.results()[0];
        let res_ty = ty;
        let v = rw.create_value(&gpu::SubgroupMmaConstantMatrixOp { value: b.source, res: res_ty, ..Default::default() }, op);
        map.set(old, v);
    } else if let Some(kind) = elementwise_kind(r.name()) {
        let operands = r.operands().to_vec();
        let Some(args) = operands.iter().map(|&v| map.get(v)).collect::<Option<alloc::vec::Vec<_>>>() else { return };
        let Some(mut res) = args.first().map(|&a| rw.ty_of(a).clone()) else { return };
        if matches!(kind, gpu::MMAElementwiseOp::extf | gpu::MMAElementwiseOp::truncf)
            && let Some(gpu::MmaMatrix { shape, operand: frag, .. }) = gpu::MmaMatrix::of(res, ctx)
        {
            let out = rw.ty_of(r.results()[0]);
            res = mma_type(ctx, &shape, ctx.elem(out), &frag);
        }
        let res_v = r.results()[0];
        let res_ty = res;
        let v = rw.create_value(&gpu::SubgroupMmaElementwiseOp { args, op_type: kind, res: res_ty, ..Default::default() }, op);
        map.set(res_v, v);
    }
}
