//! 跨 lane 数据交换：`amdgpu.swizzle_bitmode`、`permlane_swap`、`permlane_var`、`dpp`

use crate::consts::CtxBuild;
use crate::consts::IrBuild;
use mlircontext::At;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId, Ty, TypeData};
use mlirformat::dialects::{amdgpu, llvm, rocdl};

use super::{I32, attr_bool, bitcast, compose, decompose, i1, i32_attr, int, make};
use crate::passes::conversions::arith_to_llvm::llvm_struct;
use crate::passes::conversions::{Cast, LlvmTypes};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(Swizzle(types)).add(Permlane(types, chipset)).add(PermlaneVar(types, chipset)).add(Dpp(types));
}

/// `amdgpu.swizzle_bitmode` → 逐个 32 位 `rocdl.ds_swizzle`
struct Swizzle(LlvmTypes);

impl<'a> Rule<'a> for Swizzle {
    type Root = amdgpu::SwizzleBitModeOp;

    fn rewrite(&self, r: &amdgpu::SwizzleBitModeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src = Cast::operand(rw, &self.0, r.src, op);
        let Some(parts) = decompose(rw, op, src, I32) else { return false };
        // 第 15 位为 0：位模式 swizzle
        let mask = ctx.attr_data(r.and_mask).as_i64().unwrap_or(0) | (ctx.attr_data(r.or_mask).as_i64().unwrap_or(0) << 5) | (ctx.attr_data(r.xor_mask).as_i64().unwrap_or(0) << 10);
        let m = rw.llvm_const_bits(ctx, 32, (mask) as u64, At::Before(op));
        let out: Vec<_> = parts.into_iter().map(|v| make(rw, op, &rocdl::DsSwizzleOp { src: v, offset: m, res: Ty::I32, ..Default::default() })).collect();
        let st = rw.ty_of(src);
        let v = compose(rw, op, &out, st);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `amdgpu.permlane_swap` → `rocdl.permlane16.swap` / `permlane32.swap`（gfx950+）
struct Permlane(LlvmTypes, Chipset);

impl<'a> Rule<'a> for Permlane {
    type Root = amdgpu::PermlaneSwapOp;

    fn rewrite(&self, r: &amdgpu::PermlaneSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if self.1 < Chipset::new(9, 5, 0) {
            return false;
        }
        let src = Cast::operand(rw, &self.0, r.src, op);
        let Some(parts) = decompose(rw, op, src, I32) else { return false };
        let (fi, bc) = (attr_bool(ctx, &r.fetch_inactive), attr_bool(ctx, &r.bound_ctrl));
        let row = ctx.attr_data(r.row_length).as_i64().unwrap_or(0);
        let mut out = Vec::with_capacity(parts.len());
        for v in parts {
            let vt = rw.ty_of(v);
            let pair = llvm_struct(ctx, &[vt.clone(), vt.clone()]);
            let res = if row == 16 {
                make(rw, op, &rocdl::Permlane16SwapOp { old: v, src: v, fi: i1(ctx, fi), bound_control: i1(ctx, bc), res: pair, ..Default::default() })
            } else {
                make(rw, op, &rocdl::Permlane32SwapOp { old: v, src: v, fi: i1(ctx, fi), bound_control: i1(ctx, bc), res: pair, ..Default::default() })
            };
            let h_res = vt;
            let d0 = make(rw, op, &llvm::ExtractValueOp { container: res, position: ctx.dense_i64(&[0]), res: h_res, ..Default::default() });
            let h_res = vt;
            let d1 = make(rw, op, &llvm::ExtractValueOp { container: res, position: ctx.dense_i64(&[1]), res: h_res, ..Default::default() });
            let h_res = int(ctx, 1);
            let eq = make(rw, op, &llvm::ICmpOp { lhs: d0, rhs: v, predicate: llvm::ICmpPredicate::Eq, res: h_res, ..Default::default() });
            let h_res = vt;
            out.push(make(rw, op, &llvm::SelectOp { condition: eq, true_value: d1, false_value: d0, res: h_res, ..Default::default() }));
        }
        let st = rw.ty_of(src);
        let v = compose(rw, op, &out, st);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `amdgpu.permlane_var` → `rocdl.permlane16.var` / `permlanex16.var`（GFX12+）
struct PermlaneVar(LlvmTypes, Chipset);

impl<'a> Rule<'a> for PermlaneVar {
    type Root = amdgpu::PermlaneVarOp;

    fn rewrite(&self, r: &amdgpu::PermlaneVarOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if self.1 < Chipset::new(12, 0, 0) {
            return false;
        }
        let src = Cast::operand(rw, &self.0, r.src, op);
        let sel = Cast::operand(rw, &self.0, r.selector, op);
        let Some(parts) = decompose(rw, op, src, I32) else { return false };
        let (fi, bc) = (i1(ctx, attr_bool(ctx, &r.fetch_inactive)), i1(ctx, attr_bool(ctx, &r.bound_ctrl)));
        let cross = attr_bool(ctx, &r.cross);
        let out: Vec<_> = parts
            .into_iter()
            .map(|v| {
                if cross {
                    make(rw, op, &rocdl::PermlaneX16VarOp { old: v, src0: v, src1: sel, fi: fi.clone(), bound_control: bc.clone(), res: Ty::I32, ..Default::default() })
                } else {
                    make(rw, op, &rocdl::Permlane16VarOp { old: v, src0: v, src1: sel, fi: fi.clone(), bound_control: bc.clone(), res: Ty::I32, ..Default::default() })
                }
            })
            .collect();
        let st = rw.ty_of(src);
        let v = compose(rw, op, &out, st);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `amdgpu.dpp` → `rocdl.update.dpp`（不足 32 位的先放进 32 位）
struct Dpp(LlvmTypes);

/// `llvm/lib/Target/AMDGPU/SIDefines.h` 的 `DppCtrl`
const ROW_SHL0: i64 = 0x100;
const ROW_SHR0: i64 = 0x110;
const ROW_ROR0: i64 = 0x120;

impl<'a> Rule<'a> for Dpp {
    type Root = amdgpu::DPPOp;

    fn rewrite(&self, r: &amdgpu::DPPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src = Cast::operand(rw, &self.0, r.src, op);
        let old = Cast::operand(rw, &self.0, r.old, op);
        let st = rw.ty_of(src);
        let Some(w) = ctx.bit_width(st) else { return false };
        let float = matches!(ctx.ty_data(st), TypeData::Float(_));
        let llvm_ty = if w < 32 {
            I32
        } else if float {
            ctx.ty(TypeData::Float(if w == 32 { mlircontext::FloatKind::F32 } else { mlircontext::FloatKind::F64 }))
        } else {
            int(ctx, if w == 32 { 32 } else { 64 })
        };
        let src_int = int(ctx, w);
        let widen = |rw: &mut Rewriter<'_, 'a>, v| {
            let vt = rw.ty_of(v);
            let Some(vw) = ctx.bit_width(vt) else { return v };
            if vw > 16 {
                return v;
            }
            let mut v = v;
            if matches!(ctx.ty_data(vt), TypeData::Float(_)) {
                v = bitcast(rw, op, v, src_int.clone());
            }
            let vec = ctx.vector(&[i64::from(32 / vw)], src_int.clone());
            let undef = make(rw, op, &llvm::UndefOp { res: vec, ..Default::default() });
            let zero = rw.llvm_const_bits(ctx, 32, (0) as u64, At::Before(op));
            let h_res = vec;
            let v = make(rw, op, &llvm::InsertElementOp { vector: undef, value: v, position: zero, res: h_res, ..Default::default() });
            bitcast(rw, op, v, llvm_ty.clone())
        };
        let src = widen(rw, src);
        let old = widen(rw, old);
        let arg = || r.perm_argument.as_ref().map_or(0, |a| ctx.attr_data(*a).as_i64().unwrap_or(0));
        let ctrl = match r.kind {
            amdgpu::DPPPerm::quad_perm => match r.perm_argument.map(|x| ctx.attr_data(x)) {
                Some(AttrData::Array(xs)) => xs.iter().enumerate().fold(0, |c, (i, x)| c | (ctx.attr_data(*x).as_i64().unwrap_or(0) << (2 * i))),
                _ => 0,
            },
            amdgpu::DPPPerm::row_shl => arg() + ROW_SHL0,
            amdgpu::DPPPerm::row_shr => arg() + ROW_SHR0,
            amdgpu::DPPPerm::row_ror => arg() + ROW_ROR0,
            amdgpu::DPPPerm::wave_shl => 0x130,
            amdgpu::DPPPerm::wave_rol => 0x134,
            amdgpu::DPPPerm::wave_shr => 0x138,
            amdgpu::DPPPerm::wave_ror => 0x13C,
            amdgpu::DPPPerm::row_mirror => 0x140,
            amdgpu::DPPPerm::row_half_mirror => 0x141,
            amdgpu::DPPPerm::row_bcast_15 => 0x142,
            amdgpu::DPPPerm::row_bcast_31 => 0x143,
        };
        let row_mask = r.row_mask.as_ref().map_or(0xf, |a| ctx.attr_data(*a).as_i64().unwrap_or(0));
        let bank_mask = r.bank_mask.as_ref().map_or(0xf, |a| ctx.attr_data(*a).as_i64().unwrap_or(0));
        let upd = rocdl::DPPUpdateOp { old, src, dpp_ctrl: i32_attr(ctx, ctrl), row_mask: i32_attr(ctx, row_mask), bank_mask: i32_attr(ctx, bank_mask), bound_ctrl: i1(ctx, attr_bool(ctx, &r.bound_ctrl)), res: llvm_ty, ..Default::default() };
        let mut res = make(rw, op, &upd);
        if w < 32 {
            let h_res = src_int;
            res = make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
            if float {
                res = bitcast(rw, op, res, st.clone());
            }
        }
        Cast::replace(rw, op, &[res]);
        true
    }
}
