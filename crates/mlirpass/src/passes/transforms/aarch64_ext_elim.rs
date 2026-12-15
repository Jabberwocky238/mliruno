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

/// `cset; cset; and; cbz` 改成 ccmp 链（[`ccmp_chain`]）；验证完再打开
const CCMP_CHAIN: bool = false;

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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect();
        let (table, branches) = (BitsTable::aarch64(), BranchTable::machine());
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            merge_consts(ssa, region, &table);
            sink_sub_into_cmp(ssa, region, cx.dialects());
            post_index(ssa, region, cx.dialects());
            merge_flags(ssa, region);
            merge_flags_across(ssa, region);
            cset_add_to_cinc(ssa, region, cx.dialects());
            cset_branch(ssa, region, cx.dialects());
            if CCMP_CHAIN {
                ccmp_chain(ssa, region, cx.dialects());
            }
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

/// op `o` 写 NZCV：结果里有标志，或调用 / 系统调用（标志不跨它们保存）。已删的 op（各窥孔按事先收集的列表扫描，
/// 前面合并时删掉的还在列表里）不写
fn writes_flags(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    if !ssa.op(o).exists() {
        return false;
    }
    let op = ssa.op(o);
    op.results().iter().any(|&r| Nzcv::try_from(ssa.value(r).ty()).is_ok()) || is_call(op.name()) || !op.regions().is_empty()
}

/// 调用 / 系统调用（标志不跨它们保存；也绝不合并：两次一样的调用不是同一个值）
fn is_call(name: &str) -> bool {
    matches!(name, "aarch64.bl" | "aarch64.blr" | "aarch64.invoke" | "aarch64.tail_b" | "aarch64.tail_br" | "aarch64.svc" | "aarch64.hvc" | "aarch64.brk")
}

/// 能合并的只有纯比较（白名单）：只写 NZCV、没有别的结果（cmp / cmn / tst 的数值结果是零寄存器）、无副作用、不读内存。
/// `adds` / `subs` 等有数值结果的也写 NZCV，不当比较合并；调用永远不合并
fn is_compare(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    const COMPARES: [&str; 16] = [
        "aarch64.subs_imm",
        "aarch64.subs_shift",
        "aarch64.subs_ext",
        "aarch64.adds_imm",
        "aarch64.adds_shift",
        "aarch64.adds_ext",
        "aarch64.ands_imm",
        "aarch64.ands_shift",
        "aarch64.fcmp",
        "aarch64.fcmp_zero",
        "aarch64.fcmpe",
        "aarch64.fcmpe_zero",
        "aarch64.ccmp_imm",
        "aarch64.ccmp_reg",
        "aarch64.ccmn_imm",
        "aarch64.ccmn_reg",
    ];
    if !ssa.op(o).exists() {
        return false;
    }
    let op = ssa.op(o);
    COMPARES.contains(&op.name())
        && op.regions().is_empty()
        && op.results().iter().all(|&r| {
            let t = ssa.value(r).ty();
            Nzcv::try_from(t).is_ok() || Gpr::try_from(t).is_ok_and(|g| g.num == Some(31))
        })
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

/// `sub r, a, #k`（或 `add`）…… `cmp r, #0`，标志只给看 Z / N 的条件码（eq / ne / mi / pl）用，`r` 在两者之间没人用：
/// 把减法挪到比较跟前合成 `subs r, a, #k`（Z、N 与 `cmp r, #0` 相同，C、V 不同所以只认这几种条件码；中间隔着调用
/// 也行，调用不读写 `r`），同 LLVM 循环计数 `adds; b.ne`
fn sink_sub_into_cmp(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AddsImm, BCond, Csel, Csinc, SubImm, SubsImm};
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(cmp) = ssa.op(c).get::<SubsImm>() else { continue };
            if cmp.imm12 != 0 || cmp.lsl12 || cmp.rd.num.is_none() || ssa.value(ssa.op(c).result(0)).has_uses() {
                continue;
            }
            let flags = ssa.op(c).result(1);
            let zn = |k: u8| matches!(k, 0 | 1 | 4 | 5);
            let ok = ssa.value(flags).has_uses()
                && ssa.value(flags).uses().iter().all(|u| {
                    let o = ssa.op(u.op);
                    o.get::<BCond>().is_some_and(|x| zn(x.cond.0)) || o.get::<Csel>().is_some_and(|x| zn(x.cond.0)) || o.get::<Csinc>().is_some_and(|x| zn(x.cond.0))
                });
            if !ok {
                continue;
            }
            let r = cmp.rn;
            let Some(d) = ssa.value(r).defining_op() else { continue };
            let Some(i) = ops[..j].iter().position(|&x| x == d) else { continue };
            let (sub, a, k, rd) = if let Some(s) = ssa.op(d).get::<SubImm>() {
                (true, s.rn, s.imm12, s.rd)
            } else if let Some(s) = ssa.op(d).get::<AddImm>() {
                let Lo12::Imm(k) = s.imm else { continue };
                let Ok(k) = u16::try_from(k) else { continue };
                (false, s.rn, k, s.rd)
            } else {
                continue;
            };
            let lsl = ssa.op(d).get::<SubImm>().map(|s| s.lsl12).or(ssa.op(d).get::<AddImm>().map(|s| s.lsl12)).unwrap_or(true);
            if lsl || rd.num.is_some() || k >= 4096 {
                continue;
            }
            // 宽度相同；`r` 在减法和比较之间没人用
            if Gpr::try_from(ssa.value(r).ty()).ok().map(|g| g.wide) != Some(cmp.rd.wide) {
                continue;
            }
            if ops[i + 1..j].iter().any(|&x| ssa.op(x).exists() && ssa.op(x).operands().contains(&r)) {
                continue;
            }
            let n = if sub {
                put(ssa, dialects, &SubsImm { rn: a, rd, imm12: k, lsl12: false }, c)
            } else {
                put(ssa, dialects, &AddsImm { rn: a, rd, imm12: k, lsl12: false }, c)
            };
            let (v, f) = (ssa.op(n).result(0), ssa.op(n).result(1));
            ssa.value_mut(r).replace_all_uses(v);
            ssa.value_mut(flags).replace_all_uses(f);
            ssa.op_mut(c).erase();
            ssa.op_mut(d).erase();
        }
    }
}

/// 分配前的后变址（同 LLVM 在寄存器分配之前合成）：`ldr* rt, [a]` / `str* v, [a]` 之后同一块里的 `a' = add a, #k`
/// （`sub` 取 `-k`，`-256 <= k <= 255`），`a` 只给这两条用：合成 `ldr* rt, [a], #k`，回写的 `a'` 由寄存器分配
/// 与 `a` 放同一个寄存器（[`super::machine::MachineOp::tied_defs`]）。只给这两条用，所以中间没有别的读 `a`
fn post_index(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64 as a64;
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate() {
            if !ssa.op(o).exists() {
                continue;
            }
            // （基址, 种类：0 ldr 1 ldrb 2 ldrh 3 str）
            let (base, kind) = if let Some(l) = ssa.op(o).get::<a64::Ldr>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 0)
            } else if let Some(l) = ssa.op(o).get::<a64::Ldrb>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 1)
            } else if let Some(l) = ssa.op(o).get::<a64::Ldrh>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 2)
            } else if let Some(s) = ssa.op(o).get::<a64::Str>() {
                if s.unscaled || s.offset != Lo12::Imm(0) {
                    continue;
                }
                (s.rn, 3)
            } else {
                continue;
            };
            let uses: Vec<OpId> = ssa.value(base).uses().iter().map(|u| u.op).collect();
            if uses.iter().filter(|&&u| u == o).count() != 1 {
                continue;
            }
            // 加在读之后；没有的话，加在读之前也行（同一块，`p' = p + k` 在读之前算好、到读为止没人用——switch_dense 的
            // `add x0, x0, #1; ldrb w1, [x0]`，`p'` 只当回边实参）
            let after = ops[i + 1..].iter().find(|&&x| uses.contains(&x)).copied();
            // 按块当前的顺序看（前几轮删掉的 op 不在了，新插的后变址在里面）：加的结果在本块里只有读之后的 op 用
            let pre = || {
                let cur: Vec<OpId> = ssa.block(b).ops().collect();
                let at = cur.iter().position(|&x| x == o)?;
                let x = cur[..at].iter().rev().copied().find(|x| uses.contains(x) && (ssa.op(*x).get::<AddImm>().is_some() || ssa.op(*x).get::<a64::SubImm>().is_some()))?;
                let r = ssa.op(x).result(0);
                ssa.value(r).uses().iter().all(|u| cur.iter().position(|&y| y == u.op).is_none_or(|p| p > at)).then_some(x)
            };
            let a = match after {
                Some(a) => a,
                None => {
                    let Some(a) = pre() else { continue };
                    a
                }
            };
            // 除了读和加，基址的别的使用者都支配这次读（同块在前，或在支配它的块里，如循环头的 `cmp p, end`）：它们读的是
            // 旧值，读之后旧值只有加用（同 LLVM 的 `ldrb w, [x0], #1` 配 `cmp x0, x1`）。回写与基址 tied，万一旧值之后还活着
            // 寄存器分配会先拷贝，不会错，只是不划算
            let dom = super::block_dominance::BlockDominance { ssa: &*ssa };
            let before = |u: &OpId| dom.op_properly_dominates(*u, o);
            let ok = uses.iter().all(|u| *u == o || *u == a || before(u));
            if !ok || uses.iter().filter(|&&u| u == a).count() != 1 {
                continue;
            }
            let k = if let Some(x) = ssa.op(a).get::<AddImm>() {
                match (x.rn == base, x.imm, x.lsl12, x.rd.num) {
                    (true, Lo12::Imm(k), false, None) => Some((k, x.rd)),
                    _ => None,
                }
            } else if let Some(x) = ssa.op(a).get::<a64::SubImm>() {
                (x.rn == base && !x.lsl12 && x.rd.num.is_none()).then(|| (-i64::from(x.imm12), x.rd))
            } else {
                None
            };
            let Some((k, wb)) = k else { continue };
            // 基址是虚拟的通用寄存器（不是 sp / 固定寄存器）
            if !(-256..=255).contains(&k) || Gpr::try_from(ssa.value(base).ty()).ok().is_none_or(|g| g.num.is_some() || !g.wide) {
                continue;
            }
            let upd = ssa.op(a).result(0);
            let p = match kind {
                0 => {
                    let l = ssa.op(o).get::<a64::Ldr>().unwrap_or_default();
                    put(ssa, dialects, &a64::LdrPost { rt: l.rt, rn: base, wb, offset: k }, o)
                }
                1 => {
                    let l = ssa.op(o).get::<a64::Ldrb>().unwrap_or_default();
                    put(ssa, dialects, &a64::LdrbPost { rt: l.rt, rn: base, wb, offset: k }, o)
                }
                2 => {
                    let l = ssa.op(o).get::<a64::Ldrh>().unwrap_or_default();
                    put(ssa, dialects, &a64::LdrhPost { rt: l.rt, rn: base, wb, offset: k }, o)
                }
                _ => {
                    let s = ssa.op(o).get::<a64::Str>().unwrap_or_default();
                    put(ssa, dialects, &a64::StrPost { data: s.data, kind: s.kind, rn: base, wb, offset: k }, o)
                }
            };
            // 取数：结果依次是读出的值、回写的基址；存数只有回写的基址
            let news: Vec<ValueId> = ssa.op(p).results().to_vec();
            let olds: Vec<ValueId> = ssa.op(o).results().iter().copied().chain(core::iter::once(upd)).collect();
            if news.len() != olds.len() {
                ssa.op_mut(p).erase();
                continue;
            }
            for (x, y) in olds.into_iter().zip(news) {
                ssa.value_mut(x).replace_all_uses(y);
            }
            ssa.op_mut(o).erase();
            ssa.op_mut(a).erase();
        }
    }
}

fn put<'a, T: mlircontext::Op<'a>>(ssa: &mut SsaCfg<'a>, dialects: &mlirformat::Dialects, t: &T, before: OpId) -> OpId {
    let name = alloc::format!("{}.{}", T::DIALECT, T::NAME);
    let mut st = t.state();
    st.kind = dialects.kind_of(&name);
    let op = ssa.create(name, st);
    ssa.op_mut(op).insert(mlirformat::At::Before(before));
    op
}

/// 比较 `o` 与前面的 `p` 一样（同名、同属性、操作数同值），`o` 的数值结果（`cmp` 即 `subs zr, …` 丢弃的差）没人用
fn same_compare(ssa: &SsaCfg<'_>, p: OpId, o: OpId) -> bool {
    ssa.op(p).name() == ssa.op(o).name()
        && ssa.op(p).operands().len() == ssa.op(o).operands().len()
        && ssa.op(p).operands().iter().zip(ssa.op(o).operands()).all(|(&x, &y)| copy_root(ssa, x) == copy_root(ssa, y))
        && ssa.op(o).regions().is_empty()
        && { let (x, y) = (ssa.op(p).data(), ssa.op(o).data()); x.attrs() == y.attrs() && x.props() == y.props() && x.result_types() == y.result_types() }
        && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses() || Gpr::try_from(ssa.value(r).ty()).map_or(true, |g| g.num.is_none()))
}

/// `o` 写的 NZCV
fn flags_of(ssa: &SsaCfg<'_>, o: OpId) -> Option<ValueId> {
    ssa.op(o).results().iter().copied().find(|&r| Nzcv::try_from(ssa.value(r).ty()).is_ok())
}

/// 同一块里两次一样的比较 `c1` …… `c2`，中间隔着别的比较组（比较和读它标志的 op）：把中间的组（连同块内排在 `c2`
/// 最后一个读者之前、用到它们结果的纯运算）挪到 `c2` 最后一个读者之后，`c2` 的读者改读 `c1` 的标志、删掉 `c2`
/// （同 LLVM 把读同一个标志的 op 排在一起；调度保持 NZCV 的先后，不会再排回去）。u128 按变量移位要测 `s & 64`、给几个
/// `csel` 用（ryu format64）
fn merge_flags_across(ssa: &mut SsaCfg<'_>, region: RegionId) {
    for b in ssa.region(region).blocks().to_vec() {
        'again: loop {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let pos = |o: OpId| ops.iter().position(|&x| x == o);
            for j in 0..ops.len() {
                let c2 = ops[j];
                if !is_compare(ssa, c2) {
                    continue;
                }
                let Some(f2) = flags_of(ssa, c2) else { continue };
                // 往前找一样的比较；中间有调用 / region 一类的写标志 op 就停
                let Some(i) = (0..j).rev().take_while(|&k| !writes_flags(ssa, ops[k]) || is_compare(ssa, ops[k])).find(|&k| is_compare(ssa, ops[k]) && same_compare(ssa, ops[k], c2)) else { continue };
                if (i + 1..j).all(|k| !writes_flags(ssa, ops[k])) {
                    continue; // 相邻的由 merge_flags 合并
                }
                let c1 = ops[i];
                let Some(f1) = flags_of(ssa, c1) else { continue };
                let readers: Vec<OpId> = ssa.value(f2).uses().iter().map(|u| u.op).collect();
                let Some(rp) = readers.iter().map(|&r| pos(r)).collect::<Option<Vec<usize>>>() else { continue };
                let Some(&last) = rp.iter().max() else { continue };
                // 读者里有终结符（`b.cond`）：后面挪不进去
                if last + 1 >= ops.len() {
                    continue;
                }
                // `c1` 的读者都在中间第一个写标志的 op 之前
                let first_w = (i + 1..j).find(|&k| writes_flags(ssa, ops[k])).unwrap_or(j);
                if ssa.value(f1).uses().iter().any(|u| pos(u.op).is_none_or(|p| p > first_w)) {
                    continue;
                }
                // 要挪的：中间写标志的 op、它们的标志读者、块内 `last` 之前用到这些结果的 op（闭包）
                let mut mv: Vec<bool> = vec![false; ops.len()];
                for k in i + 1..j {
                    if writes_flags(ssa, ops[k]) {
                        mv[k] = true;
                    }
                }
                let mut changed = true;
                while changed {
                    changed = false;
                    for k in i + 1..=last {
                        if mv[k] || k == j {
                            continue;
                        }
                        let uses_moved = ssa.op(ops[k]).operands().iter().any(|&v| ssa.value(v).defining_op().and_then(pos).is_some_and(|d| mv[d]));
                        if uses_moved {
                            mv[k] = true;
                            changed = true;
                        }
                    }
                }
                // 挪的 op 都是有结果的纯运算（不读写内存、不是调用 / 跳转），里面没有 `c2` 和它的读者
                let ok = (i + 1..=last).filter(|&k| mv[k]).all(|k| {
                    let op = ssa.op(ops[k]);
                    let n = op.name();
                    !op.results().is_empty() && op.regions().is_empty() && !is_call(n) && !n.starts_with("aarch64.ld") && !n.starts_with("aarch64.st") && !n.starts_with("aarch64.ca") && !n.starts_with("aarch64.sw") && !readers.contains(&ops[k])
                });
                if !ok {
                    continue;
                }
                let mut after = ops[last];
                for k in i + 1..=last {
                    if mv[k] {
                        ssa.op_mut(ops[k]).move_to(mlirformat::At::After(after));
                        after = ops[k];
                    }
                }
                ssa.value_mut(f2).replace_all_uses(f1);
                ssa.op_mut(c2).erase();
                continue 'again;
            }
            break;
        }
    }
}

/// `c = cset`（`csinc c, zr, zr, k`：k 成立时 0）给 `cbz` / `cbnz` 用：改成 `b.cond`（`cbz` 取 k，`cbnz` 取 !k），
/// 同 LLVM 的 `cmp; b.hs`。只在比较与分支同块、中间不写标志时（直接读原标志）；`cset` 没人用了就删。分支前重算比较
/// 不划算（`cset; cbz` 换成 `cmp; b.cond` 一样多，比较的操作数还要活得更久；展开的循环里同一个 `cset` 给八处入口
/// 用时反而每处多一条）
fn cset_branch(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{BCond, Cbnz, Cbz, Cond, Csinc};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for b in ssa.region(region).blocks().to_vec() {
        let Some(t) = ssa.block(b).ops().last() else { continue };
        // `attrs`：可丢弃属性（分支权重）原样带到新分支
        let (rt, dest, dest_args, fall, fall_args, attrs, on_zero) = if let Some(c) = ssa.op(t).get::<Cbz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, true)
        } else if let Some(c) = ssa.op(t).get::<Cbnz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, false)
        } else {
            continue;
        };
        let Some(s) = ssa.value(rt).defining::<Csinc>() else { continue };
        if !zr(ssa, s.rn) || !zr(ssa, s.rm) || s.rd.num.is_some() {
            continue;
        }
        let Some(cmp) = ssa.value(s.flags).defining_op() else { continue };
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let flags = match ops.iter().position(|&o| o == cmp) {
            Some(i) if ops[i + 1..ops.len() - 1].iter().all(|&o| !writes_flags(ssa, o)) => s.flags,
            _ => continue,
        };
        let cond = if on_zero { s.cond.0 } else { s.cond.0 ^ 1 };
        put(ssa, dialects, &BCond { flags, cond: Cond(cond), dest, dest_args, fall, fall_args, attrs }, t);
        ssa.op_mut(t).erase();
        if !ssa.value(rt).has_uses()
            && let Some(d) = ssa.value(rt).defining_op()
        {
            ssa.op_mut(d).erase();
        }
    }
}

/// `c = cset cond`（`csinc c, zr, zr, !cond`）只给同一块里一条 `add r, x, c`（不移位）用：合成 `cinc r, x, cond`
/// （`csinc r, x, x, !cond`，同 LLVM；按比较推进下标，如快排的分区）。新的放在 `cset` 处（标志在那里一定有效），要求
/// `x` 在那之前已经有了；否则放在 `add` 处，要求两者之间没有写标志的 op
fn cset_add_to_cinc(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AddShift, Csinc};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let pos = |o: OpId| ops.iter().position(|&x| x == o);
        for (i, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(s) = ssa.op(c).get::<Csinc>() else { continue };
            if !zr(ssa, s.rn) || !zr(ssa, s.rm) || s.rd.num.is_some() {
                continue;
            }
            let v = ssa.op(c).result(0);
            let [u] = ssa.value(v).uses() else { continue };
            let a = u.op;
            let Some(add) = ssa.op(a).get::<AddShift>() else { continue };
            if add.amount != 0 || add.rd.num.is_some() || add.rd.wide != s.rd.wide {
                continue;
            }
            let x = if add.rm == v && add.rn != v { add.rn } else if add.rn == v && add.shift == 0 && add.rm != v { add.rm } else { continue };
            if zr(ssa, x) {
                continue;
            }
            let Some(j) = pos(a) else { continue };
            // 放的位置：`x` 定义在 `cset` 之前（或块外）就放 `cset` 处；否则 `add` 处，中间不能写标志
            let x_before = ssa.value(x).defining_op().and_then(pos).is_none_or(|d| d < i);
            let at = if x_before {
                c
            } else if (i + 1..j).all(|k| !writes_flags(ssa, ops[k])) {
                a
            } else {
                continue;
            };
            let n = put(ssa, dialects, &Csinc { rn: x, rm: x, flags: s.flags, rd: add.rd, cond: s.cond, ..Default::default() }, at);
            let r = ssa.op(n).result(0);
            let old = ssa.op(a).result(0);
            ssa.value_mut(old).replace_all_uses(r);
            ssa.op_mut(a).erase();
            ssa.op_mut(c).erase();
        }
    }
}

/// 同一块里相邻两次一样的比较（中间没有别的写标志的 op）：后面的结果都换成前面的、删掉后面的
fn merge_flags(ssa: &mut SsaCfg<'_>, region: RegionId) {
    for b in ssa.region(region).blocks().to_vec() {
        let mut last: Option<OpId> = None;
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() || !writes_flags(ssa, o) {
                continue;
            }
            // 写标志但不是比较（调用等）：之前的标志作废，它自己也不参与合并
            if !is_compare(ssa, o) {
                last = None;
                continue;
            }
            if let Some(p) = last
                && same_compare(ssa, p, o)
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

/// `cset c1; cset c2; and a, c1, c2; cbz a`（两个条件都成立才不跳）改成 `cmp1; ccmp <cmp2 的操作数>, #nzcv, ¬k1; b.k2`（同 LLVM
/// 的 and-of-compares → ccmp 链）。`csinc r, xzr, xzr, k` 的值是 ¬k；ccmp 在 ¬k1 成立时做第二个比较，否则把标志设成让 k2 成立的
/// 值，所以最后 k2 成立当且仅当原来 `a == 0`。只认：两个 cset、and、cmp2 的标志都只有这一个使用者；cmp2 是结果不用的 `subs`
/// 立即数（大于 31 的先 movz 进寄存器）或不移位的寄存器形式；cmp1 到 cbz 之间除 cmp2 外没有写标志的 op。[`CCMP_CHAIN`]
fn ccmp_chain(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AndShift, BCond, Cbnz, Cbz, CcmpImm, CcmpReg, Cond, Csinc, Movz, SubsImm, SubsShift};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    let single = |ssa: &SsaCfg<'_>, v: ValueId| ssa.value(v).uses().len() == 1;
    // 让条件 k 成立的 nzcv
    let make_true = |k: u8| -> u32 {
        match k {
            0 => 0b0100,  // eq: Z
            2 => 0b0010,  // hs: C
            4 => 0b1000,  // mi: N
            6 => 0b0001,  // vs: V
            8 => 0b0010,  // hi: C && !Z
            11 => 0b1000, // lt: N != V
            13 => 0b0100, // le: Z || N != V
            _ => 0b0000,  // ne / lo / pl / vc / ls / ge / gt：全 0 时成立
        }
    };
    for b in ssa.region(region).blocks().to_vec() {
        let Some(t) = ssa.block(b).ops().last() else { continue };
        let (rt, dest, dest_args, fall, fall_args, attrs, on_zero) = if let Some(c) = ssa.op(t).get::<Cbz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, true)
        } else if let Some(c) = ssa.op(t).get::<Cbnz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, false)
        } else {
            continue;
        };
        let Some(a) = ssa.value(rt).defining::<AndShift>() else { continue };
        if a.amount != 0 || !single(ssa, rt) {
            continue;
        }
        let (Some(c1), Some(c2)) = (ssa.value(a.rn).defining::<Csinc>(), ssa.value(a.rm).defining::<Csinc>()) else { continue };
        if !single(ssa, a.rn) || !single(ssa, a.rm) || !zr(ssa, c1.rn) || !zr(ssa, c1.rm) || !zr(ssa, c2.rn) || !zr(ssa, c2.rm) {
            continue;
        }
        let (Some(cmp1), Some(cmp2)) = (ssa.value(c1.flags).defining_op(), ssa.value(c2.flags).defining_op()) else { continue };
        if cmp1 == cmp2 || !single(ssa, c2.flags) {
            continue;
        }
        // cmp2：结果不用的 subs 立即数 / 不移位寄存器
        enum Rhs {
            Imm(u32),
            Reg(ValueId),
        }
        let (rn, rhs, wide) = if let Some(c) = ssa.op(cmp2).get::<SubsImm>() {
            if c.lsl12 || ssa.value(ssa.op(cmp2).result(0)).has_uses() {
                continue;
            }
            (c.rn, Rhs::Imm(u32::from(c.imm12)), c.rd.wide)
        } else if let Some(c) = ssa.op(cmp2).get::<SubsShift>() {
            if c.amount != 0 || ssa.value(ssa.op(cmp2).result(0)).has_uses() {
                continue;
            }
            (c.rn, Rhs::Reg(c.rm), c.rd.wide)
        } else {
            continue;
        };
        // cmp1 到 cbz 之间除 cmp2 外不写标志（cmp1、cmp2 都得在本块）
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let (Some(i1), Some(_)) = (ops.iter().position(|&o| o == cmp1), ops.iter().position(|&o| o == cmp2)) else { continue };
        if ops[i1 + 1..ops.len() - 1].iter().any(|&o| o != cmp2 && writes_flags(ssa, o)) {
            continue;
        }
        let (k1, k2) = (c1.cond.0, c2.cond.0);
        let nzcv = mlirformat::UImm(make_true(k2));
        let cond = Cond(k1 ^ 1);
        let ccmp = match rhs {
            Rhs::Imm(k) if k < 32 => put(ssa, dialects, &CcmpImm { wide, rn, imm5: mlirformat::UImm(k), flags: c1.flags, nzcv, cond, ..Default::default() }, t),
            Rhs::Imm(k) => {
                let m = put(ssa, dialects, &Movz { rd: Gpr { wide, num: None }, imm16: k as u16, hw: 0 }, t);
                let rm = ssa.op(m).result(0);
                put(ssa, dialects, &CcmpReg { wide, rn, rm, flags: c1.flags, nzcv, cond, ..Default::default() }, t)
            }
            Rhs::Reg(rm) => put(ssa, dialects, &CcmpReg { wide, rn, rm, flags: c1.flags, nzcv, cond, ..Default::default() }, t),
        };
        let flags = ssa.op(ccmp).result(0);
        // cbz：a == 0 时跳 ⇔ k2 成立；cbnz 反过来
        let bc = if on_zero { k2 } else { k2 ^ 1 };
        put(ssa, dialects, &BCond { flags, cond: Cond(bc), dest, dest_args, fall, fall_args, attrs }, t);
        let (and_op, c1_op, c2_op) = (ssa.value(rt).defining_op(), ssa.value(a.rn).defining_op(), ssa.value(a.rm).defining_op());
        ssa.op_mut(t).erase();
        for o in [and_op, c1_op, c2_op].into_iter().flatten() {
            ssa.op_mut(o).erase();
        }
        if !ssa.value(ssa.op(cmp2).result(1)).has_uses() {
            ssa.op_mut(cmp2).erase();
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Aarch64ExtElim::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 同一块里两次一样的 `cmp` 合成一次；两次一样的 `bl`（实参是同一个值的两份拷贝）都要留着（siphasher 的
    /// `d_rounds` 连调两次，c0b36b891 把第二次当成比较删了）
    #[test]
    fn merges_compares_not_calls() {
        let src = r#"module {
  func.func @t(%arg0: !aarch64.x<0>, %arg1: !aarch64.x<1>, %arg2: !aarch64.x<30>) {
    %0 = aarch64.add_imm %arg0, 0 : !aarch64.x<0> -> !aarch64.x
    %1 = aarch64.add_imm %arg1, 0 : !aarch64.x<1> -> !aarch64.x
    %2:2 = aarch64.subs_shift %0, %1 [shift = 0, amount = 0] : !aarch64.x, !aarch64.x -> !aarch64.x<31>, !aarch64.nzcv
    %3 = aarch64.csel %0, %1, %2#1[cond = 3] : !aarch64.x, !aarch64.x, !aarch64.nzcv -> !aarch64.x
    %4:2 = aarch64.subs_shift %0, %1 [shift = 0, amount = 0] : !aarch64.x, !aarch64.x -> !aarch64.x<31>, !aarch64.nzcv
    %5 = aarch64.csel %1, %0, %4#1[cond = 3] : !aarch64.x, !aarch64.x, !aarch64.nzcv -> !aarch64.x
    %6 = aarch64.add_imm %3, 0 : !aarch64.x -> !aarch64.x<0>
    %7 = aarch64.bl @g implicit(%6) : !aarch64.x<0> -> !aarch64.x<30>
    %8 = aarch64.add_imm %3, 0 : !aarch64.x -> !aarch64.x<0>
    %9 = aarch64.bl @g implicit(%8) : !aarch64.x<0> -> !aarch64.x<30>
    %10 = aarch64.add_imm %5, 0 : !aarch64.x -> !aarch64.x<0>
    aarch64.ret %arg2 implicit(%10) : !aarch64.x<30>, !aarch64.x<0>
  }
}
"#;
        let out = run(src);
        assert_eq!(out.matches("aarch64.bl").count(), 2, "{out}");
        assert_eq!(out.matches("aarch64.subs_shift").count(), 1, "{out}");
    }
}
