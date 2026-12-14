//! llvm 整数运算、比较、选择、扩展与截断、常量的 [`Select`]（与目标无关的展开写一次）。
//!
//! 值的约定：一律 64 位运算，`i8` / `i16` / `i32` 回绕的运算（加、减、乘、左移）后补一次符号扩展，
//! 无符号的除法、余数、右移先零扩展；`i1` 的加减即异或、乘即与。右边是常量且放得进目标的立即数时用立即数形式
//! （[`Isel::imm_arith`] / [`Isel::imm_logic`]）。除法、余数由目标给（[`Isel::divrem`]）。
//! 目标开了 [`Isel::LOOSE`] 时，结果只被只看低位的使用者用到（[`low_bits_only`]）就不补符号扩展。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::wide;
use super::float::{fconst, fkind, fselect, fzero};
use super::{Isel, IselTarget, Select, SelectRule, is_wide};
use crate::{Rewriter, RuleTable};

/// 二元整数运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
    SDiv,
    UDiv,
    SRem,
    URem,
}

/// `op` 的结果只有低 `w` 位被用到：每个使用者都是同宽的 `llvm.store`（存的值）、`llvm.trunc`、`llvm.zext`（自己补零扩展）、
/// `crc32*` 内建，或自己回绕后会补符号扩展的 `add` / `sub` / `mul` / `shl`（左操作数）。这时结果不必补符号扩展
/// （高位不定，使用者只读低 `w` 位）。使用者已转换过（不再是 llvm op）时保守地返回 `false`
pub(crate) fn low_bits_only(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    users_ok(rw, op, 0)
}

/// 只看低位的使用者的判断（见 [`low_bits_only`]）；`and` / `or` / `xor` 的结果低位只取决于输入的低位，
/// 但它们自己不补符号扩展，所以要它们的使用者也只看低位（递归，深度有限）。循环 / 漏斗移位（`fshl` / `fshr`）
/// 的结果低位只取决于输入的低位，算只看低位
fn users_ok(rw: &Rewriter<'_, '_>, op: OpId, depth: u32) -> bool {
    let ssa = rw.ssa();
    let res = ssa.op(op).result(0);
    let uses = ssa.value(res).uses();
    !uses.is_empty()
        && uses.iter().all(|u| {
            let o = ssa.op(u.op);
            if let Some(s) = o.get::<llvm::StoreOp>() {
                s.value == res && s.addr != res
            } else if let Some(s) = o.get::<llvm::ShlOp>() {
                s.lhs == res && s.rhs != res
            } else if let Some(c) = o.get::<llvm::CallIntrinsicOp>() {
                // `crc32*` 的两个操作数都只读低位（crc 是 W，数据按宽度读 W / X 的低位）
                matches!(&c.intrin, mlircontext::Attribute::Str { lit, .. } if lit.starts_with("llvm.aarch64.crc32"))
            } else if o.is::<llvm::AndOp>() || o.is::<llvm::OrOp>() || o.is::<llvm::XOrOp>() {
                depth < 6 && users_ok(rw, u.op, depth + 1)
            } else {
                o.is::<llvm::TruncOp>()
                    || o.is::<llvm::AddOp>()
                    || o.is::<llvm::SubOp>()
                    || o.is::<llvm::MulOp>()
                    || o.is::<llvm::FshlOp>()
                    || o.is::<llvm::FshrOp>()
                    // `zext` 只读低位：它自己补零扩展（源已知是零扩展的取数时才省，见 `zero_extended`）
                    || o.is::<llvm::ZExtOp>()
            }
        })
}

/// 二元运算：转换并替换 `op`；类型不支持时返回 `false`
/// 乘法 `mul` 的结果只被同一块里的一个 `add`（任一边）或 `sub`（右边）用一次：返回那个使用者（乘加 / 乘减合成一条，
/// 同 LLVM 的 `madd` / `msub`）
/// `i64` 乘法 `mul` 能用 [`Isel::mul_u32`]：两边各是 `i32` 的 `zext`（给出源与只被这次乘法用的 `zext`）或 0..=`u32::MAX` 的常量，
/// 且至少一边是 `zext`。只认源恰为 32 位的：更窄的源按约定是符号扩展的，低 32 位不等于零扩展的值
fn mul_u32_parts<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, mul: OpId) -> Option<[(ValueId, Option<OpId>); 2]> {
    if !E::MUL_U32 {
        return None;
    }
    let ssa = e.rw().ssa();
    let m = ssa.op(mul).get::<llvm::MulOp>()?;
    if E::width_of(&m.res) != Some(64) {
        return None;
    }
    let part = |v: ValueId| -> Option<(ValueId, Option<OpId>)> {
        let d = ssa.value(v).defining_op()?;
        let z = ssa.op(d).get::<llvm::ZExtOp>()?;
        (ssa.value(z.arg).ty().int_width().map(|(w, _)| w) == Some(32)).then(|| (z.arg, (ssa.value(v).uses().len() == 1).then_some(d)))
    };
    let (pa, pb) = (part(m.lhs), part(m.rhs));
    let small = |k: Option<i64>| k.is_some_and(|k| (0..=i64::from(u32::MAX)).contains(&k));
    match (pa, pb) {
        (Some(a), Some(b)) => Some([a, b]),
        (Some(a), None) if small(e.const_int(m.rhs)) => Some([a, (m.rhs, None)]),
        (None, Some(b)) if small(e.const_int(m.lhs)) => Some([(m.lhs, None), b]),
        _ => None,
    }
}

/// `v` 由与 `like` 同块、只用一次的 `llvm.mul` 定义
fn single_mul(rw: &Rewriter<'_, '_>, v: ValueId, like: OpId) -> bool {
    let ssa = rw.ssa();
    ssa.value(v).uses().len() == 1
        && ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).get::<llvm::MulOp>().is_some() && ssa.op(d).parent_block() == ssa.op(like).parent_block())
}

fn fused_mul(rw: &Rewriter<'_, '_>, mul: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let res = ssa.op(mul).result(0);
    let [u] = ssa.value(res).uses() else { return None };
    let user = ssa.op(u.op);
    if user.parent_block() != ssa.op(mul).parent_block() {
        return None;
    }
    let ok = match (user.get::<llvm::AddOp>(), user.get::<llvm::SubOp>()) {
        // add 只合成一个乘法（先看右边）：两边都是可合成的乘法时左边的照常选，否则它一直让出、add 又取不到它的值
        (Some(a), _) => a.lhs != a.rhs && (a.rhs == res || !single_mul(rw, a.rhs, mul)),
        (_, Some(s)) => s.rhs == res && s.lhs != res,
        _ => false,
    };
    ok.then_some(u.op)
}

fn binary<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, k: Bin, lhs: ValueId, rhs: ValueId) -> bool {
    let rw = &*e.rw();
    let Some(w) = E::width_of(rw.ssa().value(lhs).ty()) else { return false };
    if w > 1 && k == Bin::Mul && fused_mul(rw, op).is_some() {
        // 留给使用它的 add / sub 合成乘加 / 乘减
        return false;
    }
    let loose = E::LOOSE && w > 1 && w < 64 && low_bits_only(rw, op);
    if w > 1 && matches!(k, Bin::Add | Bin::Sub) {
        let cand: &[ValueId] = if k == Bin::Add { &[rhs, lhs] } else { &[rhs] };
        let found = cand.iter().find_map(|&v| {
            let d = rw.ssa().value(v).defining_op()?;
            let m = rw.ssa().op(d).get::<llvm::MulOp>()?;
            (fused_mul(rw, d) == Some(op)).then_some((v, d, m.lhs, m.rhs))
        });
        if let Some((v, d, x, y)) = found {
            let other = if v == rhs { lhs } else { rhs };
            let (Some(c), Some(x), Some(y)) = (e.get(other), e.get(x), e.get(y)) else { return false };
            let r = if k == Bin::Add { e.mul_add(x, y, c) } else { e.mul_sub(x, y, c) };
            let r = if w < 64 && !loose { e.sext(r, w) } else { r };
            e.replace(op, &[r]);
            e.rw().erase(d);
            return true;
        }
    }
    if k == Bin::Mul
        && let Some([(x, zx), (y, zy)]) = mul_u32_parts(e, op)
    {
        let (Some(a), Some(b)) = (e.get(x), e.get(y)) else { return false };
        let r = e.mul_u32(a, b);
        e.replace(op, &[r]);
        for z in [zx, zy].into_iter().flatten() {
            e.rw().erase(z);
        }
        return true;
    }
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let imm = e.const_int(rhs);
    let r = if w == 1 { bool_op(e, k, a, b) } else { int_op(e, k, w, a, b, imm, loose) };
    e.replace(op, &[r]);
    true
}

/// `i1` 的运算（0 / 1）
fn bool_op<'s, 'a>(e: &mut impl Isel<'s, 'a>, k: Bin, a: ValueId, b: ValueId) -> ValueId {
    match k {
        Bin::Add | Bin::Sub | Bin::Xor => e.xor(a, b),
        Bin::Mul | Bin::And => e.and(a, b),
        Bin::Or => e.or(a, b),
        // 移位量只能是 0；除数只能是 1
        Bin::Shl | Bin::LShr | Bin::AShr | Bin::SDiv | Bin::UDiv => a,
        Bin::SRem | Bin::URem => e.li(0),
    }
}

/// `w` 位（2..=64）整数的运算；`imm`：右边是常量时的值；`loose`：结果只有低 `w` 位被用到，不补符号扩展
fn int_op<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, k: Bin, w: u32, a: ValueId, b: ValueId, imm: Option<i64>, loose: bool) -> ValueId {
    let small = w < 64;
    let wrap = |e: &mut E, r: ValueId| if small && !loose { e.sext(r, w) } else { r };
    // 立即数形式
    if let Some(c) = imm {
        let shift = u8::try_from(c).ok().filter(|&s| u32::from(s) < w);
        match (k, shift) {
            (Bin::Add, _) if E::imm_arith(c) => {
                let r = e.add_imm(a, c);
                return wrap(e, r);
            }
            (Bin::Sub, _) if E::imm_arith(c) && E::imm_arith(c.wrapping_neg()) => {
                let r = e.add_imm(a, -c);
                return wrap(e, r);
            }
            (Bin::And, _) if E::imm_logic(c) => return e.and_imm(a, c as u64),
            (Bin::Or, _) if E::imm_logic(c) => return e.or_imm(a, c),
            (Bin::Xor, _) if E::imm_logic(c) => return e.xor_imm(a, c),
            (Bin::Shl, Some(s)) => {
                let r = e.shl(a, s);
                return wrap(e, r);
            }
            (Bin::LShr | Bin::AShr, Some(0)) => return a,
            // 零扩展后右移至少一位：结果在 w 位的正数范围里，不用补符号扩展
            (Bin::LShr, Some(s)) => {
                let z = if small { e.zext(a, w) } else { a };
                return e.lshr(z, s);
            }
            (Bin::AShr, Some(s)) => return e.ashr(a, s),
            // 乘 2^k ± 1：移位再加 / 减（两条单周期指令，乘法要 3～4 个周期）
            (Bin::Mul, _) if c > 2 && ((c - 1) as u64).is_power_of_two() && ((c - 1).trailing_zeros()) < w => {
                let t = e.shl(a, (c - 1).trailing_zeros() as u8);
                let r = e.add(t, a);
                return wrap(e, r);
            }
            (Bin::Mul, _) if c > 2 && c < i64::MAX && ((c + 1) as u64).is_power_of_two() && ((c + 1).trailing_zeros()) < w => {
                let t = e.shl(a, (c + 1).trailing_zeros() as u8);
                let r = e.sub(t, a);
                return wrap(e, r);
            }
            _ => {}
        }
    }
    match k {
        Bin::And => return e.and(a, b),
        Bin::Or => return e.or(a, b),
        Bin::Xor => return e.xor(a, b),
        _ => {}
    }
    // 无符号的除法与右移要先零扩展
    let (x, y) = if small && matches!(k, Bin::UDiv | Bin::URem) {
        (e.zext(a, w), e.zext(b, w))
    } else if small && k == Bin::LShr {
        (e.zext(a, w), b)
    } else {
        (a, b)
    };
    let r = match k {
        Bin::Add => e.add(x, y),
        Bin::Sub => e.sub(x, y),
        Bin::Mul => e.mul(x, y),
        Bin::Shl => e.shl_var(x, y),
        Bin::LShr => e.lshr_var(x, y),
        Bin::AShr => e.ashr_var(x, y),
        Bin::SDiv => e.divrem(true, false, x, y),
        Bin::UDiv => e.divrem(false, false, x, y),
        Bin::SRem => e.divrem(true, true, x, y),
        Bin::URem => e.divrem(false, true, x, y),
        Bin::And | Bin::Or | Bin::Xor => unreachable!("上面已返回"),
    };
    // 回绕的运算补符号扩展（有符号的除法、余数、算术右移与无符号的结果不会越出 w 位的约定）
    match k {
        Bin::Add | Bin::Sub | Bin::Mul | Bin::Shl => wrap(e, r),
        // 无符号的结果可能越出有符号的范围，补符号扩展
        Bin::UDiv | Bin::URem | Bin::LShr if small && !loose => e.sext(r, w),
        _ => r,
    }
}

// ---- 比较 ----

/// `i1` 上的有符号谓词换成等价的无符号谓词（`i1` 为 0 / 1：有符号次序（1 即 -1）恰与无符号相反）
pub(crate) const fn bool_signed(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Ugt,
        ICmpPredicate::Sle => ICmpPredicate::Uge,
        ICmpPredicate::Sgt => ICmpPredicate::Ult,
        ICmpPredicate::Sge => ICmpPredicate::Ule,
        p => p,
    }
}

/// `icmp`：比较，返回（标志, 条件码）。值都按约定扩展到 64 位，直接 64 位比较
pub(crate) fn icmp<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, c: &llvm::ICmpOp) -> Option<(ValueId, u8)> {
    let w = e.value_width(c.lhs)?;
    let a = e.get(c.lhs)?;
    let flags = match e.const_int(c.rhs) {
        Some(k) if E::imm_arith(k) => e.cmp_imm(a, k),
        _ => {
            let b = e.get(c.rhs)?;
            e.cmp(a, b)
        }
    };
    Some((flags, E::int_cond(c.predicate, w)))
}

/// `icmp` / `fcmp` 的结果只给同一块里的 `cond_br` 当条件时，返回那个 `cond_br`
pub(crate) fn fused_into_branch(rw: &Rewriter<'_, '_>, cmp: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    // `i128` 的比较在 `wide.rs` 里单独做
    if ssa.op(cmp).get::<llvm::ICmpOp>().is_some_and(|c| is_wide(ssa.value(c.lhs).ty())) {
        return None;
    }
    let user = u.op;
    (ssa.op(user).name() == "llvm.cond_br" && ssa.op(user).parent_block() == ssa.op(cmp).parent_block() && ssa.op(user).operands().first() == Some(&v)).then_some(user)
}

/// 整数比较 `cmp` 只被同一块里的一个整数 / 指针 `llvm.select` 当条件用一次：返回那个 select（比较与条件选择合成，
/// 不先把比较结果物化成 0 / 1 再比一次，同 LLVM 的 `cmp` + `csel`）
fn fused_into_select<'s, 'a: 's, E: Isel<'s, 'a>>(rw: &Rewriter<'_, '_>, cmp: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let c = ssa.op(cmp).get::<llvm::ICmpOp>()?;
    if is_wide(ssa.value(c.lhs).ty()) {
        return None;
    }
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    let s = ssa.op(u.op).get::<llvm::SelectOp>()?;
    (s.condition == v && s.true_value != v && s.false_value != v && E::width_of(&s.res).is_some() && ssa.op(u.op).parent_block() == ssa.op(cmp).parent_block()).then_some(u.op)
}

/// llvm.icmp：只被同一块里的 `cond_br` 用一次时不在这里转，留给 `cond_br` 合成比较 + 条件跳转
impl<'a> Select<'a> for llvm::ICmpOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide::icmp(e, op, self) {
            return true;
        }
        let r = self;
        let rw = &*e.rw();
        if fused_into_branch(rw, op).is_some() || fused_into_select::<E>(rw, op).is_some() {
            return false;
        }
        let Some((flags, cond)) = icmp(e, r) else { return false };
        let v = e.setcc(flags, cond);
        e.replace(op, &[v]);
        true
    }
}

fn select<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::SelectOp) -> Option<ValueId> {
    E::width_of(&r.res)?;
    let (c, a, b) = (e.get(r.condition)?, e.get(r.true_value)?, e.get(r.false_value)?);
    let flags = e.test(c);
    Some(e.select(flags, E::NE, a, b))
}

/// llvm.select：整数、指针为 `c` 与 0 比较 + 条件选择；浮点转 [`fselect`]
/// 后端为 Rust `as`（浮点转整数）生成的夹紧链的最外一层：
/// `select(uno x x, 0, select(oge x hi, MAX, select(olt x lo, MIN, fptosi/fptoui x)))`，结果 32 / 64 位，
/// 界限是有符号 `∓2^(w-1)` / 无符号 `0、2^w`、MIN / MAX 是该类型的极值——是时给出转换的结果
fn saturating_cast(ssa: &mlirformat::SsaCfg<'_>, outer: &llvm::SelectOp) -> Option<ValueId> {
    use crate::consts::ConstQuery;
    use llvm::FCmpPredicate as F;
    let w = match outer.res {
        mlircontext::Type::Integer { width: w @ (32 | 64), .. } => w,
        _ => return None,
    };
    let fcmp = |v: ValueId, p: F| ssa.value(v).defining::<llvm::FCmpOp>().filter(|c| c.predicate == p);
    let int = |v: ValueId| ssa.const_int(v);
    let flt = |v: ValueId| mlircontext::Const::try_from(&ssa.const_attr(v)?).ok()?.as_float().map(mlircontext::ApFloat::to_f64);
    // NaN → 0
    let nan = fcmp(outer.condition, F::Uno)?;
    let x = nan.lhs;
    if nan.rhs != x || !int(outer.true_value)?.is_zero() {
        return None;
    }
    let s2 = ssa.value(outer.false_value).defining::<llvm::SelectOp>()?;
    let over = fcmp(s2.condition, F::Oge)?;
    let s1 = ssa.value(s2.false_value).defining::<llvm::SelectOp>()?;
    let under = fcmp(s1.condition, F::Olt)?;
    if over.lhs != x || under.lhs != x {
        return None;
    }
    let (kmax, kmin) = (int(s2.true_value)?, int(s1.true_value)?);
    let (hi, lo) = (flt(over.rhs)?, flt(under.rhs)?);
    let two = |e: u32| 2f64.powi(e as i32);
    let conv = s1.false_value;
    let d = ssa.value(conv).defining_op()?;
    let op = ssa.op(d);
    let ok = if let Some(c) = op.get::<llvm::FPToSIOp>() {
        c.arg == x && lo == -two(w - 1) && hi == two(w - 1) && kmin.is_signed_min() && kmax == mlircontext::ApInt::signed_max(w)
    } else if let Some(c) = op.get::<llvm::FPToUIOp>() {
        c.arg == x && lo == 0.0 && hi == two(w) && kmin.is_zero() && kmax.is_all_ones()
    } else {
        false
    };
    ok.then_some(conv)
}

impl<'a> Select<'a> for llvm::SelectOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide::select(e, op, self) {
            return true;
        }
        let r = self;
        if E::SATURATING_FCVT {
            if let Some(conv) = saturating_cast(e.rw().ssa(), r) {
                let Some(v) = e.get(conv) else { return false };
                e.replace(op, &[v]);
                return true;
            }
        }
        if fkind(&r.res).is_some() {
            return fselect(e, op, r);
        }
        let rw = &*e.rw();
        let fused = rw.ssa().value(r.condition).defining_op().filter(|&d| fused_into_select::<E>(rw, d) == Some(op));
        if let Some(d) = fused {
            let Some(c) = e.rw().ssa().op(d).get::<llvm::ICmpOp>() else { return false };
            // 两个值先取好（不改标志），比较紧挨着条件选择
            let (Some(a), Some(b)) = (e.get(r.true_value), e.get(r.false_value)) else { return false };
            let Some((flags, cond)) = icmp(e, &c) else { return false };
            let v = e.select(flags, cond, a, b);
            e.replace(op, &[v]);
            e.rw().erase(d);
            return true;
        }
        let Some(v) = select(e, r) else { return false };
        e.replace(op, &[v]);
        true
    }
}

// ---- 扩展、截断、常量 ----

fn zext<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::ZExtOp) -> Option<ValueId> {
    let from = e.value_width(r.arg)?;
    let to = E::width_of(&r.res)?;
    let a = e.get(r.arg)?;
    // i1 本来就是 0 / 1；更宽的零扩展后在目标位宽的正数范围里（目标总比源宽），符号扩展的约定不破；
    // 零扩展的取数已经是零扩展的
    Some(if from == 1 || from >= to || e.zero_extended(a) { a } else { e.zext(a, from) })
}

/// llvm.zext
impl<'a> Select<'a> for llvm::ZExtOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide::zext(e, op, self) {
            return true;
        }
        let r = self;
        // 只被一次能用 `umull` 的乘法用到：留给乘法直接读源
        let res = e.rw().ssa().op(op).result(0);
        if let [u] = e.rw().ssa().value(res).uses()
            && let user = u.op
            && fused_mul(e.rw(), user).is_none()
            && mul_u32_parts(e, user).is_some_and(|p| p.iter().any(|&(_, z)| z == Some(op)))
        {
            return false;
        }
        let Some(v) = zext(e, r) else { return false };
        e.replace(op, &[v]);
        true
    }
}

fn sext<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::SExtOp) -> Option<ValueId> {
    let from = e.value_width(r.arg)?;
    E::width_of(&r.res)?;
    let a = e.get(r.arg)?;
    Some(if from == 1 { e.neg(a) } else { a })
}

/// llvm.sext：源已符号扩展，不用指令；`i1` 取负（0 / 1 → 0 / -1）
impl<'a> Select<'a> for llvm::SExtOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide::sext(e, op, self) {
            return true;
        }
        let r = self;
        let Some(v) = sext(e, r) else { return false };
        e.replace(op, &[v]);
        true
    }
}

/// 截到 `to` 位：`i1` 取最低位，更窄的整数补符号扩展
fn narrow<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, arg: ValueId, to: u32) -> Option<ValueId> {
    let a = e.get(arg)?;
    Some(match to {
        64.. => a,
        1 => e.and_imm(a, 1),
        w => e.sext(a, w),
    })
}

fn trunc<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::TruncOp) -> Option<ValueId> {
    let to = E::width_of(&r.res)?;
    e.value_width(r.arg)?;
    narrow(e, r.arg, to)
}

/// llvm.trunc
impl<'a> Select<'a> for llvm::TruncOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide::trunc(e, op, self) {
            return true;
        }
        let r = self;
        let rw = &*e.rw();
        // 结果只被只看低位的使用者用到（如紧跟的 zext）：不补符号扩展，直接用源的寄存器
        let to = E::width_of(&r.res);
        let loose = E::LOOSE && to.is_some_and(|w| w > 1 && w < 64) && low_bits_only(rw, op);
        // 源是零扩展的取数时不透传：下游 zext 会以为已零扩展（零扩展的是取数的宽度，不是截断后的宽度）
        let pass = if loose { e.value_width(r.arg).and_then(|_| e.get(r.arg)).filter(|&a| !e.zero_extended(a)) } else { None };
        let v = if pass.is_some() { pass } else { trunc(e, r) };
        let Some(v) = v else { return false };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.ptrtoint：同 trunc（指针 64 位）
impl<'a> Select<'a> for llvm::PtrToIntOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(to) = E::width_of(&r.res) else { return false };
        let Some(v) = narrow(e, r.arg, to) else { return false };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.inttoptr：零扩展到 64 位（同 LLVM）
impl<'a> Select<'a> for llvm::IntToPtrOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let rw = &*e.rw();
        let Some(from) = E::width_of(rw.ssa().value(r.arg).ty()) else { return false };
        let Some(a) = e.get(r.arg) else { return false };
        let v = if from == 1 { a } else { e.zext(a, from) };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.mlir.constant（整数 / 布尔；浮点见各目标的 `float.rs`）
impl<'a> Select<'a> for llvm::ConstantOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide::constant(e, op, self) {
            return true;
        }
        let r = self;
        let rw = &*e.rw();
        if E::width_of(&r.res).is_none() {
            return fconst(e, op, r);
        }
        let res = rw.ssa().op(op).result(0);
        let Some(v) = e.const_int(res) else { return false };
        let x = e.li(v);
        e.replace(op, &[x]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（整数、指针）：0
fn zero<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, ty: &mlircontext::Type<'_>) -> bool {
    if wide::zero(e, op) {
        return true;
    }
    if E::width_of(ty).is_none() {
        return fzero(e, op, ty);
    }
    let v = e.li(0);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::ZeroOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        zero(e, op, &r.res)
    }
}

impl<'a> Select<'a> for llvm::PoisonOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        zero(e, op, &r.res)
    }
}

impl<'a> Select<'a> for llvm::UndefOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        zero(e, op, &r.res)
    }
}

/// 二元整数 op：运算种类与两个操作数
trait BinOp<'a>: mlircontext::Op<'a> {
    const K: Bin;
    fn operands(&self) -> (ValueId, ValueId);
}

/// 二元整数 op 的 [`Select`]
impl<'a, O: BinOp<'a>> Select<'a> for O {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let (lhs, rhs) = self.operands();
        wide::binary(e, op, O::K, lhs, rhs) || binary(e, op, O::K, lhs, rhs)
    }
}

impl<'a> BinOp<'a> for llvm::AddOp {
    const K: Bin = Bin::Add;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::SubOp {
    const K: Bin = Bin::Sub;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::MulOp {
    const K: Bin = Bin::Mul;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::AndOp {
    const K: Bin = Bin::And;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::OrOp {
    const K: Bin = Bin::Or;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::XOrOp {
    const K: Bin = Bin::Xor;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::ShlOp {
    const K: Bin = Bin::Shl;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::LShrOp {
    const K: Bin = Bin::LShr;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::AShrOp {
    const K: Bin = Bin::AShr;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::SDivOp {
    const K: Bin = Bin::SDiv;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::UDivOp {
    const K: Bin = Bin::UDiv;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::SRemOp {
    const K: Bin = Bin::SRem;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

impl<'a> BinOp<'a> for llvm::URemOp {
    const K: Bin = Bin::URem;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
}

/// 登记目标 `T` 的 llvm 整数选指令（静态的类型列表）
pub(crate) fn register<T: IselTarget>(t: &mut RuleTable) {
    t.add(SelectRule::<T, llvm::AddOp>::new()).add(SelectRule::<T, llvm::SubOp>::new()).add(SelectRule::<T, llvm::MulOp>::new());
    t.add(SelectRule::<T, llvm::AndOp>::new()).add(SelectRule::<T, llvm::OrOp>::new()).add(SelectRule::<T, llvm::XOrOp>::new());
    t.add(SelectRule::<T, llvm::ShlOp>::new()).add(SelectRule::<T, llvm::LShrOp>::new()).add(SelectRule::<T, llvm::AShrOp>::new());
    t.add(SelectRule::<T, llvm::SDivOp>::new()).add(SelectRule::<T, llvm::UDivOp>::new());
    t.add(SelectRule::<T, llvm::SRemOp>::new()).add(SelectRule::<T, llvm::URemOp>::new());
    t.add(SelectRule::<T, llvm::ICmpOp>::new()).add(SelectRule::<T, llvm::SelectOp>::new()).add(SelectRule::<T, llvm::ZExtOp>::new());
    t.add(SelectRule::<T, llvm::SExtOp>::new()).add(SelectRule::<T, llvm::TruncOp>::new()).add(SelectRule::<T, llvm::PtrToIntOp>::new());
    t.add(SelectRule::<T, llvm::IntToPtrOp>::new()).add(SelectRule::<T, llvm::ConstantOp>::new());
    t.add(SelectRule::<T, llvm::ZeroOp>::new()).add(SelectRule::<T, llvm::PoisonOp>::new()).add(SelectRule::<T, llvm::UndefOp>::new());
}
