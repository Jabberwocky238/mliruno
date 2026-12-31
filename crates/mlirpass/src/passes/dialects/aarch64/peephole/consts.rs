//! 常量：同值的常量物化合并、常量 0 直接读零寄存器

use mlirformat::Reg;
use alloc::vec::Vec;

use mlirformat::dialects::aarch64 as a64;
use mlirformat::dialects::aarch64::Gpr;
use mlircontext::StaticSingleAssignment;
use mlircontext::{OpId, RegionId, ValueId};

use crate::PassRewriter;
use crate::behaviors::MachineBits;
use crate::passes::transforms::ext_replaceable as replaceable;

/// 常量 0（`movz #0`，虚拟寄存器）作 operand、而那个位置的 31 号是零寄存器时，直接读零寄存器（入口块里不是第一个的
/// `!aarch64.x<31>` 参数），`movz` 没人用就删：条件选择的两个源、移位寄存器形式的加减与按位运算的两个源、乘加的三个源、
/// 存数的数据（基址那个位置的 31 号是 sp，不换）。skip_to_escape 的 `movz x19, #0` 占着寄存器活全程，只给 csel / subs 用
#[inline(never)]
pub(super) fn zero_operands(rw: &mut PassRewriter<'_, '_>, region: RegionId) {
    let ctx = rw.ctx();
    let blocks = rw.ssa().region(region).blocks().to_vec();
    let Some(&entry) = blocks.first() else { return };
    let x31 = |ssa: &StaticSingleAssignment<'_>, v: ValueId| Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.wide && g.num == Some(31));
    let args: Vec<ValueId> = rw.ssa().block(entry).args().to_vec();
    let Some(zr) = args.iter().copied().filter(|&a| x31(rw.ssa(), a)).nth(1) else { return };
    for b in blocks {
        for o in rw.ssa().block(b).ops().collect::<Vec<_>>() {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            let Some(m) = rw.ssa().op(o).get::<mlirformat::dialects::aarch64::Movz>() else { continue };
            if m.imm16 != 0 || m.rd.num.is_some() {
                continue;
            }
            let v = rw.ssa().op(o).results()[0];
            let uses: Vec<(OpId, usize)> = rw.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            for (u, i) in uses {
                if zr_slots(rw.ssa(), u).contains(&i) {
                    rw.set_operand(u, i, zr);
                }
            }
            if !rw.ssa().value(v).has_uses() {
                rw.erase(o);
            }
        }
    }
}

/// op `o` 里 31 号是零寄存器的 operand 位置
fn zr_slots<'s>(ssa: &'s StaticSingleAssignment<'_>, o: OpId) -> &'s [usize] {
    let op = ssa.op(o);
    if op.is::<a64::Csel>() || op.is::<a64::Csinc>() || op.is::<a64::Csinv>() || op.is::<a64::Csneg>() {
        &[0, 1]
    } else if op.is::<a64::AddShift>()
        || op.is::<a64::SubShift>()
        || op.is::<a64::AddsShift>()
        || op.is::<a64::SubsShift>()
        || op.is::<a64::AndShift>()
        || op.is::<a64::AndsShift>()
        || op.is::<a64::OrrShift>()
        || op.is::<a64::OrnShift>()
        || op.is::<a64::EorShift>()
        || op.is::<a64::BicShift>()
    {
        &[0, 1]
    } else if op.is::<a64::Madd>() || op.is::<a64::Msub>() {
        &[0, 1, 2]
    } else if op.is::<a64::Stlr>() || op.is::<a64::StlrW>() || op.is::<a64::StlrH>() || op.is::<a64::StlrB>() {
        &[0]
    } else if op.is::<a64::Str>() || op.is::<a64::Strb>() || op.is::<a64::Strh>() {
        &[0]
    } else {
        &[]
    }
}

/// 删掉没人用的常量链 `o`（链上前一个值跟着删）
fn erase_const_chain(rw: &mut PassRewriter<'_, '_>, o: OpId, bits: MachineBits<'_>) {
    let inputs = rw.ssa().op(o).operands().to_vec();
    rw.erase(o);
    for x in inputs {
        if !rw.ssa().value(x).has_uses()
            && let Some(d) = rw.ssa().value(x).defining_op()
            && bits.constant(rw.ssa(), d).is_some()
        {
            erase_const_chain(rw, d, bits);
        }
    }
}

/// 同一块里同值、同类型的常量物化合成一份：链的最后一条（结果给常量链以外的 op 用）按值查，后面的改用前面的
#[inline(never)]
pub(super) fn merge_consts(rw: &mut PassRewriter<'_, '_>, region: RegionId, bits: MachineBits<'_>) {
    for b in rw.ssa().region(region).blocks().to_vec() {
        let mut seen: Vec<(u64, ValueId)> = Vec::new();
        for o in rw.ssa().block(b).ops().collect::<Vec<_>>() {
            if !rw.ssa().op(o).exists() || rw.ssa().op(o).results().len() != 1 {
                continue;
            }
            let Some(v) = bits.constant(rw.ssa(), o) else { continue };
            let r = rw.ssa().op(o).results()[0];
            // 链中间的（只给链上下一条用）不算
            if rw.ssa().value(r).uses().iter().all(|u| bits.constant(rw.ssa(), u.op).is_some()) {
                continue;
            }
            match seen.iter().find(|&&(k, x)| k == v && replaceable(rw.ssa(), r, x)) {
                Some(&(_, x)) => {
                    rw.replace_all_uses(r, x);
                    erase_const_chain(rw, o, bits);
                }
                None => seen.push((v, r)),
            }
        }
    }
}
