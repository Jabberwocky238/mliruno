//! `Aarch64ExtElim`（`aarch64-ext-elim`）：删掉多余的整数扩展。跑在选指令之后、调度之前，只看 aarch64 方言（机器层）。
//!
//! 选指令把 i8 / i16 / i32 放在 64 位寄存器里，每次要用整个寄存器之前都先扩展（`ubfm` / `sbfm`，即 `uxtb`、`ubfx`、
//! `sxtw` 等）。很多扩展是多余的，这里按两种分析删掉：
//! - 已知位（`KnownBits`）：源值高位已经是 0（`ldrb`、`ldr w`、常量、`and` 立即数、32 位运算的结果……）时零扩展是空操作；
//!   源值已经是从不多于这些位符号扩展来的（`ldrsw`、`sxtw` 后……）时符号扩展是空操作；
//! - 所需位（demanded bits）：扩展结果的所有使用者只看低 w 位（`strb` / `strh` / `str w` 存的值、更窄的扩展、
//!   `and` 立即数，以及低位只依赖低位的 `add` / `sub` / `mul` / 逻辑运算，结果又只被看低位）时，扩展也是多余的。
//!
//! 另外把扩展套扩展合成一个：外层扩展 w 位、内层扩展不少于 w 位时，外层直接读内层的源值，内层没人用了就删掉；
//! 同一块里物化同一个立即数（`movz` / `movn` / `movk` 链，值与类型都相同）的，后面的改用前面的那份
//! （如 i32 与 i64 各写一次的常量，选指令后成了同一个 64 位值）。
//!
//! 块参数的已知位取各前驱传来的值的交汇（乐观初值，迭代到不动点，循环里传递的值也算得出）；没有前驱的块参数
//! （函数形参）当作未知。只替换类型相同的值（虚拟寄存器换虚拟寄存器），不碰物理寄存器。

use alloc::vec::Vec;

use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Gpr};
use mlirformat::{Exec, SsaCfg};
use mlircontext::{IdMap, OpId, ValueId};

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
        let branches = BranchTable::machine();
        for f in funcs {
            merge_consts(ssa, f);
            // 删一个扩展可能让另一个也能删（链、所需位变小），做到不再变
            for _ in 0..8 {
                if !round(ssa, f, &branches) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 一个扩展：`ubfm` / `sbfm` 的 `immr = 0` 形式，把低 `width` 位零 / 符号扩展
#[derive(Clone, Copy)]
struct Ext {
    src: ValueId,
    width: u8,
    signed: bool,
}

fn ext_of(ssa: &SsaCfg<'_>, o: OpId) -> Option<Ext> {
    if let Some(u) = ssa.op(o).get::<aarch64::Ubfm>()
        && u.immr == 0
        && u.imms < 63
    {
        return Some(Ext { src: u.rn, width: u.imms + 1, signed: false });
    }
    if let Some(s) = ssa.op(o).get::<aarch64::Sbfm>()
        && s.immr == 0
        && s.imms < 63
    {
        return Some(Ext { src: s.rn, width: s.imms + 1, signed: true });
    }
    None
}

/// 一个值的已知位：`zero` 位往上都是 0；`sign`：值等于自己低 `sign` 位的符号扩展。都是 64 时什么也不知道；
/// 交汇取较宽者（[`Known::join`]）
#[derive(Clone, Copy)]
struct Known {
    zero: u8,
    sign: u8,
}

const UNKNOWN: Known = Known { zero: 64, sign: 64 };

/// 还没算到（乐观初值：值是 0）
const BOTTOM: Known = Known { zero: 0, sign: 1 };

impl Known {
    fn join(self, o: Known) -> Known {
        Known { zero: self.zero.max(o.zero), sign: self.sign.max(o.sign) }
    }

    fn zext(w: u8) -> Self {
        Known { zero: w, sign: (w + 1).min(64) }
    }

    fn sext(w: u8) -> Self {
        Known { zero: 64, sign: w }
    }

    /// 常量
    fn constant(v: u64) -> Self {
        let zero = (64 - v.leading_zeros()) as u8;
        let sign = if (v as i64) < 0 { (65 - v.leading_ones()) as u8 } else { (zero + 1).min(64) };
        Known { zero, sign }
    }
}

fn gpr(ssa: &SsaCfg<'_>, v: ValueId) -> Option<Gpr> {
    Gpr::try_from(ssa.value(v).ty()).ok()
}

/// 立即数的有效位数（最高的 1 在第几位之上）
fn bits(m: u64) -> u8 {
    (64 - m.leading_zeros()) as u8
}

/// `o` 的结果（第一个）的已知位
fn known_of(ssa: &SsaCfg<'_>, o: OpId, k: &IdMap<ValueId, Known>) -> Known {
    let get = |v: ValueId| k.get(&v).copied().unwrap_or(BOTTOM);
    let op = ssa.op(o);
    let mut r = if let Some(e) = ext_of(ssa, o) {
        if e.signed { Known::sext(e.width) } else { Known::zext(e.width) }
    } else if let Some(u) = op.get::<aarch64::Ubfm>() {
        if u.imms == 63 {
            // `lsr #s`：imms = 63，immr = s
            Known::zext(get(u.rn).zero.saturating_sub(u.immr))
        } else if u.imms >= u.immr {
            // `ubfx`：取 immr..=imms 位放到最低
            Known::zext((u.imms - u.immr + 1).min(get(u.rn).zero.saturating_sub(u.immr)))
        } else {
            // `ubfiz` / `lsl #s`：低 imms + 1 位左移 64 - immr 位（lsl 时 imms + 1 = 64 - s 正是全部有效位）
            let s = 64 - u.immr;
            Known::zext((get(u.rn).zero.min(u.imms + 1) + s).min(64))
        }
    } else if let Some(m) = op.get::<aarch64::Movz>() {
        Known::constant(u64::from(m.imm16) << (16 * u32::from(m.hw)))
    } else if let Some(m) = op.get::<aarch64::Movn>() {
        let v = !(u64::from(m.imm16) << (16 * u32::from(m.hw)));
        if m.rd.wide { Known::constant(v) } else { Known::constant(v & 0xffff_ffff) }
    } else if let Some(a) = op.get::<aarch64::AndImm>() {
        Known::zext(bits(a.imm))
    } else if op.get::<aarch64::Ldrb>().is_some() || op.get::<aarch64::LdrbReg>().is_some() {
        Known::zext(8)
    } else if op.get::<aarch64::Ldrh>().is_some() || op.get::<aarch64::LdrhReg>().is_some() {
        Known::zext(16)
    } else if let Some(l) = op.get::<aarch64::Ldr>() {
        if matches!(l.rt, DataReg::Gpr(Gpr { wide: false, .. })) { Known::zext(32) } else { UNKNOWN }
    } else if let Some(l) = op.get::<aarch64::LdrReg>() {
        if l.rt.wide { UNKNOWN } else { Known::zext(32) }
    } else if let Some(l) = op.get::<aarch64::Ldrsb>() {
        if matches!(l.rt, DataReg::Gpr(Gpr { wide: false, .. })) { Known::zext(32) } else { Known::sext(8) }
    } else if let Some(l) = op.get::<aarch64::LdrsbReg>() {
        if l.rt.wide { Known::sext(8) } else { Known::zext(32) }
    } else if let Some(l) = op.get::<aarch64::Ldrsh>() {
        if matches!(l.rt, DataReg::Gpr(Gpr { wide: false, .. })) { Known::zext(32) } else { Known::sext(16) }
    } else if let Some(l) = op.get::<aarch64::LdrshReg>() {
        if l.rt.wide { Known::sext(16) } else { Known::zext(32) }
    } else if op.get::<aarch64::Ldrsw>().is_some() || op.get::<aarch64::LdrswReg>().is_some() {
        Known::sext(32)
    } else if let Some(a) = op.get::<aarch64::AndShift>().filter(|a| a.amount == 0) {
        Known::zext(get(a.rn).zero.min(get(a.rm).zero))
    } else if let Some(a) = op.get::<aarch64::OrrShift>().filter(|a| a.amount == 0) {
        Known::zext(get(a.rn).zero.max(get(a.rm).zero))
    } else if let Some(a) = op.get::<aarch64::EorShift>().filter(|a| a.amount == 0) {
        Known::zext(get(a.rn).zero.max(get(a.rm).zero))
    } else if let Some(a) = op.get::<aarch64::AddShift>().filter(|a| a.amount == 0) {
        // 进位最多多一位
        Known::zext((get(a.rn).zero.max(get(a.rm).zero) + 1).min(64))
    } else if let Some(l) = op.get::<aarch64::Lsrv>() {
        Known::zext(get(l.rn).zero)
    } else if let Some(d) = op.get::<aarch64::Udiv>() {
        Known::zext(get(d.rn).zero)
    } else if let Some(c) = op.get::<aarch64::Csel>() {
        let (a, b) = (get(c.rn), get(c.rm));
        Known { zero: a.zero.max(b.zero), sign: a.sign.max(b.sign) }
    } else if let Some(c) = op.get::<aarch64::Csinc>() {
        // cond ? rn : rm + 1；`cset` 是两边都为零寄存器
        let (a, b) = (get(c.rn), get(c.rm));
        if b.zero < 63 { Known::zext(a.zero.max(b.zero + 1)) } else { UNKNOWN }
    } else {
        UNKNOWN
    };
    // 32 位运算写 w 寄存器，高 32 位清零
    if op.results().len() == 1 && gpr(ssa, op.result(0)).is_some_and(|g| !g.wide) && r.zero > 32 {
        r = Known::zext(32);
    }
    r
}

/// 使用者 `u` 要 `v` 的低几位（结果要低几位由 `dem` 给出）；看不懂的使用者要全部 64 位
fn demand(ssa: &SsaCfg<'_>, u: OpId, v: ValueId, dem: &IdMap<ValueId, u8>) -> u8 {
    let op = ssa.op(u);
    let res = || if op.results().len() == 1 { dem.get(&op.result(0)).copied().unwrap_or(0) } else { 64 };
    if let Some(s) = op.get::<aarch64::Strb>() {
        return if s.rn == v { 64 } else { 8 };
    }
    if let Some(s) = op.get::<aarch64::Strh>() {
        return if s.rn == v { 64 } else { 16 };
    }
    if let Some(s) = op.get::<aarch64::Str>() {
        return if s.rn != v && s.kind == DataKind::W { 32 } else { 64 };
    }
    if let Some(s) = op.get::<aarch64::StrbReg>() {
        return if s.rn == v || s.rm == v { 64 } else { 8 };
    }
    if let Some(s) = op.get::<aarch64::StrhReg>() {
        return if s.rn == v || s.rm == v { 64 } else { 16 };
    }
    if let Some(s) = op.get::<aarch64::StrReg>() {
        return if s.rn == v || s.rm == v || s.wide { 64 } else { 32 };
    }
    if let Some(e) = ext_of(ssa, u) {
        return e.width;
    }
    if let Some(a) = op.get::<aarch64::AndImm>() {
        return bits(a.imm).min(res());
    }
    // 低 k 位只依赖操作数低 k 位的运算（加减乘、逻辑运算；第二个操作数左移 s 时要的少 s 位）
    if op.get::<aarch64::AddImm>().is_some() || op.get::<aarch64::SubImm>().is_some() || op.get::<aarch64::Madd>().is_some() || op.get::<aarch64::Msub>().is_some() {
        return res();
    }
    let shifted = |rn: ValueId, rm: ValueId, shift: u8, amount: u8| -> u8 {
        let r = res();
        let for_rm = if shift == 0 { r.saturating_sub(amount) } else { 64 };
        match (rn == v, rm == v) {
            (true, true) => r.max(for_rm),
            (true, false) => r,
            _ => for_rm,
        }
    };
    if let Some(a) = op.get::<aarch64::AddShift>() {
        return shifted(a.rn, a.rm, a.shift, a.amount);
    }
    if let Some(a) = op.get::<aarch64::SubShift>() {
        return shifted(a.rn, a.rm, a.shift, a.amount);
    }
    if let Some(a) = op.get::<aarch64::AndShift>() {
        return shifted(a.rn, a.rm, a.shift, a.amount);
    }
    if let Some(a) = op.get::<aarch64::OrrShift>() {
        return shifted(a.rn, a.rm, a.shift, a.amount);
    }
    if let Some(a) = op.get::<aarch64::EorShift>() {
        return shifted(a.rn, a.rm, a.shift, a.amount);
    }
    64
}

/// 扩展的结果能直接换成源值：类型相同的虚拟寄存器
fn replaceable(ssa: &SsaCfg<'_>, r: ValueId, src: ValueId) -> bool {
    ssa.value(r).ty() == ssa.value(src).ty() && gpr(ssa, r).is_some_and(|g| g.num.is_none())
}

/// 一遍：算已知位与所需位，删 / 改扩展。有改动返回 `true`
fn round(ssa: &mut SsaCfg<'_>, f: OpId, branches: &BranchTable) -> bool {
    let Some(&region) = ssa.op(f).regions().first() else { return false };
    let blocks: Vec<_> = ssa.region(region).blocks().to_vec();
    let ops: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
    // 已知位：从"还没算到"往上涨到不动点（块参数取各前驱传来的值的交汇；交汇与各 op 的推算都是单调的）
    let mut known: IdMap<ValueId, Known> = IdMap::default();
    let mut converged = false;
    for _ in 0..64 {
        let mut changed = false;
        let mut set = |known: &mut IdMap<ValueId, Known>, v: ValueId, k: Known| {
            if known.get(&v).is_none_or(|&o| o.zero != k.zero || o.sign != k.sign) {
                known.insert(v, k);
                changed = true;
            }
        };
        for &b in &blocks {
            let preds = ssa.block(b).preds();
            for (i, &a) in ssa.block(b).args().iter().enumerate() {
                let mut k = if preds.is_empty() { UNKNOWN } else { BOTTOM };
                for p in preds {
                    match branches.operands(ssa, p.op, p.index as usize).and_then(|vs| vs.get(i).copied()) {
                        Some(x) => k = k.join(known.get(&x).copied().unwrap_or(BOTTOM)),
                        None => k = UNKNOWN,
                    }
                }
                set(&mut known, a, k);
            }
        }
        for &o in &ops {
            if ssa.op(o).results().len() == 1 {
                let k = known_of(ssa, o, &known);
                set(&mut known, ssa.op(o).result(0), k);
            } else {
                for &r in ssa.op(o).results() {
                    set(&mut known, r, UNKNOWN);
                }
            }
        }
        if !changed {
            converged = true;
            break;
        }
    }
    // 没收敛（到了迭代上限）时乐观值不可信，全当未知
    if !converged {
        known.clear();
    }
    // 所需位：从 0 往上涨到不动点
    let mut dem: IdMap<ValueId, u8> = IdMap::default();
    loop {
        let mut changed = false;
        for &o in ops.iter().rev() {
            if ssa.op(o).results().len() != 1 {
                continue;
            }
            let v = ssa.op(o).result(0);
            let mut d = 0u8;
            for u in ssa.value(v).uses() {
                d = d.max(demand(ssa, u.op, v, &dem));
                if d == 64 {
                    break;
                }
            }
            if dem.get(&v).copied().unwrap_or(0) != d {
                dem.insert(v, d);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // 先按已知位删、合并扩展链（都不改值本身）；有改动就重算，下一轮再说
    let mut changed = false;
    for &o in &ops {
        if !ssa.op(o).exists() {
            continue;
        }
        let Some(e) = ext_of(ssa, o) else { continue };
        let r = ssa.op(o).result(0);
        let src = known.get(&e.src).copied().unwrap_or(UNKNOWN);
        let redundant = if e.signed { src.sign <= e.width } else { src.zero <= e.width };
        if redundant && replaceable(ssa, r, e.src) {
            ssa.value_mut(r).replace_all_uses(e.src);
            ssa.op_mut(o).erase();
            changed = true;
            continue;
        }
        // 扩展套扩展：内层扩展不少于 w 位时低 w 位不变，外层直接读内层的源
        if let Some(d) = ssa.value(e.src).defining_op()
            && let Some(inner) = ext_of(ssa, d)
            && inner.width >= e.width
            && ssa.value(inner.src).ty() == ssa.value(e.src).ty()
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
    // 再按所需位删：使用者都只看低 w 位。删掉的扩展的使用者改读源值，要的仍不多于 w 位，所以这一批彼此不冲突
    // （这会改高位，已知位由此过时，所以放在最后、下一轮重算）
    for &o in &ops {
        let Some(e) = ext_of(ssa, o) else { continue };
        let r = ssa.op(o).result(0);
        if dem.get(&r).copied().unwrap_or(0) <= e.width && replaceable(ssa, r, e.src) {
            ssa.value_mut(r).replace_all_uses(e.src);
            ssa.op_mut(o).erase();
            changed = true;
        }
    }
    changed
}

/// 常量物化链（`movz` / `movn` 起头、`movk` 接着改）的 64 位值；不是常量为 `None`
fn const_of(ssa: &SsaCfg<'_>, o: OpId) -> Option<u64> {
    let op = ssa.op(o);
    let w = |rd: Gpr, v: u64| if rd.wide { v } else { v & 0xffff_ffff };
    if let Some(m) = op.get::<aarch64::Movz>() {
        return Some(w(m.rd, u64::from(m.imm16) << (16 * u32::from(m.hw))));
    }
    if let Some(m) = op.get::<aarch64::Movn>() {
        return Some(w(m.rd, !(u64::from(m.imm16) << (16 * u32::from(m.hw)))));
    }
    if let Some(m) = op.get::<aarch64::Movk>() {
        let base = const_of(ssa, ssa.value(m.rd_in).defining_op()?)?;
        let sh = 16 * u32::from(m.hw);
        return Some(w(m.rd, (base & !(0xffff_u64 << sh)) | (u64::from(m.imm16) << sh)));
    }
    None
}

/// 删掉没人用的常量链 `o`（`movk` 的输入跟着删）
fn erase_const_chain(ssa: &mut SsaCfg<'_>, o: OpId) {
    let inputs = ssa.op(o).operands().to_vec();
    ssa.op_mut(o).erase();
    for x in inputs {
        if !ssa.value(x).has_uses()
            && let Some(d) = ssa.value(x).defining_op()
            && const_of(ssa, d).is_some()
        {
            erase_const_chain(ssa, d);
        }
    }
}

/// 同一块里同值、同类型的常量物化合成一份：链的最后一条（结果给常量以外的 op 用）按值查，后面的改用前面的
fn merge_consts(ssa: &mut SsaCfg<'_>, f: OpId) {
    let Some(&region) = ssa.op(f).regions().first() else { return };
    for b in ssa.region(region).blocks().to_vec() {
        let mut seen: Vec<(u64, ValueId)> = Vec::new();
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() || ssa.op(o).results().len() != 1 {
                continue;
            }
            let Some(v) = const_of(ssa, o) else { continue };
            let r = ssa.op(o).result(0);
            // 链中间的（只给下一条 movk 用）不算
            if ssa.value(r).uses().iter().all(|u| ssa.op(u.op).get::<aarch64::Movk>().is_some()) {
                continue;
            }
            match seen.iter().find(|&&(k, x)| k == v && replaceable(ssa, r, x)) {
                Some(&(_, x)) => {
                    ssa.value_mut(r).replace_all_uses(x);
                    erase_const_chain(ssa, o);
                }
                None => seen.push((v, r)),
            }
        }
    }
}
