//! `Aarch64PostRa`（`aarch64-post-ra`）：aarch64 寄存器分配之后的机器层 pass（物理寄存器上）：
//! 1. 块内复制传播（[`machine::copy_prop`]，同 LLVM `MachineCopyPropagation`）：只改 operand 寄存器可任意换的 op；
//! 2. 相邻的同基址 64 位 `ldr` / `str` 合成 `ldp` / `stp`。
//!
//! 先传播再配对：传播删掉的拷贝可能让两条读写变得相邻。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Lo12};
use mlirformat::{Exec, SsaCfg};

use super::aarch64_regalloc::{reg_of, roles};
use super::machine::{self, Roles};
use crate::{Pass, PassCx, PassError};

/// aarch64 寄存器分配之后的机器层整理
#[derive(Default)]
pub struct Aarch64PostRa;

impl Aarch64PostRa {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for Aarch64PostRa {
    fn name(&self) -> &str {
        "aarch64-post-ra"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        // 事实表（与寄存器分配同一张；表里是 `dyn`，不跨线程，每次现建）
        let roles: Roles = roles();
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect();
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            machine::copy_prop(ssa, region, &roles, |t| reg_of(t).and_then(|(c, n)| Some((c, n?))), plain_operands, 31);
        }
        pair_ldst(ssa, cx.dialects(), op);
        Ok(())
    }
}

/// 普通整数运算、比较、位域、条件选择与单个寄存器的读写：operand 寄存器可任意换
fn plain_operands(ssa: &SsaCfg<'_>, op: OpId) -> bool {
    matches!(
        ssa.op(op).name().strip_prefix("aarch64."),
        Some(
            "add_imm" | "sub_imm" | "adds_imm" | "subs_imm" | "add_shift" | "sub_shift" | "adds_shift" | "subs_shift" | "add_ext" | "sub_ext"
                | "and_imm" | "orr_imm" | "eor_imm" | "ands_imm" | "and_shift" | "orr_shift" | "eor_shift" | "ands_shift" | "bic_shift" | "orn_shift"
                | "eon_shift" | "ubfm" | "sbfm" | "extr" | "madd" | "msub" | "smaddl" | "umaddl" | "smulh" | "umulh" | "sdiv" | "udiv" | "lslv"
                | "lsrv" | "asrv" | "rorv" | "csel" | "csinc" | "csinv" | "csneg" | "clz" | "rbit" | "rev" | "rev16" | "rev32" | "ldr" | "ldrb"
                | "ldrh" | "ldrsb" | "ldrsh" | "ldrsw" | "ldr_reg" | "ldrb_reg" | "ldrh_reg" | "ldrsb_reg" | "ldrsh_reg" | "ldrsw_reg" | "str"
                | "strb" | "strh" | "str_reg" | "strb_reg" | "strh_reg" | "ccmp_imm" | "ccmp_reg" | "ccmn_imm" | "ccmn_reg"
        )
    )
}

/// 分配之后的窥孔：紧挨着的两条同基址、偏移差 8 的 64 位 `ldr` / `str`（不缩放的立即数偏移）合成 `ldp` / `stp`。
/// 基址是同一个值，所以两条之间它没被改写（分配保证第一条的结果不占基址的寄存器）；`ldp` 的两个结果寄存器须不同
fn pair_ldst(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, root: OpId) {
    let mut blocks = Vec::new();
    let mut stack = vec![root];
    while let Some(o) = stack.pop() {
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                blocks.push(b);
                stack.extend(ssa.block(b).ops());
            }
        }
    }
    let x = |d: &DataReg| matches!(d, DataReg::Gpr(g) if g.wide);
    let fits = |k: i64| k % 8 == 0 && (-512..=504).contains(&k);
    for b in blocks {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let mut i = 0;
        while i + 1 < ops.len() {
            let (o1, o2) = (ops[i], ops[i + 1]);
            if let (Some(l1), Some(l2)) = (ssa.op(o1).get::<aarch64::Ldr>(), ssa.op(o2).get::<aarch64::Ldr>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&l1.offset, &l2.offset)
                && let (DataReg::Gpr(g1), DataReg::Gpr(g2)) = (l1.rt, l2.rt)
                && x(&l1.rt) && x(&l2.rt) && !l1.unscaled && !l2.unscaled && l1.rn == l2.rn && g1.num != g2.num
                && (*k2 == k1 + 8 || *k1 == k2 + 8)
            {
                // 低地址的在前
                let (lo, hi, lo_op, hi_op, k) = if *k2 == k1 + 8 { (g1, g2, o1, o2, *k1) } else { (g2, g1, o2, o1, *k2) };
                if fits(k) {
                    let p = put(ssa, dialects, &aarch64::Ldp { rn: l1.rn, rt: lo, rt2: hi, offset: k }, o1);
                    let (r0, r1) = (ssa.op(p).result(0), ssa.op(p).result(1));
                    let (a, c) = (ssa.op(lo_op).result(0), ssa.op(hi_op).result(0));
                    ssa.value_mut(a).replace_all_uses(r0);
                    ssa.value_mut(c).replace_all_uses(r1);
                    ssa.op_mut(o1).erase();
                    ssa.op_mut(o2).erase();
                    i += 2;
                    continue;
                }
            }
            if let (Some(s1), Some(s2)) = (ssa.op(o1).get::<aarch64::Str>(), ssa.op(o2).get::<aarch64::Str>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&s1.offset, &s2.offset)
                && s1.kind == DataKind::X && s2.kind == DataKind::X && !s1.unscaled && !s2.unscaled && s1.rn == s2.rn
                && (*k2 == k1 + 8 || *k1 == k2 + 8)
            {
                let (lo, hi, k) = if *k2 == k1 + 8 { (s1.data, s2.data, *k1) } else { (s2.data, s1.data, *k2) };
                if fits(k) {
                    put(ssa, dialects, &aarch64::Stp { rt: lo, rt2: hi, wide: true, rn: s1.rn, offset: k }, o1);
                    ssa.op_mut(o1).erase();
                    ssa.op_mut(o2).erase();
                    i += 2;
                    continue;
                }
            }
            i += 1;
        }
    }
}

/// 在 `before` 前插 op `t`
fn put<'a, T: mlircontext::Op<'a>>(ssa: &mut SsaCfg<'a>, dialects: &mlirformat::Dialects, t: &T, before: OpId) -> OpId {
    let name = alloc::format!("{}.{}", T::DIALECT, T::NAME);
    let mut st = t.state();
    st.kind = dialects.kind_of(&name);
    let op = ssa.create(name, st);
    ssa.op_mut(op).insert(mlirformat::At::Before(before));
    op
}
