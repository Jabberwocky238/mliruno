//! `AmdgpuEmulateAtomics`：芯片不支持的 `amdgpu.raw_buffer_atomic_*` 换成 load + cmpswap 循环
//! （MLIR 的 `-amdgpu-emulate-atomics`，`EmulateAtomics.cpp`）。
//!
//! 哪些要换（同 MLIR `populateAmdgpuEmulateAtomicsPatterns`）：
//! - fadd：gfx10 全部、早于 gfx908 全部；gfx11 的 f16 / bf16；gfx9（早于 gfx950）的 bf16；
//! - fmax：gfx9 中 gfx90a 及以后除 f64 外全部、更早的全部；
//! - smax / umin：模式在表里但从不判为非法（MLIR 同），不换。
//!
//! 换法：原子 op 前 `raw_buffer_load` 取初值，所在块从原子 op 处切开（后半截带一个参数，就是结果），中间插循环块
//! `loop(prev)`：`arith` 运算 → `raw_buffer_atomic_cmpswap` → 按位比较（浮点先 `arith.bitcast` 成整数，向量先
//! `vector.bitcast` 成 `vector<1xiN>` 再取出）→ 相等跳后半截（带 `prev`），否则带 cmpswap 的结果回到循环。

use crate::consts::CtxBuild;
use mlirformat::Shaped;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, FloatKind, OpId, Signedness, Ty, TypeData, ValueId, Sym, Context};
use mlirformat::dialects::{amdgpu, arith, cf, vector};
use mlircontext::At;

use super::Chipset;
use crate::{Pass, PassError, PassRewriter};

/// amdgpu-emulate-atomics
#[derive(Debug, Clone, Copy)]
pub struct AmdgpuEmulateAtomics {
    chipset: Chipset,
}

impl AmdgpuEmulateAtomics {
    pub fn new(chipset: Chipset) -> Self {
        Self { chipset }
    }

    /// fadd 在这个芯片上要不要模拟（`elem` 是值的元素类型）
    fn emulate_fadd(&self, ctx: &Context, elem: Ty) -> bool {
        let c = self.chipset;
        let half = matches!(ctx.ty_data(elem), TypeData::Float(FloatKind::F16 | FloatKind::BF16));
        if c.major == 10 || c < Chipset::new(9, 0, 8) {
            return true;
        }
        if c.major == 11 && half {
            return true;
        }
        c.major == 9 && c < Chipset::new(9, 5, 0) && matches!(elem, Ty::BF16)
    }

    /// fmax 在这个芯片上要不要模拟
    fn emulate_fmax(&self, ty: Ty) -> bool {
        let c = self.chipset;
        c.major == 9 && (c < Chipset::new(9, 0, 0xa) || !matches!(ty, Ty::F64))
    }
}

impl<E: Executor + Sync> Pass<E> for AmdgpuEmulateAtomics {
    fn name(&self) -> &str {
        "amdgpu-emulate-atomics"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let ctx = rw.ctx();
        let ops: Vec<OpId> = rw.ssa().op(root).preorder().collect();
        for o in ops {
            if let Some(a) = rw.ssa().op(o).get::<amdgpu::RawBufferAtomicFaddOp>() {
                let ty = rw.ty_of(a.value);
                if self.emulate_fadd(ctx, ctx.elem(ty)) {
                    let parts = Parts { data: a.value, memref: a.memref, indices: a.indices, bounds_check: a.bounds_check, index_offset: a.index_offset, sgpr_offset: a.sgpr_offset, attrs: a.attrs };
                    emulate(rw, o, parts, Kind::AddF);
                }
            } else if let Some(a) = rw.ssa().op(o).get::<amdgpu::RawBufferAtomicFmaxOp>() {
                let ty = rw.ty_of(a.value);
                if self.emulate_fmax(ty) {
                    let parts = Parts { data: a.value, memref: a.memref, indices: a.indices, bounds_check: a.bounds_check, index_offset: a.index_offset, sgpr_offset: a.sgpr_offset, attrs: a.attrs };
                    emulate(rw, o, parts, Kind::MaximumF);
                }
            }
        }
        Ok(())
    }
}

/// 原子 op 里要搬到 load / cmpswap 上的部分
struct Parts {
    data: ValueId,
    memref: ValueId,
    indices: Vec<ValueId>,
    bounds_check: Option<Attr>,
    index_offset: Option<Attr>,
    sgpr_offset: Option<ValueId>,
    attrs: Vec<(Sym, Attr)>,
}

/// 循环里做的运算
#[derive(Clone, Copy)]
enum Kind {
    AddF,
    MaximumF,
}

fn emulate(rw: &mut PassRewriter<'_, '_>, op: OpId, p: Parts, kind: Kind) {
    let ctx = rw.ctx();
    let ty = rw.ty_of(p.data);
    let load = rw.new_value(
        &amdgpu::RawBufferLoadOp { memref: p.memref, indices: p.indices.clone(), bounds_check: p.bounds_check, index_offset: p.index_offset, sgpr_offset: p.sgpr_offset, value: ty, attrs: p.attrs.clone(), ..Default::default() },
        At::Before(op),
    );
    let current = rw.ssa().op(op).parent_block().expect("op 在块里");
    let after = rw.split_block(op);
    let done = rw.add_arg(after, ty);
    let region = rw.ssa().block(after).parent().expect("块在 region 里");
    let k = rw.ssa().block(after).index();
    let lp = rw.insert_block(region, k);
    let prev = rw.add_arg(lp, ty);
    rw.create_at(&cf::Br { dest: lp, dest_operands: alloc::vec![load], ..Default::default() }, At::End(current));
    let operated = match kind {
        Kind::AddF => rw.new_value(&arith::AddF { lhs: p.data, rhs: prev, result: ty, ..Default::default() }, At::End(lp)),
        Kind::MaximumF => rw.new_value(&arith::MaximumF { lhs: p.data, rhs: prev, result: ty, ..Default::default() }, At::End(lp)),
    };
    let res = rw.new_value(
        &amdgpu::RawBufferAtomicCmpswapOp { src: operated, cmp: prev, memref: p.memref, indices: p.indices, bounds_check: p.bounds_check, index_offset: p.index_offset, sgpr_offset: p.sgpr_offset, value: ty, attrs: p.attrs, ..Default::default() },
        At::End(lp),
    );
    // 按位比较：向量先摊成一个整数，浮点先 bitcast 成同宽整数（MLIR 同，次序也同）
    let mut prev_cmp = flatten(rw, prev, lp);
    let mut res_cmp = flatten(rw, res, lp);
    if let TypeData::Float(_) = ctx.ty_data(ty) {
        let int = ctx.int(ctx.bit_width(ty).unwrap_or(32));
        prev_cmp = rw.new_value(&arith::Bitcast { input: prev, out: int, ..Default::default() }, At::End(lp));
        res_cmp = rw.new_value(&arith::Bitcast { input: res, out: int, ..Default::default() }, At::End(lp));
    }
    let i1 = TypeData::Integer { signedness: Signedness::Signless, width: 1 };
    let result_ty = i1;
    let leave = rw.new_value(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: res_cmp, rhs: prev_cmp, result: ctx.ty(result_ty), ..Default::default() }, At::End(lp));
    rw.create_at(
        &cf::CondBr { condition: leave, true_dest: after, true_dest_operands: alloc::vec![prev], false_dest: lp, false_dest_operands: alloc::vec![res], ..Default::default() },
        At::End(lp),
    );
    let old = rw.ssa().op(op).results()[0];
    rw.replace_all_uses(old, done);
    rw.erase(op);
}

/// 向量值摊成一个整数（`vector.bitcast` 成 `vector<1xiN>` 再 `vector.extract [0]`）；不是向量时原样返回
fn flatten(rw: &mut PassRewriter<'_, '_>, v: ValueId, blk: mlircontext::BlockId) -> ValueId {
    let ctx = rw.ctx();
    let ty = rw.ty_of(v);
    let (Some(n), Some(w)) = (ctx.element_count(ty), ctx.bit_width(ctx.elem(ty))) else { return v };
    if Shaped::of(ty, ctx).is_none() {
        return v;
    }
    let int = TypeData::Integer { signedness: Signedness::Signless, width: w * n as u32 };
    let result_ty = ctx.scalable_vector(&[1], &[false], ctx.ty(int.clone()));
    let cast = rw.new_value(&vector::BitCastOp { source: v, result: result_ty, ..Default::default() }, At::End(blk));
    rw.new_value(&vector::ExtractOp { source: cast, static_position: ctx.dense_i64(&[0]), result: ctx.ty(int), ..Default::default() }, At::End(blk))
}
