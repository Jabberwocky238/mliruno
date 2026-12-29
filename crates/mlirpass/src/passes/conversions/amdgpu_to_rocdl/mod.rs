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

use functable::MultiThreadExecutor;
use crate::consts::IrBuild;
use mlirformat::At;
use alloc::vec::Vec;

use mlircontext::{Attribute, Interners, OpId, Ty, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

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

impl Pass for AmdgpuToRocdl {
    fn name(&self) -> &str {
        "convert-amdgpu-to-rocdl"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

/// 布尔属性（缺省 `false`）
fn attr_bool(a: &Option<Attribute<'_>>) -> bool {
    matches!(a, Some(Attribute::Bool(true)))
}

/// 一位整数属性
fn i1(b: bool) -> Attribute<'static> {
    Attribute::Bool(b)
}

/// 32 位整数属性
fn i32_attr(v: i64) -> Attribute<'static> {
    Attribute::integer(i128::from(v), Type::int(32))
}

/// 在 `op` 前建单结果 op，返回结果
fn make<T>(rw: &mut Rewriter<'_, '_>, op: OpId, t: &T) -> ValueId
where
    for<'b> T: mlircontext::Op<'b>,
{
    Cast::make(rw, op, t)
}

fn bitcast(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, to: Ty) -> ValueId {
    make(rw, op, &llvm::BitcastOp { arg: v, res: to, ..Default::default() })
}

/// 值的类型
fn ty(rw: &Rewriter<'_, '_>, v: ValueId) -> Ty {
    rw.ssa().value(v).ty_id()
}

/// 按 llvm 类型转换规则换成的类型（[`LlvmTypes`] 还收结构化的类型，只在这里对接）
fn converted(rw: &Rewriter<'_, '_>, types: &LlvmTypes, t: Ty) -> Ty {
    let itn = rw.ctx().interners();
    itn.legacy_ty(&types.convert(itn.legacy_type(t)))
}

/// 标量 / 向量的总位宽
fn bits(itn: &Interners, t: Ty) -> Option<u32> {
    Some(itn.bit_width(t)? * u32::try_from(itn.element_count(t)?).ok()?)
}

/// 值拆成若干个 `dst` 类型的值（MLIR `LLVM::decomposeValue`；只支持整数、浮点、向量）
fn decompose(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, dst: Ty) -> Option<Vec<ValueId>> {
    let itn = rw.ctx().interners();
    let st = ty(rw, src);
    if st == dst {
        return Some(alloc::vec![src]);
    }
    let (sb, db) = (bits(itn, st)?, bits(itn, dst)?);
    if sb == db {
        return Some(alloc::vec![bitcast(rw, op, src, dst)]);
    }
    let mut src = src;
    let n = sb.div_ceil(db);
    if n * db != sb {
        if st != itn.int(sb) {
            src = bitcast(rw, op, src, itn.int(sb));
        }
        src = make(rw, op, &llvm::ZExtOp { arg: src, res: itn.int(n * db), ..Default::default() });
    }
    if db > sb {
        return Some(alloc::vec![src]);
    }
    let v = bitcast(rw, op, src, itn.vector(&[i64::from(n)], dst));
    Some((0..n).map(|i| {
        let idx = rw.llvm_const_bits(32, u64::from(i), At::Before(op));
        make(rw, op, &llvm::ExtractElementOp { vector: v, position: idx, res: dst, ..Default::default() })
    }).collect())
}

/// 若干值合成一个 `dst` 类型的值（MLIR `LLVM::composeValue`，[`decompose`] 的反操作）
fn compose(rw: &mut Rewriter<'_, '_>, op: OpId, src: &[ValueId], dst: Ty) -> ValueId {
    let itn = rw.ctx().interners();
    let front = src[0];
    let ft = ty(rw, front);
    if ft == dst {
        return front;
    }
    let db = bits(itn, dst).unwrap_or(32);
    let fb = bits(itn, ft).unwrap_or(32);
    let n = db.div_ceil(fb);
    let mut res = front;
    // 拼出来的总位宽
    let mut wide = fb;
    if fb < db {
        let vt = itn.vector(&[i64::from(n)], ft);
        res = make(rw, op, &llvm::PoisonOp { res: vt, ..Default::default() });
        for (i, &v) in src.iter().enumerate().take(n as usize) {
            let idx = rw.llvm_const_bits(32, i as u64, At::Before(op));
            res = make(rw, op, &llvm::InsertElementOp { vector: res, value: v, position: idx, res: vt, ..Default::default() });
        }
        wide = n * fb;
    }
    if wide != db {
        if ty(rw, res) != itn.int(wide) {
            res = bitcast(rw, op, res, itn.int(wide));
        }
        res = make(rw, op, &llvm::TruncOp { arg: res, res: itn.int(db), ..Default::default() });
    }
    if ty(rw, res) != dst {
        res = bitcast(rw, op, res, dst);
    }
    res
}
