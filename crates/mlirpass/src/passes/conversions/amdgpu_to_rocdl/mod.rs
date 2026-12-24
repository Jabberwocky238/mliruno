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

use mlircontext::{Attribute, OpId, Signedness, Type, ValueId};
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

const I32: Type<'static> = int(32);

const fn int(width: u32) -> Type<'static> {
    Type::Integer { signedness: Signedness::Signless, width }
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
    Attribute::integer(i128::from(v), I32)
}

/// 在 `op` 前建单结果 op，返回结果
fn make<T>(rw: &mut Rewriter<'_, '_>, op: OpId, t: &T) -> ValueId
where
    for<'b> T: mlircontext::Op<'b>,
{
    Cast::make(rw, op, t)
}

fn bitcast(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, to: Type<'static>) -> ValueId {
    let h_res = rw.ssa().interners().legacy_ty(&to);
    make(rw, op, &llvm::BitcastOp { arg: v, res: h_res, ..Default::default() })
}

/// 标量 / 向量的位宽
fn bits(t: &Type<'_>) -> Option<u32> {
    if t.shaped().is_some() {
        return Some(t.element_type().bit_width()? * u32::try_from(t.element_count()?).ok()?);
    }
    t.bit_width()
}

/// 值拆成若干个 `dst` 类型的值（MLIR `LLVM::decomposeValue`；只支持整数、浮点、向量）
fn decompose(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, dst: &Type<'static>) -> Option<Vec<ValueId>> {
    let st = rw.ty_of(src);
    if *st == *dst {
        return Some(alloc::vec![src]);
    }
    let (sb, db) = (bits(&st)?, bits(dst)?);
    if sb == db {
        return Some(alloc::vec![bitcast(rw, op, src, dst.clone())]);
    }
    let mut src = src;
    if db > sb {
        if *st != int(sb) {
            src = bitcast(rw, op, src, int(sb));
        }
        let h_res = rw.ssa().interners().legacy_ty(&int(db));
        return Some(alloc::vec![make(rw, op, &llvm::ZExtOp { arg: src, res: h_res, ..Default::default() })]);
    }
    let n = sb.div_ceil(db);
    if n * db != sb {
        if *st != int(sb) {
            src = bitcast(rw, op, src, int(sb));
        }
        let h_res = rw.ssa().interners().legacy_ty(&int(n * db));
        src = make(rw, op, &llvm::ZExtOp { arg: src, res: h_res, ..Default::default() });
    }
    let vt = Type::vector(&[i64::from(n)], &[], dst.clone());
    let v = bitcast(rw, op, src, vt);
    Some((0..n).map(|i| {
        let idx = rw.llvm_const_bits(32, (i64::from(i)) as u64, At::Before(op));
        let h_res = rw.ssa().interners().legacy_ty(&dst);
        make(rw, op, &llvm::ExtractElementOp { vector: v, position: idx, res: h_res, ..Default::default() })
    }).collect())
}

/// 若干值合成一个 `dst` 类型的值（MLIR `LLVM::composeValue`，[`decompose`] 的反操作）
fn compose(rw: &mut Rewriter<'_, '_>, op: OpId, src: &[ValueId], dst: &Type<'static>) -> ValueId {
    let front = src[0];
    let ft = rw.ty_of(front);
    if *ft == *dst {
        return front;
    }
    let db = bits(dst).unwrap_or(32);
    let fb = bits(&ft).unwrap_or(32);
    if fb >= db {
        let mut res = front;
        if db < fb {
            if *ft != int(fb) {
                res = bitcast(rw, op, res, int(fb));
            }
            let h_res = rw.ssa().interners().legacy_ty(&int(db));
            res = make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
        }
        if *rw.ty_of(res) != *dst {
            res = bitcast(rw, op, res, dst.clone());
        }
        return res;
    }
    let n = db.div_ceil(fb);
    let vt = Type::vector(&[i64::from(n)], &[], ft.clone());
    let mut res = make(rw, op, &llvm::PoisonOp { res: rw.ssa().interners().legacy_ty(&vt), ..Default::default() });
    for (i, &v) in src.iter().enumerate().take(n as usize) {
        let idx = rw.llvm_const_bits(32, (i as i64) as u64, At::Before(op));
        let h_res = rw.ssa().interners().legacy_ty(&vt);
        res = make(rw, op, &llvm::InsertElementOp { vector: res, value: v, position: idx, res: h_res, ..Default::default() });
    }
    if n * fb != db {
        res = bitcast(rw, op, res, int(n * fb));
        let h_res = rw.ssa().interners().legacy_ty(&int(db));
        res = make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
        if *dst != int(db) {
            res = bitcast(rw, op, res, dst.clone());
        }
    } else if *rw.ty_of(res) != *dst {
        res = bitcast(rw, op, res, dst.clone());
    }
    res
}
