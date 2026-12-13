//! `InstCombine`（`instcombine`）：llvm 方言整数运算的窥孔化简（LLVM InstCombine 的常用子集）。
//!
//! 用规范化的贪心驱动（折叠、改写、删死代码反复到不动点），另在它的规则表里登记下面的规则；`canonicalize` 本身不受影响
//! （上游的 llvm 方言没有这些折叠，fixture 要与 mlir-opt 一致）。只处理不超过 64 位的标量整数：
//! - 常量折叠：二元运算（除以 0、`sdiv` 溢出、移位量越界不折）、`icmp`、`select`、`zext` / `sext` / `trunc`。
//! - 恒等式：`x+0`、`x-0`、`x*1`、`x*0`、`x&0`、`x&-1`、`x|0`、`x|-1`、`x^0`、移位 0、`x/1`、`x%1`；`x-x`、`x^x` 为 0，`x&x`、`x|x` 为 `x`。
//! - 规范形：可交换运算的常量放右边；`x-C` → `x+(-C)`；乘 / 无符号除以 2 的幂 → 移位，无符号取余 2 的幂 → 与；
//!   `(x op C1) op C2` → `x op (C1 op C2)`（加、乘、与、或、异或；左移的移位量相加）。
//! - `icmp`：同一个值比、常量在左（换边换谓词）、`ult x, 0` / `uge x, 0`；`icmp ne/eq (zext i1 b), 0` → `b` / `!b`；
//!   `xor (icmp p a b), true`（`icmp` 只有这一个使用）→ 取反谓词。
//! - `select`：条件为常量、两边相同、`select c, true, false` → `c`、`select c, false, true` → `!c`。
//! - 扩展与截断：`zext (zext x)`、`sext (sext x)` 合成一次；`trunc (zext/sext x)` 按宽度变成 `x` / 扩展 / 截断；`trunc (trunc x)`。
//! - 指针：`ptrtoint (llvm.mlir.zero)` → 0；`gep p[0]` → `p`；`gep (gep p[C1] : i8)[C2] : i8` → `gep p[C1+C2] : i8`；`bitcast` 到同类型、`bitcast (bitcast x)` 回到原类型。
//!
//! - 分支：见 `simplify_cfg`（常量条件、空转块、并入单前驱、统一的块参数等）。
//!
//! 运算的 `nsw` / `nuw` / `exact` 标记在改写出的新 op 上都不带（只会更保守）。

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Str, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{Exec, SsaCfg};

use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// llvm 方言的窥孔化简
pub struct InstCombine {
    driver: Canonicalize,
}

impl Default for InstCombine {
    fn default() -> Self {
        let mut driver = Canonicalize::new();
        register(driver.rules_mut());
        Self { driver }
    }
}

impl InstCombine {
    /// 登记了全部规则
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for InstCombine {
    fn name(&self) -> &str {
        "instcombine"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 标量整数类型的位宽（不超过 64）
pub(super) fn width(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } if (1..=64).contains(width) => Some(*width),
        _ => None,
    }
}

/// 低 `w` 位
pub(super) const fn mask(v: u64, w: u32) -> u64 {
    if w >= 64 { v } else { v & ((1u64 << w) - 1) }
}

/// 低 `w` 位按有符号解释
const fn signed(v: u64, w: u32) -> i64 {
    if w >= 64 { v as i64 } else { ((v << (64 - w)) as i64) >> (64 - w) }
}

/// 值 `v` 若是整数常量（`llvm.mlir.constant`），它的低 `w` 位
pub(super) fn cint(ssa: &SsaCfg<'_>, v: ValueId) -> Option<u64> {
    let w = width(ssa.value(v).ty())?;
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    let raw = match &c.value {
        Attribute::Bool(b) => u64::from(*b),
        Attribute::Int { lit, .. } => {
            let lit = lit.trim();
            match lit {
                "true" => 1,
                "false" => 0,
                _ => super::super::super::conversions::parse_int(lit)? as u64,
            }
        }
        _ => return None,
    };
    Some(mask(raw, w))
}

/// 在 `before` 前建 `w` 位整数常量 `v`
fn konst(rw: &mut Rewriter<'_, '_>, before: OpId, w: u32, v: u64) -> ValueId {
    let ty = Type::int(w);
    let value = if w == 1 {
        Attribute::Bool(v & 1 == 1)
    } else {
        Attribute::Int { lit: Str::from(alloc::format!("{}", signed(mask(v, w), w))), ty: Some(ty.clone()) }
    };
    rw.create_value(&llvm::ConstantOp { value, res: ty, ..Default::default() }, before)
}

/// 用常量 `v` 替换 `op`
fn to_const(rw: &mut Rewriter<'_, '_>, op: OpId, w: u32, v: u64) -> bool {
    let c = konst(rw, op, w, v);
    rw.replace(op, &[c]);
    true
}

/// 用已有的值替换 `op`
fn to_value(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId) -> bool {
    // 走不到的块里可以有用自己结果的 op（`%x = llvm.add %x, 0`）：换成自己不算化简
    if rw.ssa().op(op).results().contains(&v) {
        return false;
    }
    rw.replace(op, &[v]);
    true
}

/// 二元整数运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
    UDiv,
    SDiv,
    URem,
    SRem,
}

impl Bin {
    const fn commutative(self) -> bool {
        matches!(self, Self::Add | Self::Mul | Self::And | Self::Or | Self::Xor)
    }

    /// 可结合（`(x op C1) op C2` 能合常量）
    const fn associative(self) -> bool {
        matches!(self, Self::Add | Self::Mul | Self::And | Self::Or | Self::Xor)
    }

    /// 常量运算；未定义（除以 0、溢出、移位越界）为 `None`
    fn eval(self, a: u64, b: u64, w: u32) -> Option<u64> {
        let (sa, sb) = (signed(a, w), signed(b, w));
        let r = match self {
            Self::Add => a.wrapping_add(b),
            Self::Sub => a.wrapping_sub(b),
            Self::Mul => a.wrapping_mul(b),
            Self::And => a & b,
            Self::Or => a | b,
            Self::Xor => a ^ b,
            Self::Shl if b < u64::from(w) => a << b,
            Self::LShr if b < u64::from(w) => a >> b,
            Self::AShr if b < u64::from(w) => (sa >> b) as u64,
            Self::UDiv if b != 0 => a / b,
            Self::URem if b != 0 => a % b,
            Self::SDiv if sb != 0 && !(sa == signed(1 << (w - 1), w) && sb == -1) => sa.wrapping_div(sb) as u64,
            Self::SRem if sb != 0 && !(sa == signed(1 << (w - 1), w) && sb == -1) => sa.wrapping_rem(sb) as u64,
            _ => return None,
        };
        Some(mask(r, w))
    }
}

/// 二元运算 `k`（`op` 为 `lhs k rhs`，结果类型 `res`）的化简
fn binary(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bin, lhs: ValueId, rhs: ValueId, res: &Type<'_>) -> bool {
    let Some(w) = width(res) else { return false };
    let (ca, cb) = (cint(rw.ssa(), lhs), cint(rw.ssa(), rhs));
    let ones = mask(u64::MAX, w);
    if let (Some(a), Some(b)) = (ca, cb) {
        return match k.eval(a, b, w) {
            Some(v) => to_const(rw, op, w, v),
            None => false,
        };
    }
    // 常量放右边
    if k.commutative() && ca.is_some() {
        rw.set_operand(op, 0, rhs);
        rw.set_operand(op, 1, lhs);
        return true;
    }
    if lhs == rhs {
        match k {
            Bin::Sub | Bin::Xor => return to_const(rw, op, w, 0),
            Bin::And | Bin::Or => return to_value(rw, op, lhs),
            _ => {}
        }
    }
    let Some(c) = cb else { return false };
    match (k, c) {
        (Bin::Add | Bin::Sub | Bin::Or | Bin::Xor | Bin::Shl | Bin::LShr | Bin::AShr, 0) => return to_value(rw, op, lhs),
        (Bin::Mul | Bin::UDiv | Bin::SDiv, 1) => return to_value(rw, op, lhs),
        (Bin::Mul | Bin::And, 0) | (Bin::URem | Bin::SRem, 1) => return to_const(rw, op, w, 0),
        (Bin::And, x) if x == ones => return to_value(rw, op, lhs),
        (Bin::Or, x) if x == ones => return to_const(rw, op, w, ones),
        (Bin::SDiv, x) if x == ones && w > 1 => {
            // x / -1 → 0 - x（`INT_MIN / -1` 本就未定义）
            let z = konst(rw, op, w, 0);
            return rw.replace_with(op, &llvm::SubOp { lhs: z, rhs: lhs, res: res.clone().into_static(), ..Default::default() });
        }
        _ => {}
    }
    let ty = res.clone().into_static();
    // x - C → x + (-C)
    if k == Bin::Sub {
        let n = konst(rw, op, w, mask(c.wrapping_neg(), w));
        return rw.replace_with(op, &llvm::AddOp { lhs, rhs: n, res: ty, ..Default::default() });
    }
    // 2 的幂：乘 → 左移、无符号除 → 逻辑右移、无符号取余 → 与
    if c.is_power_of_two() && w > 1 {
        let s = u64::from(c.trailing_zeros());
        match k {
            Bin::Mul => {
                let n = konst(rw, op, w, s);
                return rw.replace_with(op, &llvm::ShlOp { lhs, rhs: n, res: ty, ..Default::default() });
            }
            Bin::UDiv => {
                let n = konst(rw, op, w, s);
                return rw.replace_with(op, &llvm::LShrOp { lhs, rhs: n, res: ty, ..Default::default() });
            }
            Bin::URem => {
                let n = konst(rw, op, w, c - 1);
                return rw.replace_with(op, &llvm::AndOp { lhs, rhs: n, res: ty, ..Default::default() });
            }
            _ => {}
        }
    }
    // (x op C1) op C2 → x op (C1 op C2)
    if let Some((x, c1)) = inner(rw.ssa(), k, lhs) {
        let merged = if k == Bin::Shl {
            let s = c1 + c;
            if s >= u64::from(w) {
                return false;
            }
            s
        } else if k.associative() {
            match k.eval(c1, c, w) {
                Some(v) => v,
                None => return false,
            }
        } else {
            return false;
        };
        let n = konst(rw, op, w, merged);
        rw.set_operand(op, 0, x);
        rw.set_operand(op, 1, n);
        return true;
    }
    false
}

/// `v` 由同种运算 `k` 与常量算出：（另一个操作数，常量）
fn inner(ssa: &SsaCfg<'_>, k: Bin, v: ValueId) -> Option<(ValueId, u64)> {
    let def = ssa.value(v).defining_op()?;
    let (l, r) = match k {
        Bin::Add => ssa.op(def).get::<llvm::AddOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Mul => ssa.op(def).get::<llvm::MulOp>().map(|o| (o.lhs, o.rhs)),
        Bin::And => ssa.op(def).get::<llvm::AndOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Or => ssa.op(def).get::<llvm::OrOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Xor => ssa.op(def).get::<llvm::XOrOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Shl => ssa.op(def).get::<llvm::ShlOp>().map(|o| (o.lhs, o.rhs)),
        _ => None,
    }?;
    Some((l, cint(ssa, r)?))
}

/// llvm.add
struct Add;

impl<'a> Rule<'a> for Add {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::Add, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.sub
struct Sub;

impl<'a> Rule<'a> for Sub {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // ptrtoint (p + a) - ptrtoint (p + b) → a - b
        if let (Some(x), Some(y), Some(w)) = (rw.ssa().value(r.lhs).defining::<llvm::PtrToIntOp>(), rw.ssa().value(r.rhs).defining::<llvm::PtrToIntOp>(), width(&r.res)) {
            let (ba, oa) = ptr_base_off(rw.ssa(), x.arg);
            let (bb, ob) = ptr_base_off(rw.ssa(), y.arg);
            if ba == bb {
                return to_const(rw, op, w, mask(oa.wrapping_sub(ob) as u64, w));
            }
        }
        binary(rw, op, Bin::Sub, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.mul
struct Mul;

impl<'a> Rule<'a> for Mul {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::Mul, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.and
struct And;

impl<'a> Rule<'a> for And {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::And, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.or
struct Or;

impl<'a> Rule<'a> for Or {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::Or, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.xor：另有 `xor (icmp ..), true` → 取反谓词
struct Xor;

impl<'a> Rule<'a> for Xor {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if width(&r.res) == Some(1) && cint(rw.ssa(), r.rhs) == Some(1) {
            let ssa = rw.ssa();
            if let Some(def) = ssa.value(r.lhs).defining_op()
                && let Some(c) = ssa.op(def).get::<llvm::ICmpOp>()
                && ssa.value(r.lhs).uses().len() == 1
            {
                let flipped = llvm::ICmpOp { predicate: inverse(c.predicate), ..c };
                return rw.replace_with(op, &flipped);
            }
        }
        binary(rw, op, Bin::Xor, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.shl
struct Shl;

impl<'a> Rule<'a> for Shl {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::Shl, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.lshr
struct LShr;

impl<'a> Rule<'a> for LShr {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::LShr, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.ashr
struct AShr;

impl<'a> Rule<'a> for AShr {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::AShr, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.udiv
struct UDiv;

impl<'a> Rule<'a> for UDiv {
    type Root = llvm::UDivOp;

    fn rewrite(&self, r: &llvm::UDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::UDiv, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.sdiv
struct SDiv;

impl<'a> Rule<'a> for SDiv {
    type Root = llvm::SDivOp;

    fn rewrite(&self, r: &llvm::SDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::SDiv, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.urem
struct URem;

impl<'a> Rule<'a> for URem {
    type Root = llvm::URemOp;

    fn rewrite(&self, r: &llvm::URemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::URem, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.srem
struct SRem;

impl<'a> Rule<'a> for SRem {
    type Root = llvm::SRemOp;

    fn rewrite(&self, r: &llvm::SRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, Bin::SRem, r.lhs, r.rhs, &r.res)
    }
}

/// 谓词取反（`!(a p b)`）
const fn inverse(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Eq => ICmpPredicate::Ne,
        ICmpPredicate::Ne => ICmpPredicate::Eq,
        ICmpPredicate::Slt => ICmpPredicate::Sge,
        ICmpPredicate::Sge => ICmpPredicate::Slt,
        ICmpPredicate::Sle => ICmpPredicate::Sgt,
        ICmpPredicate::Sgt => ICmpPredicate::Sle,
        ICmpPredicate::Ult => ICmpPredicate::Uge,
        ICmpPredicate::Uge => ICmpPredicate::Ult,
        ICmpPredicate::Ule => ICmpPredicate::Ugt,
        ICmpPredicate::Ugt => ICmpPredicate::Ule,
    }
}

/// 两边对调后的谓词（`a p b` = `b p' a`）
const fn swapped(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Sgt,
        ICmpPredicate::Sgt => ICmpPredicate::Slt,
        ICmpPredicate::Sle => ICmpPredicate::Sge,
        ICmpPredicate::Sge => ICmpPredicate::Sle,
        ICmpPredicate::Ult => ICmpPredicate::Ugt,
        ICmpPredicate::Ugt => ICmpPredicate::Ult,
        ICmpPredicate::Ule => ICmpPredicate::Uge,
        ICmpPredicate::Uge => ICmpPredicate::Ule,
        p => p,
    }
}

/// 常量比较
pub(super) fn compare(p: ICmpPredicate, a: u64, b: u64, w: u32) -> bool {
    let (sa, sb) = (signed(a, w), signed(b, w));
    match p {
        ICmpPredicate::Eq => a == b,
        ICmpPredicate::Ne => a != b,
        ICmpPredicate::Slt => sa < sb,
        ICmpPredicate::Sle => sa <= sb,
        ICmpPredicate::Sgt => sa > sb,
        ICmpPredicate::Sge => sa >= sb,
        ICmpPredicate::Ult => a < b,
        ICmpPredicate::Ule => a <= b,
        ICmpPredicate::Ugt => a > b,
        ICmpPredicate::Uge => a >= b,
    }
}

/// llvm.icmp
struct ICmp;

impl<'a> Rule<'a> for ICmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if width(&r.res) != Some(1) {
            return false;
        }
        // 同一基址、常量偏移的两个指针判等
        if matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne) && width(rw.ssa().value(r.lhs).ty()).is_none() {
            let (ba, oa) = ptr_base_off(rw.ssa(), r.lhs);
            let (bb, ob) = ptr_base_off(rw.ssa(), r.rhs);
            if ba == bb && (ba != r.lhs || bb != r.rhs) {
                return to_const(rw, op, 1, u64::from((oa == ob) == (r.predicate == ICmpPredicate::Eq)));
            }
        }
        let Some(w) = width(rw.ssa().value(r.lhs).ty()) else { return false };
        let (ca, cb) = (cint(rw.ssa(), r.lhs), cint(rw.ssa(), r.rhs));
        if let (Some(a), Some(b)) = (ca, cb) {
            return to_const(rw, op, 1, u64::from(compare(r.predicate, a, b, w)));
        }
        if r.lhs == r.rhs {
            let t = matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Sle | ICmpPredicate::Sge | ICmpPredicate::Ule | ICmpPredicate::Uge);
            return to_const(rw, op, 1, u64::from(t));
        }
        if ca.is_some() {
            let new = llvm::ICmpOp { lhs: r.rhs, rhs: r.lhs, predicate: swapped(r.predicate), ..r.clone() };
            return rw.update(op, &new);
        }
        match (r.predicate, cb) {
            (ICmpPredicate::Ult, Some(0)) => return to_const(rw, op, 1, 0),
            (ICmpPredicate::Uge, Some(0)) => return to_const(rw, op, 1, 1),
            (ICmpPredicate::Ne | ICmpPredicate::Eq, Some(0)) => {
                // icmp ne (zext i1 b), 0 → b；eq → !b
                if let Some(z) = rw.ssa().value(r.lhs).defining::<llvm::ZExtOp>()
                    && width(rw.ssa().value(z.arg).ty()) == Some(1)
                {
                    if r.predicate == ICmpPredicate::Ne {
                        return to_value(rw, op, z.arg);
                    }
                    let t = konst(rw, op, 1, 1);
                    return rw.replace_with(op, &llvm::XOrOp { lhs: z.arg, rhs: t, res: Type::int(1), ..Default::default() });
                }
            }
            _ => {}
        }
        false
    }
}

/// llvm.select
struct Select;

impl<'a> Rule<'a> for Select {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if let Some(c) = cint(rw.ssa(), r.condition)
            && width(rw.ssa().value(r.condition).ty()) == Some(1)
        {
            return to_value(rw, op, if c == 1 { r.true_value } else { r.false_value });
        }
        if r.true_value == r.false_value {
            return to_value(rw, op, r.true_value);
        }
        if width(&r.res) == Some(1) && width(rw.ssa().value(r.condition).ty()) == Some(1) {
            match (cint(rw.ssa(), r.true_value), cint(rw.ssa(), r.false_value)) {
                (Some(1), Some(0)) => return to_value(rw, op, r.condition),
                (Some(0), Some(1)) => {
                    let t = konst(rw, op, 1, 1);
                    return rw.replace_with(op, &llvm::XOrOp { lhs: r.condition, rhs: t, res: Type::int(1), ..Default::default() });
                }
                _ => {}
            }
        }
        false
    }
}

/// 扩展 / 截断的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cast {
    ZExt,
    SExt,
    Trunc,
}

/// `v` 是扩展 / 截断：（种类，源）
fn cast_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<(Cast, ValueId)> {
    let def = ssa.value(v).defining_op()?;
    if let Some(z) = ssa.op(def).get::<llvm::ZExtOp>() {
        return Some((Cast::ZExt, z.arg));
    }
    if let Some(s) = ssa.op(def).get::<llvm::SExtOp>() {
        return Some((Cast::SExt, s.arg));
    }
    ssa.op(def).get::<llvm::TruncOp>().map(|t| (Cast::Trunc, t.arg))
}

/// 从 `x` 按种类 `k` 变到类型 `res`（宽度相同就是 `x`）
fn cast_to(rw: &mut Rewriter<'_, '_>, op: OpId, k: Cast, x: ValueId, res: &Type<'static>) -> bool {
    let (Some(from), Some(to)) = (width(rw.ssa().value(x).ty()), width(res)) else { return false };
    if from == to {
        return to_value(rw, op, x);
    }
    let res = res.clone();
    match k {
        Cast::Trunc if from > to => rw.replace_with(op, &llvm::TruncOp { arg: x, res, ..Default::default() }),
        Cast::ZExt if from < to => rw.replace_with(op, &llvm::ZExtOp { arg: x, res, ..Default::default() }),
        Cast::SExt if from < to => rw.replace_with(op, &llvm::SExtOp { arg: x, res, ..Default::default() }),
        _ => false,
    }
}

/// 扩展 / 截断 `k`（`arg` → `res`）的化简
fn cast(rw: &mut Rewriter<'_, '_>, op: OpId, k: Cast, arg: ValueId, res: &Type<'static>) -> bool {
    let (Some(from), Some(to)) = (width(rw.ssa().value(arg).ty()), width(res)) else { return false };
    if let Some(c) = cint(rw.ssa(), arg) {
        let v = match k {
            Cast::ZExt | Cast::Trunc => c,
            Cast::SExt => signed(c, from) as u64,
        };
        return to_const(rw, op, to, mask(v, to));
    }
    let Some((inner, x)) = cast_of(rw.ssa(), arg) else { return false };
    match (k, inner) {
        (Cast::ZExt, Cast::ZExt) => cast_to(rw, op, Cast::ZExt, x, res),
        (Cast::SExt, Cast::SExt) => cast_to(rw, op, Cast::SExt, x, res),
        (Cast::Trunc, Cast::Trunc) => cast_to(rw, op, Cast::Trunc, x, res),
        (Cast::Trunc, Cast::ZExt | Cast::SExt) => {
            let Some(xw) = width(rw.ssa().value(x).ty()) else { return false };
            if xw > to { cast_to(rw, op, Cast::Trunc, x, res) } else { cast_to(rw, op, inner, x, res) }
        }
        _ => false,
    }
}

/// llvm.zext
struct ZExt;

impl<'a> Rule<'a> for ZExt {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        cast(rw, op, Cast::ZExt, r.arg, &r.res)
    }
}

/// llvm.sext
struct SExt;

impl<'a> Rule<'a> for SExt {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        cast(rw, op, Cast::SExt, r.arg, &r.res)
    }
}

/// llvm.trunc
struct Trunc;

impl<'a> Rule<'a> for Trunc {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        cast(rw, op, Cast::Trunc, r.arg, &r.res)
    }
}

/// `raw_constant_indices` 里表示"这一位用动态下标"的值
const DYNAMIC: i64 = i32::MIN as i64;

/// `getelementptr` 的全部下标都是常量时的下标
fn gep_indices(ssa: &SsaCfg<'_>, g: &llvm::GEPOp) -> Option<Vec<i64>> {
    let Attribute::DenseArray { values, .. } = &g.raw_constant_indices else { return None };
    let mut dynamic = g.dynamic_indices.iter();
    values
        .iter()
        .map(|v| {
            let k = super::super::super::conversions::parse_int(v)?;
            if k == DYNAMIC { cint(ssa, *dynamic.next()?).map(|c| signed(c, width(ssa.value(g.dynamic_indices[0]).ty()).unwrap_or(64))) } else { Some(k) }
        })
        .collect()
}

/// 下标全是常量的 `getelementptr` 的字节偏移；布局与指针宽度有关（类型里有指针）时为 `None`
fn const_gep_bytes(ssa: &SsaCfg<'_>, g: &llvm::GEPOp) -> Option<i64> {
    let a = super::sroa::gep_offset(ssa, g, 32)?;
    (super::sroa::gep_offset(ssa, g, 64)? == a).then_some(a)
}

/// 指针 `p` 拆成基址 + 常量字节偏移（越过按字节、常量下标的 `getelementptr`）
fn ptr_base_off(ssa: &SsaCfg<'_>, mut p: ValueId) -> (ValueId, i64) {
    let mut off: i64 = 0;
    while let Some(g) = ssa.value(p).defining::<llvm::GEPOp>() {
        let byte = matches!(&g.elem_type, Attribute::Type(t) if width(t) == Some(8));
        if !byte || !g.dynamic_indices.is_empty() {
            break;
        }
        let Some(idx) = gep_indices(ssa, &g) else { break };
        let [k] = idx[..] else { break };
        let Some(sum) = off.checked_add(k) else { break };
        off = sum;
        p = g.base;
    }
    (p, off)
}

/// llvm.getelementptr
struct Gep;

impl<'a> Rule<'a> for Gep {
    type Root = llvm::GEPOp;

    fn rewrite(&self, r: &llvm::GEPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let byte = matches!(&r.elem_type, Attribute::Type(t) if width(t) == Some(8));
        // 下标全是常量（动态下标是常量也算）：换成按字节的 `getelementptr i8 p[off]`（布局与指针宽度无关时）
        let byte_const = byte && r.dynamic_indices.is_empty() && gep_indices(rw.ssa(), r).is_some_and(|i| i.len() == 1);
        if !byte_const {
            if let Some(off) = const_gep_bytes(rw.ssa(), r) {
                if off == 0 {
                    return to_value(rw, op, r.base);
                }
                if i32::try_from(off).is_ok_and(|o| i64::from(o) != DYNAMIC) {
                    let new = llvm::GEPOp {
                        base: r.base,
                        dynamic_indices: Vec::new(),
                        raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from(alloc::format!("{off}"))].into_boxed_slice() },
                        elem_type: Attribute::Type(Type::int(8)),
                        ..r.clone()
                    };
                    return rw.replace_with(op, &new);
                }
            }
        }
        if !r.dynamic_indices.is_empty() {
            return false;
        }
        let Some(idx) = gep_indices(rw.ssa(), r) else { return false };
        if idx.iter().all(|&k| k == 0) {
            return to_value(rw, op, r.base);
        }
        if !byte || idx.len() != 1 {
            return false;
        }
        let Some(def) = rw.ssa().value(r.base).defining_op() else { return false };
        let Some(g) = rw.ssa().op(def).get::<llvm::GEPOp>() else { return false };
        let inner_byte = matches!(&g.elem_type, Attribute::Type(t) if width(t) == Some(8));
        if !inner_byte || !g.dynamic_indices.is_empty() {
            return false;
        }
        let Some(inner) = gep_indices(rw.ssa(), &g) else { return false };
        let [k] = inner[..] else { return false };
        let Some(sum) = k.checked_add(idx[0]).filter(|s| i32::try_from(*s).is_ok_and(|s| i64::from(s) != DYNAMIC)) else { return false };
        let new = llvm::GEPOp {
            base: g.base,
            raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from(alloc::format!("{sum}"))].into_boxed_slice() },
            no_wrap_flags: None,
            ..r.clone()
        };
        rw.update(op, &new)
    }
}

/// llvm.bitcast：到同类型、或转回原类型
struct Bitcast;

impl<'a> Rule<'a> for Bitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if *rw.ssa().value(r.arg).ty() == r.res {
            return to_value(rw, op, r.arg);
        }
        if let Some(b) = rw.ssa().value(r.arg).defining::<llvm::BitcastOp>()
            && *rw.ssa().value(b.arg).ty() == r.res
        {
            return to_value(rw, op, b.arg);
        }
        false
    }
}

/// llvm.ptrtoint：空指针是 0
struct PtrToInt;

impl<'a> Rule<'a> for PtrToInt {
    type Root = llvm::PtrToIntOp;

    fn rewrite(&self, r: &llvm::PtrToIntOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width(&r.res) else { return false };
        if rw.ssa().value(r.arg).defining::<llvm::ZeroOp>().is_none() {
            return false;
        }
        to_const(rw, op, w, 0)
    }
}

/// 上游 `matchFunnelShift` 的常量情形：`or (shl x, c), (lshr x, w - c)` → `llvm.intr.fshl(x, x, c)`（循环移位；
/// 两边可以交换，`0 < c < w`）
struct FunnelShift;

impl<'a> Rule<'a> for FunnelShift {
    type Root = llvm::OrOp;

    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width(&r.res) else { return false };
        let ssa = rw.ssa();
        let shl = |v: ValueId| ssa.value(v).defining::<llvm::ShlOp>().and_then(|s| Some((s.lhs, cint(ssa, s.rhs)?)));
        let lshr = |v: ValueId| ssa.value(v).defining::<llvm::LShrOp>().and_then(|s| Some((s.lhs, cint(ssa, s.rhs)?)));
        let pair = |a: ValueId, b: ValueId| -> Option<(ValueId, u64)> {
            let (x, c) = shl(a)?;
            let (y, d) = lshr(b)?;
            (x == y && c > 0 && c < u64::from(w) && c + d == u64::from(w)).then_some((x, c))
        };
        let Some((x, c)) = pair(r.lhs, r.rhs).or_else(|| pair(r.rhs, r.lhs)) else { return false };
        let res = r.res.clone();
        let amount = konst(rw, op, w, c);
        rw.replace_with(op, &llvm::FshlOp { a: x, b: x, c: amount, res, ..Default::default() })
    }
}

/// 登记全部规则
fn register(t: &mut RuleTable) {
    t.add(Add).add(Sub).add(Mul).add(And).add(Or).add(Xor).add(Shl).add(LShr).add(AShr).add(UDiv).add(SDiv).add(URem).add(SRem);
    t.add(ICmp).add(Select).add(ZExt).add(SExt).add(Trunc).add(Gep).add(Bitcast).add(PtrToInt).add(FunnelShift);
    super::simplify_cfg::register(t);
    super::memory::register(t);
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use crate::{InstCombine, PassCx, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 常量下标的 getelementptr 换成按字节的；同一基址的指针判等、ptrtoint 相减算出常量；类型里有指针的不动
    #[test]
    fn pointer_folds() {
        let src = r#"llvm.func @f(%p: !llvm.ptr) -> i64 {
  %c2 = llvm.mlir.constant(2 : i64) : i64
  %q = llvm.getelementptr %p[%c2] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<8 x i8>
  %e = llvm.icmp "eq" %p, %q : !llvm.ptr
  %a = llvm.ptrtoint %q : !llvm.ptr to i64
  %b = llvm.ptrtoint %p : !llvm.ptr to i64
  %d = llvm.sub %a, %b : i64
  %z = llvm.zext %e : i1 to i64
  %s = llvm.add %d, %z : i64
  %r = llvm.getelementptr %p[1] : (!llvm.ptr) -> !llvm.ptr, !llvm.ptr
  %v = llvm.load %r : !llvm.ptr -> i64
  %t = llvm.add %s, %v : i64
  llvm.return %t : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: !llvm.ptr) -> i64 {
  %0 = llvm.mlir.constant(16 : i64) : i64
  %1 = llvm.getelementptr %arg0[1] : (!llvm.ptr) -> !llvm.ptr, !llvm.ptr
  %2 = llvm.load %1 : !llvm.ptr -> i64
  %3 = llvm.add %2, %0 : i64
  llvm.return %3 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }
}
