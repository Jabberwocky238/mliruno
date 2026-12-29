//! 访存：`amdgpu.transpose_load`、`global_transpose_load`、`gather_to_lds`


use mlircontext::{OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{amdgpu, rocdl};

use super::{I32, bitcast, i32_attr, make};
use crate::passes::conversions::vector_to_llvm::element_ptr;
use crate::passes::conversions::{Cast, LlvmTypes};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(TransposeLoad(types, chipset)).add(GlobalTransposeLoad(types, chipset)).add(GatherToLds(types, chipset));
}

const GFX950: Chipset = Chipset::new(9, 5, 0);
const GFX1200: Chipset = Chipset::new(12, 0, 0);
const GFX1250: Chipset = Chipset::new(12, 5, 0);

/// 转置读的结果：16 位以下元素按 i32 向量返回，否则就是转换后的结果类型
fn tr_result(ctx: &Context, types: &LlvmTypes, res: Ty, n: usize, w: u32) -> Ty {
    if w < 16 {
        ctx.vector(&[(n as i64 * i64::from(w)) / 32], I32)
    } else {
        types.convert(ctx, res)
    }
}

/// 结果不同型时 bitcast 回转换后的结果类型，再替换
fn finish(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, op: OpId, v: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    let rt = types.convert(ctx, res);
    let v = if rw.ty_of(v) == rt { v } else { bitcast(rw, op, v, rt) };
    Cast::replace(rw, op, &[v]);
    true
}

/// `amdgpu.transpose_load` → `rocdl.ds.read.tr*`（gfx950）/ `rocdl.ds.load.tr*`（gfx1250+）
struct TransposeLoad(LlvmTypes, Chipset);

impl<'a> Rule<'a> for TransposeLoad {
    type Root = amdgpu::TransposeLoadOp;

    fn rewrite(&self, r: &amdgpu::TransposeLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let c = self.1;
        if c != GFX950 && c < GFX1250 {
            return false;
        }
        let mty = rw.ty_of(r.src);
        if ctx.bit_width(ctx.elem(mty)).is_none_or(|w| w < 8) {
            return false;
        }
        let (Some(n), Some(w)) = (ctx.element_count(r.result), ctx.bit_width(ctx.elem(r.result))) else { return false };
        let new = c >= GFX1250;
        let expect = match (w, new) {
            (4 | 6, _) => 16,
            (8, _) => 8,
            (16, true) => 8,
            (16, false) => 4,
            _ => return false,
        };
        if n != expect {
            return false;
        }
        let Some(ptr) = element_ptr(rw, &self.0, r.src, &r.src_indices, 0, op) else { return false };
        let res = tr_result(ctx, &self.0, r.result, n, w);
        let v = match (w, new) {
            (4, true) => make(rw, op, &rocdl::DsLoadTr4B64Op { ptr, res: res, ..Default::default() }),
            (6, true) => make(rw, op, &rocdl::DsLoadTr6B96Op { ptr, res: res, ..Default::default() }),
            (8, true) => make(rw, op, &rocdl::DsLoadTr8B64Op { ptr, res: res, ..Default::default() }),
            (_, true) => make(rw, op, &rocdl::DsLoadTr16B128Op { ptr, res: res, ..Default::default() }),
            (4, false) => make(rw, op, &rocdl::DsReadTr4B64Op { ptr, res: res, ..Default::default() }),
            (6, false) => make(rw, op, &rocdl::DsReadTr6B96Op { ptr, res: res, ..Default::default() }),
            (8, false) => make(rw, op, &rocdl::DsReadTr8B64Op { ptr, res: res, ..Default::default() }),
            (_, false) => make(rw, op, &rocdl::DsReadTr16B64Op { ptr, res: res, ..Default::default() }),
        };
        let h2 = r.result.clone();
        finish(rw, &self.0, op, v, h2)
    }
}

/// `amdgpu.global_transpose_load` → `rocdl.global.load.tr*`（gfx1200+；4、6 位要 gfx1250+）
struct GlobalTransposeLoad(LlvmTypes, Chipset);

impl<'a> Rule<'a> for GlobalTransposeLoad {
    type Root = amdgpu::GlobalTransposeLoadOp;

    fn rewrite(&self, r: &amdgpu::GlobalTransposeLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let c = self.1;
        if c < GFX1200 {
            return false;
        }
        let (Some(n), Some(w)) = (ctx.element_count(r.result), ctx.bit_width(ctx.elem(r.result))) else { return false };
        if matches!(w, 4 | 6) && c < GFX1250 || !matches!(w, 4 | 6 | 8 | 16) {
            return false;
        }
        // inbounds（3）| nuw（4）
        let Some(ptr) = element_ptr(rw, &self.0, r.src, &r.src_indices, 7, op) else { return false };
        let res = tr_result(ctx, &self.0, r.result, n, w);
        let v = match w {
            4 => make(rw, op, &rocdl::GlobalLoadTr4B64Op { ptr, res: res, ..Default::default() }),
            6 => make(rw, op, &rocdl::GlobalLoadTr6B96Op { ptr, res: res, ..Default::default() }),
            8 => make(rw, op, &rocdl::GlobalLoadTr8B64Op { ptr, res: res, ..Default::default() }),
            _ => make(rw, op, &rocdl::GlobalLoadTr8B128Op { ptr, res: res, ..Default::default() }),
        };
        let h1 = r.result.clone();
        finish(rw, &self.0, op, v, h1)
    }
}

/// `amdgpu.gather_to_lds` → `rocdl.load.to.lds` / `load.async.to.lds`（gfx9、gfx10）
struct GatherToLds(LlvmTypes, Chipset);

impl<'a> Rule<'a> for GatherToLds {
    type Root = amdgpu::GatherToLDSOp;

    fn rewrite(&self, r: &amdgpu::GatherToLDSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let c = self.1;
        if !(9..=10).contains(&c.major) {
            return false;
        }
        let t = &r.transfer_type;
        let Some(bits) = ctx.bit_width(ctx.elem(*t)) else { return false };
        let width = i64::from(bits) * ctx.element_count(*t).unwrap_or(1) as i64 / 8;
        if !matches!(width, 1 | 2 | 4 | 12 | 16) || (c != GFX950 && matches!(width, 12 | 16)) {
            return false;
        }
        let Some(src) = element_ptr(rw, &self.0, r.src, &r.src_indices, 0, op) else { return false };
        let Some(dst) = element_ptr(rw, &self.0, r.dst, &r.dst_indices, 0, op) else { return false };
        let (size, offset) = (i32_attr(ctx, width), i32_attr(ctx, 0));
        if r.async_ {
            rw.create(&rocdl::LoadAsyncToLDSOp { global_ptr: src, lds_ptr: dst, size, offset, ..Default::default() }, op);
        } else {
            rw.create(&rocdl::LoadToLDSOp { global_ptr: src, lds_ptr: dst, size, offset, ..Default::default() }, op);
        }
        Cast::replace(rw, op, &[]);
        true
    }
}
