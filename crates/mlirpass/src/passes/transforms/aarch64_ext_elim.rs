//! `Aarch64ExtElim`（`aarch64-ext-elim`）：删掉多余的整数扩展。跑在选指令之后、调度之前，只看 aarch64 方言（机器层）。
//!
//! 各 op 的已知位 / 所需位 / 是不是扩展 / 常量值都是行为 [`Bits`](crate::behaviors::Bits)，实现在各 op 上
//! （`behaviors/bits/aarch64.rs`）；这里只用两种分析（[`BitsTable::known`] / [`BitsTable::demanded`]）做决定：
//! - 已知位：源值高位已经是 0 时零扩展是空操作；源值已经是从不多于这些位符号扩展来的时符号扩展是空操作；
//! - 所需位：扩展结果的所有使用者只看低 w 位时，扩展也是多余的；
//! - 扩展套扩展：外层扩展 w 位、内层扩展不少于 w 位时，外层直接读内层的源，内层没人用了就删；
//! - 同一块里物化同一个立即数（值与类型都相同）的，后面的改用前面的那份；
//! - 同一块里同一个比较（同 op、同操作数、同属性，结果有 NZCV）又做一次、中间没有别的写标志的 op 时，后面的改用前面的
//!   标志（选指令给每个使用者重发比较，同 LLVM 的 `cmp; csel; csel`）。
//!
//! 只替换类型相同的值（虚拟寄存器换虚拟寄存器），不碰物理寄存器。

use alloc::vec::Vec;

use mlirformat::dialects::aarch64::{AddImm, Gpr, Lo12, Nzcv};
use mlirformat::{Exec, SsaCfg};
use mlircontext::{OpId, RegionId, ValueId};

use crate::behaviors::{BitsTable, Known};
use crate::{BranchTable, Pass, PassCx, PassError};

/// aarch64 的多余扩展消除
#[derive(Default)]
pub struct Aarch64ExtElim;

impl Aarch64ExtElim {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for Aarch64ExtElim {
    fn name(&self) -> &str {
        "aarch64-ext-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect();
        let (table, branches) = (BitsTable::aarch64(), BranchTable::machine());
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            merge_consts(ssa, region, &table);
            merge_flags(ssa, region);
            // 删一个扩展可能让另一个也能删（链、所需位变小），做到不再变
            for _ in 0..8 {
                if !round(ssa, region, &table, &branches) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 扩展的结果能直接换成源值：都是虚拟寄存器，类型相同，或结果是 `x`、源是 `w`（SPEC 12.20.1：`x` 形式的 op 直接读
/// `w` 值，整个寄存器的高 32 位由已知位 / 所需位保证不影响结果）
fn replaceable(ssa: &SsaCfg<'_>, r: ValueId, src: ValueId) -> bool {
    let (Ok(a), Ok(b)) = (Gpr::try_from(ssa.value(r).ty()), Gpr::try_from(ssa.value(src).ty())) else { return false };
    a.num.is_none() && b.num.is_none() && (a.wide == b.wide || (a.wide && !b.wide))
}

/// 一遍：先按已知位删、合并扩展链（都不改值本身），有改动就返回（下一遍重算）；
/// 没有时再按所需位删（会改高位，已知位由此过时，所以放在最后）。有改动返回 `true`
fn round(ssa: &mut SsaCfg<'_>, region: RegionId, table: &BitsTable, branches: &BranchTable) -> bool {
    let ops: Vec<OpId> = ssa.region(region).blocks().iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
    let known = table.known(ssa, region, branches);
    let mut changed = false;
    for &o in &ops {
        if !ssa.op(o).exists() {
            continue;
        }
        let Some(e) = table.ext(ssa, o) else { continue };
        let r = ssa.op(o).result(0);
        let src: Known = known.get(e.src);
        let redundant = if e.signed { src.sign <= e.width } else { src.zero <= e.width };
        if redundant && replaceable(ssa, r, e.src) {
            ssa.value_mut(r).replace_all_uses(e.src);
            ssa.op_mut(o).erase();
            changed = true;
            continue;
        }
        // 扩展套扩展：内层扩展不少于 w 位时低 w 位不变，外层直接读内层的源
        if let Some(d) = ssa.value(e.src).defining_op()
            && let Some(inner) = table.ext(ssa, d)
            && inner.width >= e.width
            && replaceable(ssa, e.src, inner.src)
        {
            ssa.op_mut(o).set_operand(0, inner.src);
            if ssa.value(e.src).uses().is_empty() {
                ssa.op_mut(d).erase();
            }
            changed = true;
        }
    }
    if changed {
        return true;
    }
    // 按所需位删：使用者都只看低 w 位。删掉的扩展的使用者改读源值，要的仍不多于 w 位，所以这一批彼此不冲突
    let dem = table.demanded(ssa, region);
    for &o in &ops {
        let Some(e) = table.ext(ssa, o) else { continue };
        let r = ssa.op(o).result(0);
        if dem.get(&r).copied().unwrap_or(0) <= e.width && replaceable(ssa, r, e.src) {
            ssa.value_mut(r).replace_all_uses(e.src);
            ssa.op_mut(o).erase();
            changed = true;
        }
    }
    changed
}

/// op `o` 写 NZCV：结果里有标志，或调用 / 系统调用（标志不跨它们保存）
fn writes_flags(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    op.results().iter().any(|&r| Nzcv::try_from(ssa.value(r).ty()).is_ok()) || matches!(op.name(), "aarch64.bl" | "aarch64.blr" | "aarch64.svc") || !op.regions().is_empty()
}

/// 沿寄存器拷贝（`add x, x, #0`，虚拟寄存器之间）找到原值
fn copy_root(ssa: &SsaCfg<'_>, mut v: ValueId) -> ValueId {
    while let Some(a) = ssa.value(v).defining::<AddImm>()
        && a.imm == Lo12::Imm(0)
        && !a.lsl12
        && Gpr::try_from(ssa.value(a.rn).ty()).is_ok_and(|g| g.num.is_none())
    {
        v = a.rn;
    }
    v
}

/// 同一块里相邻两次一样的比较（中间没有别的写标志的 op）：后面的结果都换成前面的、删掉后面的
fn merge_flags(ssa: &mut SsaCfg<'_>, region: RegionId) {
    for b in ssa.region(region).blocks().to_vec() {
        let mut last: Option<OpId> = None;
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() || !writes_flags(ssa, o) {
                continue;
            }
            if let Some(p) = last
                && ssa.op(p).name() == ssa.op(o).name()
                && ssa.op(p).operands().len() == ssa.op(o).operands().len()
                && ssa.op(p).operands().iter().zip(ssa.op(o).operands()).all(|(&x, &y)| copy_root(ssa, x) == copy_root(ssa, y))
                && ssa.op(o).regions().is_empty()
                && { let (x, y) = (ssa.op(p).data(), ssa.op(o).data()); x.attrs() == y.attrs() && x.props() == y.props() && x.result_types() == y.result_types() }
                // 物理寄存器的结果（`cmp` 即 `subs zr, …` 丢弃的差）只在没人用时合并
                && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses() || Gpr::try_from(ssa.value(r).ty()).map_or(true, |g| g.num.is_none()))
            {
                let (old, new): (Vec<ValueId>, Vec<ValueId>) = (ssa.op(o).results().to_vec(), ssa.op(p).results().to_vec());
                for (r, n) in old.into_iter().zip(new) {
                    ssa.value_mut(r).replace_all_uses(n);
                }
                ssa.op_mut(o).erase();
                continue;
            }
            last = Some(o);
        }
    }
}

/// 删掉没人用的常量链 `o`（链上前一个值跟着删）
fn erase_const_chain(ssa: &mut SsaCfg<'_>, o: OpId, table: &BitsTable) {
    let inputs = ssa.op(o).operands().to_vec();
    ssa.op_mut(o).erase();
    for x in inputs {
        if !ssa.value(x).has_uses()
            && let Some(d) = ssa.value(x).defining_op()
            && table.constant(ssa, d).is_some()
        {
            erase_const_chain(ssa, d, table);
        }
    }
}

/// 同一块里同值、同类型的常量物化合成一份：链的最后一条（结果给常量链以外的 op 用）按值查，后面的改用前面的
fn merge_consts(ssa: &mut SsaCfg<'_>, region: RegionId, table: &BitsTable) {
    for b in ssa.region(region).blocks().to_vec() {
        let mut seen: Vec<(u64, ValueId)> = Vec::new();
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() || ssa.op(o).results().len() != 1 {
                continue;
            }
            let Some(v) = table.constant(ssa, o) else { continue };
            let r = ssa.op(o).result(0);
            // 链中间的（只给链上下一条用）不算
            if ssa.value(r).uses().iter().all(|u| table.constant(ssa, u.op).is_some()) {
                continue;
            }
            match seen.iter().find(|&&(k, x)| k == v && replaceable(ssa, r, x)) {
                Some(&(_, x)) => {
                    ssa.value_mut(r).replace_all_uses(x);
                    erase_const_chain(ssa, o, table);
                }
                None => seen.push((v, r)),
            }
        }
    }
}
