//! `AmdgpuToRocdl`：amdgpu 方言 → rocdl / llvm 方言（MLIR 的 `-convert-amdgpu-to-rocdl`，`AMDGPUToROCDL.cpp`）。
//! amdgpu 是非法方言：转完还剩就报错。
//!
//! 各文件：
//! - `lanes`：跨 lane 数据交换（swizzle、permlane、dpp）
//! - `buffer`：缓冲区访存（fat_raw_buffer_cast、raw_buffer_*）
//! - `memory`：访存（transpose_load、global_transpose_load、gather_to_lds）
//! - `sync`：同步（memory_counter_wait、lds_barrier、sched_barrier）
//! - `mfma`：矩阵乘（mfma、scaled_mfma、sparse_mfma）
//! - `wmma`：点积与 WMMA（dot、wmma）
//! - `fp8`：窄浮点打包转换（fp8 / fp6 / fp4 与 f32 / f16 / bf16 互转）

mod buffer;
mod fp8;
mod lanes;
mod memory;
mod mfma;
mod sync;
mod wmma;

use crate::consts::CtxBuild;
use mlirformat::Shaped;
use functable::Executor;
use crate::consts::IrBuild;
use mlircontext::{At, Context};
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Signedness, Ty, TypeData, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;

use super::{Cast, Lowering, LlvmTypes};
use crate::{Chipset, Pass, PassCx, PassError, Rewriter, RuleTable};

/// convert-amdgpu-to-rocdl
pub struct AmdgpuToRocdl {
    lowering: Lowering,
}

impl AmdgpuToRocdl {
    pub fn new(chipset: Chipset) -> Self {
        let types = LlvmTypes::default().rocdl_spaces();
        let mut rules = RuleTable::new();
        lanes::register(&mut rules, types, chipset);
        fp8::register(&mut rules, types, chipset);
        memory::register(&mut rules, types, chipset);
        buffer::register(&mut rules, types, chipset);
        mfma::register(&mut rules, types, chipset);
        wmma::register(&mut rules, types, chipset);
        sync::register(&mut rules, chipset);
        Self { lowering: Lowering::new(rules, &["amdgpu"]) }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl<E: Executor + Sync> Pass<E> for AmdgpuToRocdl {
    fn name(&self) -> &str {
        "convert-amdgpu-to-rocdl"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.lowering.run((exec, cx), Pass::<E>::name(self), ssa, op)
    }
}

const I32: Ty = Ty::I32;

fn int(ctx: &Context, width: u32) -> Ty {
    ctx.ty(TypeData::Integer { signedness: Signedness::Signless, width })
}

/// 布尔属性（缺省 `false`）
fn attr_bool(ctx: &Context, a: &Option<Attr>) -> bool {
    matches!(a.map(|x| ctx.attr_data(x)), Some(AttrData::Bool(true)))
}

/// 一位整数属性
fn i1(ctx: &Context, b: bool) -> Attr {
    ctx.attr(AttrData::Bool(b))
}

/// 32 位整数属性
fn i32_attr(ctx: &Context, v: i64) -> Attr {
    ctx.integer(i128::from(v), I32)
}

/// 在 `op` 前建单结果 op，返回结果
fn make<T>(rw: &mut Rewriter<'_, '_>, op: OpId, t: &T) -> ValueId
where
    for<'b> T: mlircontext::Op,
{
    Cast::make(rw, op, t)
}

fn bitcast(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, to: Ty) -> ValueId {
    let h_res = to;
    make(rw, op, &llvm::BitcastOp { arg: v, res: h_res, ..Default::default() })
}

/// 标量 / 向量的位宽
fn bits(ctx: &Context, t: Ty) -> Option<u32> {
    if Shaped::of(t, ctx).is_some() {
        return Some(ctx.bit_width(ctx.elem(t))? * u32::try_from(ctx.element_count(t)?).ok()?);
    }
    ctx.bit_width(t)
}

/// 值拆成若干个 `dst` 类型的值（MLIR `LLVM::decomposeValue`；只支持整数、浮点、向量）
fn decompose(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, dst: Ty) -> Option<Vec<ValueId>> {
    let ctx = rw.ctx();
    let st = rw.ty_of(src);
    if st == dst {
        return Some(alloc::vec![src]);
    }
    let (sb, db) = (bits(ctx, st)?, bits(ctx, dst)?);
    if sb == db {
        return Some(alloc::vec![bitcast(rw, op, src, dst.clone())]);
    }
    let mut src = src;
    if db > sb {
        if st != int(ctx, sb) {
            src = bitcast(rw, op, src, int(ctx, sb));
        }
        let h_res = int(ctx, db);
        return Some(alloc::vec![make(rw, op, &llvm::ZExtOp { arg: src, res: h_res, ..Default::default() })]);
    }
    let n = sb.div_ceil(db);
    if n * db != sb {
        if st != int(ctx, sb) {
            src = bitcast(rw, op, src, int(ctx, sb));
        }
        let h_res = int(ctx, n * db);
        src = make(rw, op, &llvm::ZExtOp { arg: src, res: h_res, ..Default::default() });
    }
    let vt = ctx.vector(&[i64::from(n)], dst.clone());
    let v = bitcast(rw, op, src, vt);
    Some((0..n).map(|i| {
        let idx = rw.llvm_const_bits(ctx, 32, (i64::from(i)) as u64, At::Before(op));
        let h_res = dst;
        make(rw, op, &llvm::ExtractElementOp { vector: v, position: idx, res: h_res, ..Default::default() })
    }).collect())
}

/// 若干值合成一个 `dst` 类型的值（MLIR `LLVM::composeValue`，[`decompose`] 的反操作）
fn compose(rw: &mut Rewriter<'_, '_>, op: OpId, src: &[ValueId], dst: Ty) -> ValueId {
    let ctx = rw.ctx();
    let front = src[0];
    let ft = rw.ty_of(front);
    if ft == dst {
        return front;
    }
    let db = bits(ctx, dst).unwrap_or(32);
    let fb = bits(ctx, ft).unwrap_or(32);
    if fb >= db {
        let mut res = front;
        if db < fb {
            if ft != int(ctx, fb) {
                res = bitcast(rw, op, res, int(ctx, fb));
            }
            let h_res = int(ctx, db);
            res = make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
        }
        if rw.ty_of(res) != dst {
            res = bitcast(rw, op, res, dst.clone());
        }
        return res;
    }
    let n = db.div_ceil(fb);
    let vt = ctx.vector(&[i64::from(n)], ft.clone());
    let mut res = make(rw, op, &llvm::PoisonOp { res: vt, ..Default::default() });
    for (i, &v) in src.iter().enumerate().take(n as usize) {
        let idx = rw.llvm_const_bits(ctx, 32, (i as i64) as u64, At::Before(op));
        let h_res = vt;
        res = make(rw, op, &llvm::InsertElementOp { vector: res, value: v, position: idx, res: h_res, ..Default::default() });
    }
    if n * fb != db {
        res = bitcast(rw, op, res, int(ctx, n * fb));
        let h_res = int(ctx, db);
        res = make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
        if dst != int(ctx, db) {
            res = bitcast(rw, op, res, dst.clone());
        }
    } else if rw.ty_of(res) != dst {
        res = bitcast(rw, op, res, dst.clone());
    }
    res
}
