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

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, FloatKind, OpId, Signedness, Ty, TypeData, ValueId};
use mlirformat::dialects::{amdgpu, arith, cf, vector};
use mlircontext::{At, StaticSingleAssignment};

use super::Chipset;
use crate::passes::conversions::Build;
use crate::{Pass, PassCx, PassError};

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
    fn emulate_fadd(&self, elem: Ty) -> bool {
        let c = self.chipset;
        let half = matches!(elem, TypeData::Float(FloatKind::F16 | FloatKind::BF16));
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

impl Pass for AmdgpuEmulateAtomics {
    fn name(&self) -> &str {
        "amdgpu-emulate-atomics"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            if let Some(a) = b.ssa.op(o).get::<amdgpu::RawBufferAtomicFaddOp>() {
                let ty = b.ty(a.value);
                if self.emulate_fadd(ty.element_type()) {
                    let parts = Parts { data: a.value, memref: a.memref, indices: a.indices, bounds_check: a.bounds_check, index_offset: a.index_offset, sgpr_offset: a.sgpr_offset, attrs: a.attrs };
                    emulate(&mut b, o, parts, Kind::AddF);
                }
            } else if let Some(a) = b.ssa.op(o).get::<amdgpu::RawBufferAtomicFmaxOp>() {
                let ty = b.ty(a.value);
                if self.emulate_fmax(&ty) {
                    let parts = Parts { data: a.value, memref: a.memref, indices: a.indices, bounds_check: a.bounds_check, index_offset: a.index_offset, sgpr_offset: a.sgpr_offset, attrs: a.attrs };
                    emulate(&mut b, o, parts, Kind::MaximumF);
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

fn emulate(b: &mut Build<'_, '_>, op: OpId, p: Parts, kind: Kind) {
    let ty = b.ty(p.data);
    let load = b.value(
        &amdgpu::RawBufferLoadOp { memref: p.memref, indices: p.indices.clone(), bounds_check: p.bounds_check.clone(), index_offset: p.index_offset.clone(), sgpr_offset: p.sgpr_offset, value: b.ssa.cfg().interners().legacy_ty(&ty), attrs: p.attrs.clone(), ..Default::default() },
        At::Before(op),
    );
    let current = b.ssa.op(op).parent_block().expect("op 在块里");
    let after = b.ssa.op_mut(op).split_block();
    let h_ty = b.ssa.cfg().interners().legacy_ty(&ty);
    let done = b.ssa.block_mut(after).add_arg(h_ty, None);
    let region = b.ssa.block(after).parent().expect("块在 region 里");
    let k = b.index_of(after);
    let lp = b.ssa.region_mut(region).insert_block(k);
    let h_ty = b.ssa.cfg().interners().legacy_ty(&ty);
    let prev = b.ssa.block_mut(lp).add_arg(h_ty, None);
    b.op(&cf::Br { dest: lp, dest_operands: alloc::vec![load], ..Default::default() }, At::End(current));
    let operated = match kind {
        Kind::AddF => b.value(&arith::AddF { lhs: p.data, rhs: prev, result: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, At::End(lp)),
        Kind::MaximumF => b.value(&arith::MaximumF { lhs: p.data, rhs: prev, result: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, At::End(lp)),
    };
    let res = b.value(
        &amdgpu::RawBufferAtomicCmpswapOp { src: operated, cmp: prev, memref: p.memref, indices: p.indices, bounds_check: p.bounds_check, index_offset: p.index_offset, sgpr_offset: p.sgpr_offset, value: b.ssa.cfg().interners().legacy_ty(&ty), attrs: p.attrs, ..Default::default() },
        At::End(lp),
    );
    // 按位比较：向量先摊成一个整数，浮点先 bitcast 成同宽整数（MLIR 同，次序也同）
    let mut prev_cmp = flatten(b, prev, lp);
    let mut res_cmp = flatten(b, res, lp);
    if let TypeData::Float(_) = ty {
        let int = TypeData::Integer { signedness: Signedness::Signless, width: ty.bit_width().unwrap_or(32) };
        prev_cmp = b.value(&arith::Bitcast { input: prev, out: b.ssa.cfg().interners().legacy_ty(&int), ..Default::default() }, At::End(lp));
        res_cmp = b.value(&arith::Bitcast { input: res, out: b.ssa.cfg().interners().legacy_ty(&int), ..Default::default() }, At::End(lp));
    }
    let i1 = TypeData::Integer { signedness: Signedness::Signless, width: 1 };
    let result_ty = b.ssa.cfg().interners().legacy_ty(&i1);
    let leave = b.value(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: res_cmp, rhs: prev_cmp, result: result_ty, ..Default::default() }, At::End(lp));
    b.op(
        &cf::CondBr { condition: leave, true_dest: after, true_dest_operands: alloc::vec![prev], false_dest: lp, false_dest_operands: alloc::vec![res], ..Default::default() },
        At::End(lp),
    );
    let old = b.ssa.op(op).result(0);
    b.ssa.value_mut(old).replace_all_uses(done);
    b.ssa.op_mut(op).erase();
}

/// 向量值摊成一个整数（`vector.bitcast` 成 `vector<1xiN>` 再 `vector.extract [0]`）；不是向量时原样返回
fn flatten(b: &mut Build<'_, '_>, v: ValueId, blk: mlircontext::BlockId) -> ValueId {
    let ty = b.ty(v);
    let (Some(n), Some(w)) = (ty.element_count(), ty.element_type().bit_width()) else { return v };
    if ty.shaped().is_none() {
        return v;
    }
    let int = TypeData::Integer { signedness: Signedness::Signless, width: w * n as u32 };
    let result_ty = b.ssa.cfg().interners().legacy_ty(&Type::vector(&[1], &[false], int.clone()));
    let cast = b.value(&vector::BitCastOp { source: v, result: result_ty, ..Default::default() }, At::End(blk));
    b.value(&vector::ExtractOp { source: cast, static_position: Attribute::dense_i64(&[0]), result: b.ssa.cfg().interners().legacy_ty(&int), ..Default::default() }, At::End(blk))
}
