//! 128 位向量的选指令规则（SSE2，x86-64 的基线）。不是 pass。
//!
//! - 值的约定：`vector<16xi8>` / `<8xi16>` / `<4xi32>` / `<2xi64>` / `<4xf32>` / `<2xf64>` 放一个 xmm（`!x86.xmm`）。
//!   `i1` 向量（比较的结果）在寄存器里每道展开成全 0 / 全 1，道宽 = 128 / 道数（`vector<4xi1>` 是 4 道 32 位），
//!   正好是比较的操作数的道宽，可直接作 `select` 的掩码；内存里的 `i1` 向量是按位压紧的，不做存取（见 `mem.rs`）。
//! - 整数：加减 `padd*` / `psub*`，按位 `pand` / `por` / `pxor`；乘 `i16` `pmullw`，`i32` / `i64` 用 `pmuludq` 拼（同 LLVM 的 SSE2 展开），
//!   `i8` 不做。移位：常量的均匀移位量用 `psll*` / `psrl*` / `psra*` 立即数形式，别的逐道移（[`shift_lanes`]）；`i64` 算术右移与 `i8` 不做。
//! - 比较：`pcmpeq*` / `pcmpgt*`；`ne`、`sge`、`sle` 取反（与全 1 异或），`slt` / `sle` 对调两个操作数；无符号先翻转符号位再按有符号比。
//!   `i64` 只做 `eq` / `ne`（两半的 `pcmpeqd` 相与）。浮点 `cmpps` / `cmppd`，谓词同 LLVM（`one` / `ueq` 两次比较）。
//! - 浮点：`addps` / `addpd` 等，取负与符号位异或；`i32` ⇄ `f32` 的转换 `cvtdq2ps` / `cvttps2dq`。
//! - `select`：`(t & m) | (f & ~m)`；条件是标量 `i1` 时先铺满。掩码 `sext` 到同道宽不用指令，`zext` 逻辑右移道宽 - 1。
//! - `smax` / `smin` / `umax` / `umin`（`i64` 不做）：比较后合并。
//! - `llvm.intr.fmuladd`（向量与标量）：先乘后加（SSE2 没有 FMA）。
//! - `i1` 向量 `bitcast` 成同位数的整数（movemask）：`pmovmskb` / `movmskps` / `movmskpd`（见 [`mask_bits`]）。
//! - 常量：按两个 64 位的半装（`mov` + `movq` + `punpcklqdq`），全 0 只装一次。
//! - 取一道（常量下标）：`pshufd` 挪到第 0 道再 `movd` / `movq`；`i16` / `i8` 用 `pextrw`。整数高位不定义（按值的约定），`i1` 取最低位。
//! - 放一道（常量下标）：`i16` / `i8` 用 `pinsrw`，其余铺满后按常量掩码合并。
//! - `shufflevector`：32 / 64 位道两个源各 `pshufd` 一次再按掩码合并；16 / 8 位道逐道取出放入；标量铺满（`insertelement` 第 0 道再全 0 掩码）直接 [`splat`]。
//!
//! - 归约 `llvm.intr.vector.reduce.{add,mul,and,or,xor,smax,smin,umax,umin}`：两两折半后取第 0 道（`i8` 乘、`i64` 最值不做）。
//! - 短向量（不到 128 位，放 xmm 低位；SPEC 12.20）：读写 `movsd` / `movss`（16 位经通用寄存器）；`zext` / `sext` 逐级 `punpckl*`
//!   （与 0 或符号掩码交错），`trunc` 逐级 `pand` + `packuswb` / 移位 + `packssdw` / `pshufd`。
//!   取整向量连续的一段成短向量的 `shufflevector`：低段不用指令，别处 `pshufd`（[`VSubvector`]）。
//!
//! 动态下标的取 / 放、可伸缩向量、宽于 128 位的向量都不做（规则不匹配，最后报"没能转换"）。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::Const;
use mlirformat::dialects::llvm::{self, FCmpPredicate, ICmpPredicate};
use mlirformat::dialects::x86::{self, Gpr, Size};

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use super::emit::{Class, Emit, VV, XV, is_mask};
use crate::{Rewriter, Rule, RuleTable};

/// 32 位虚拟通用寄存器（`movd` / `pextrw` 的结果）
const XD: Gpr = Gpr { size: Size::D, num: None };

/// 向量类型的（道宽, 浮点道）；不是 128 位向量为 `None`
fn lanes(t: Ty) -> Option<(u32, bool)> {
    match Class::of(t)? {
        Class::V { lane, float, bits: 128 } => Some((lane, float)),
        _ => None,
    }
}

/// 道数
const fn count(lane: u32) -> u32 {
    128 / lane
}

/// 每道 `lane` 位的各道值（低位在前）拼成 128 位
fn pack(lane: u32, vals: &[u128]) -> u128 {
    let m = if lane == 128 { u128::MAX } else { (1u128 << lane) - 1 };
    vals.iter().enumerate().fold(0, |acc, (i, &v)| acc | ((v & m) << (lane * i as u32)))
}

/// 各道都是 `v` 的 128 位
fn splat_bits(lane: u32, v: u128) -> u128 {
    pack(lane, &alloc::vec![v; count(lane) as usize])
}

/// 128 位常量装进 xmm
fn const128(e: &mut Emit<'_, '_, '_>, bits: u128) -> ValueId {
    let lo = e.li(bits as u64 as i64);
    let lo = e.v(&x86::MovqRg { src1: lo, dst: VV, ..Default::default() });
    let hi = (bits >> 64) as u64;
    if hi == 0 {
        return lo;
    }
    let hi = if hi == bits as u64 { lo } else {
        let h = e.li(hi as i64);
        e.v(&x86::MovqRg { src1: h, dst: VV, ..Default::default() })
    };
    e.v(&x86::PunpcklqdqRr { src1: lo, src2: hi, dst: VV, ..Default::default() })
}

/// `v`（已转换）是 [`const128`] 装出的常量时的 128 位值（`movq xmm, r` 接 `mov r, imm`，或两个这样的 `punpcklqdq`）
fn const_bits(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<u128> {
    let ssa = e.rw.ssa();
    let half = |x: ValueId| -> Option<u64> {
        let q = ssa.value(x).defining::<x86::MovqRg>()?;
        let m = ssa.value(q.src1).defining::<x86::MovRi>()?;
        m.old.is_none().then_some(m.imm as u64)
    };
    if let Some(p) = ssa.value(v).defining::<x86::PunpcklqdqRr>() {
        return Some(u128::from(half(p.src1)?) | (u128::from(half(p.src2)?) << 64));
    }
    half(v).map(u128::from)
}

/// 全 1
fn ones(e: &mut Emit<'_, '_, '_>, any: ValueId) -> ValueId {
    e.v(&x86::PcmpeqdRr { src1: any, src2: any, dst: VV, ..Default::default() })
}

/// 按位取反
fn not(e: &mut Emit<'_, '_, '_>, a: ValueId) -> ValueId {
    let m = ones(e, a);
    e.v(&x86::PxorRr { src1: a, src2: m, dst: VV, ..Default::default() })
}

/// `(t & m) | (f & ~m)`
fn blend(e: &mut Emit<'_, '_, '_>, m: ValueId, t: ValueId, f: ValueId) -> ValueId {
    let a = e.v(&x86::PandRr { src1: t, src2: m, dst: VV, ..Default::default() });
    let b = e.v(&x86::PandnRr { src1: m, src2: f, dst: VV, ..Default::default() });
    e.v(&x86::PorRr { src1: a, src2: b, dst: VV, ..Default::default() })
}

/// `pshufd`，各道取 `sel[i]`（0..4）
fn pshufd(e: &mut Emit<'_, '_, '_>, a: ValueId, sel: [u32; 4]) -> ValueId {
    if sel == [0, 1, 2, 3] {
        return a;
    }
    let imm = sel.iter().enumerate().fold(0i64, |acc, (i, &s)| acc | (i64::from(s & 3) << (2 * i)));
    e.v(&x86::PshufdRri { src1: a, imm, dst: VV, ..Default::default() })
}

/// 标量（按值的约定放在通用寄存器或 xmm 里）铺满各道
fn splat(e: &mut Emit<'_, '_, '_>, x: ValueId, lane: u32, float: bool) -> ValueId {
    match (lane, float) {
        (32, true) => pshufd(e, x, [0; 4]),
        (64, true) => e.v(&x86::PunpcklqdqRr { src1: x, src2: x, dst: VV, ..Default::default() }),
        (64, false) => {
            let t = e.v(&x86::MovqRg { src1: x, dst: VV, ..Default::default() });
            e.v(&x86::PunpcklqdqRr { src1: t, src2: t, dst: VV, ..Default::default() })
        }
        _ => {
            let mut t = e.v(&x86::MovdRg { src1: x, dst: VV, ..Default::default() });
            if lane == 8 {
                t = e.v(&x86::PunpcklbwRr { src1: t, src2: t, dst: VV, ..Default::default() });
            }
            if lane <= 16 {
                t = e.v(&x86::PshuflwRri { src1: t, imm: 0, dst: VV, ..Default::default() });
            }
            pshufd(e, t, [0; 4])
        }
    }
}

/// 第 `i` 道取出成标量（按值的约定：整数在通用寄存器里、高位不定义，`i1` 为 0 / 1，浮点在 xmm 的第 0 道）
fn extract(e: &mut Emit<'_, '_, '_>, v: ValueId, lane: u32, float: bool, mask: bool, i: u32) -> ValueId {
    let x = match (lane, float) {
        (32, true) => return pshufd(e, v, [i, 1, 2, 3]),
        (64, true) => return if i == 0 { v } else { pshufd(e, v, [2, 3, 2, 3]) },
        (64, false) => {
            let t = if i == 0 { v } else { pshufd(e, v, [2, 3, 2, 3]) };
            e.v(&x86::MovqGr { src1: t, dst: XV, ..Default::default() })
        }
        (32, false) => {
            let t = pshufd(e, v, [i, 1, 2, 3]);
            e.v(&x86::MovdGr { src1: t, dst: XD, ..Default::default() })
        }
        (16, _) => e.v(&x86::PextrwGri { src1: v, imm: i64::from(i), dst: XD, ..Default::default() }),
        _ => {
            let mut w = e.v(&x86::PextrwGri { src1: v, imm: i64::from(i / 2), dst: XD, ..Default::default() });
            if i % 2 == 1 {
                w = e.lshr(w, 8);
            }
            w
        }
    };
    if mask { e.and_imm(x, 1) } else { x }
}

/// 第 `i` 道换成标量 `s`（约定同 [`extract`]；`i1` 是 0 / 1）
fn insert(e: &mut Emit<'_, '_, '_>, v: ValueId, s: ValueId, lane: u32, float: bool, mask: bool, i: u32) -> ValueId {
    let s = if mask { e.neg(s) } else { s };
    match lane {
        16 => e.v(&x86::PinsrwRgi { src1: v, src2: s, imm: i64::from(i), dst: VV, ..Default::default() }),
        8 => {
            let w = e.v(&x86::PextrwGri { src1: v, imm: i64::from(i / 2), dst: XD, ..Default::default() });
            let b = e.and_imm(s, 0xff);
            let w = if i % 2 == 0 {
                let k = e.and_imm(w, 0xff00);
                e.or(k, b)
            } else {
                let k = e.and_imm(w, 0xff);
                let b = e.shl(b, 8);
                e.or(k, b)
            };
            e.v(&x86::PinsrwRgi { src1: v, src2: w, imm: i64::from(i / 2), dst: VV, ..Default::default() })
        }
        // 64 位道：标量放进 xmm 的低 64 位（整数 `movq xmm, r`，浮点本来就在），第 0 道 `movsd v, x` 换低半、第 1 道
        // `punpcklqdq v, x` 拼高半（同 LLVM SSE2 的 movsd / unpcklpd）；原来铺满再按掩码 pand / pandn / por 合并，7 条
        // （kern::ops::add64 每个外层迭代的 [acc, 0]）
        64 if !mask => {
            let x = if float { s } else { e.v(&x86::MovqRg { src1: s, dst: VV, ..Default::default() }) };
            if i == 0 {
                e.v(&x86::MovsdRr { src1: v, src2: x, dst: VV, ..Default::default() })
            } else {
                e.v(&x86::PunpcklqdqRr { src1: v, src2: x, dst: VV, ..Default::default() })
            }
        }
        _ => {
            let sp = splat(e, s, lane, float);
            let mut sel = alloc::vec![0u128; count(lane) as usize];
            sel[i as usize] = u128::MAX;
            let m = const128(e, pack(lane, &sel));
            blend(e, m, sp, v)
        }
    }
}

/// 常量 `v` 的各道（按道宽截断的位）；不是常量为 `None`
fn const_lanes(e: &Emit<'_, '_, '_>, v: ValueId, lane: u32) -> Option<Vec<u128>> {
    let c = e.rw.ssa().value(v).defining::<llvm::ConstantOp>()?;
    let k = Const::try_from(&c.value).ok()?;
    (0..count(lane) as usize)
        .map(|i| {
            let s = k.at(i);
            s.int().map(|x| x.bits()).or_else(|| s.float().map(|f| u128::from(f.bits)))
        })
        .collect()
}

/// 均匀的常量移位量：整向量常量，或标量常量的铺满（`shufflevector(insertelement(_, c, 0), 全 0)`，循环向量化这样铺）
fn const_shift(e: &Emit<'_, '_, '_>, v: ValueId, lane: u32) -> Option<i64> {
    let s = match const_lanes(e, v, lane) {
        Some(ls) => {
            let s = *ls.first()?;
            ls.iter().all(|&x| x == s).then_some(s)?
        }
        None => splat_scalar(e, v).and_then(|x| e.const_int(x)).map(|k| k as u128)?,
    };
    (s < u128::from(lane)).then_some(s as i64)
}

/// `v` 是标量 `x` 铺满各道（`shufflevector(insertelement(_, x, 0), _, 全 0)`）时的 `x`
fn splat_scalar(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<ValueId> {
    let ssa = e.rw.ssa();
    let sh = ssa.value(v).defining::<llvm::ShuffleVectorOp>()?;
    if !shuffle_mask(&sh.mask)?.iter().all(|m| *m == Some(0)) {
        return None;
    }
    let ins = ssa.value(sh.v1).defining::<llvm::InsertElementOp>()?;
    (e.const_int(ins.position) == Some(0)).then_some(ins.value)
}

/// 整数二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IBin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
}

fn ibinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: IBin, lhs: ValueId, rhs: ValueId, res: Ty) -> bool {
    let Some((lane, false)) = lanes(res) else { return false };
    if k == IBin::Mul && lane == 8 {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let (Some(src1), Some(src2)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = ivec(&mut e, k, lane, src1, src2);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 道宽 `lane` 的整数二元运算（两个源已在 xmm 里；`i8` 乘不在此）
fn ivec(e: &mut Emit<'_, '_, '_>, k: IBin, lane: u32, src1: ValueId, src2: ValueId) -> ValueId {
    let dst = VV;
    match (k, lane) {
        (IBin::Add, 8) => e.v(&x86::PaddbRr { src1, src2, dst, ..Default::default() }),
        (IBin::Add, 16) => e.v(&x86::PaddwRr { src1, src2, dst, ..Default::default() }),
        (IBin::Add, 32) => e.v(&x86::PadddRr { src1, src2, dst, ..Default::default() }),
        (IBin::Add, _) => e.v(&x86::PaddqRr { src1, src2, dst, ..Default::default() }),
        (IBin::Sub, 8) => e.v(&x86::PsubbRr { src1, src2, dst, ..Default::default() }),
        (IBin::Sub, 16) => e.v(&x86::PsubwRr { src1, src2, dst, ..Default::default() }),
        (IBin::Sub, 32) => e.v(&x86::PsubdRr { src1, src2, dst, ..Default::default() }),
        (IBin::Sub, _) => e.v(&x86::PsubqRr { src1, src2, dst, ..Default::default() }),
        (IBin::And, _) => e.v(&x86::PandRr { src1, src2, dst, ..Default::default() }),
        (IBin::Or, _) => e.v(&x86::PorRr { src1, src2, dst, ..Default::default() }),
        (IBin::Xor, _) => e.v(&x86::PxorRr { src1, src2, dst, ..Default::default() }),
        (IBin::Mul, 16) => e.v(&x86::PmullwRr { src1, src2, dst, ..Default::default() }),
        (IBin::Mul, 32) => {
            // 第 0、2 道与第 1、3 道各乘一次（64 位积取低半），再交错拼回
            let even = e.v(&x86::PmuludqRr { src1, src2, dst, ..Default::default() });
            let a = pshufd(e, src1, [1, 1, 3, 3]);
            let b = pshufd(e, src2, [1, 1, 3, 3]);
            let odd = e.v(&x86::PmuludqRr { src1: a, src2: b, dst, ..Default::default() });
            let even = pshufd(e, even, [0, 2, 0, 0]);
            let odd = pshufd(e, odd, [0, 2, 0, 0]);
            e.v(&x86::PunpckldqRr { src1: even, src2: odd, dst, ..Default::default() })
        }
        (IBin::Mul, _) => {
            // lo(a)·lo(b) + ((hi(a)·lo(b) + lo(a)·hi(b)) << 32)
            let ll = e.v(&x86::PmuludqRr { src1, src2, dst, ..Default::default() });
            let ah = e.v(&x86::PsrlqRi { src1, imm: 32, dst, ..Default::default() });
            let hl = e.v(&x86::PmuludqRr { src1: ah, src2, dst, ..Default::default() });
            let bh = e.v(&x86::PsrlqRi { src1: src2, imm: 32, dst, ..Default::default() });
            let lh = e.v(&x86::PmuludqRr { src1, src2: bh, dst, ..Default::default() });
            let cross = e.v(&x86::PaddqRr { src1: hl, src2: lh, dst, ..Default::default() });
            let cross = e.v(&x86::PsllqRi { src1: cross, imm: 32, dst, ..Default::default() });
            e.v(&x86::PaddqRr { src1: ll, src2: cross, dst, ..Default::default() })
        }
    }
}

/// 整数二元运算的规则：根是 llvm op `T`
struct VInt<T> {
    k: IBin,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VInt<T> {
    const fn new(k: IBin) -> Self {
        Self { k, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VInt<llvm::AddOp> {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VInt<llvm::SubOp> {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VInt<llvm::MulOp> {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VInt<llvm::AndOp> {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VInt<llvm::OrOp> {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VInt<llvm::XOrOp> {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

/// 移位
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shift {
    Shl,
    LShr,
    AShr,
}

/// 各道按自己的移位量移（SSE2 没有这种指令）：逐道取到通用寄存器里移，再拼回。取出的道已零扩展，算术右移先符号扩展
fn shift_lanes(e: &mut Emit<'_, '_, '_>, k: Shift, lane: u32, a: ValueId, s: ValueId) -> ValueId {
    let n = count(lane);
    let mut xs = Vec::with_capacity(n as usize);
    for i in 0..n {
        let x = extract(e, a, lane, false, false, i);
        let c = extract(e, s, lane, false, false, i);
        xs.push(match k {
            Shift::Shl => e.shl_var(x, c),
            Shift::LShr => e.lshr_var(x, c),
            Shift::AShr => {
                let x = e.sext(x, lane);
                e.ashr_var(x, c)
            }
        });
    }
    if lane == 16 {
        let v = e.v(&x86::MovdRg { src1: xs[0], dst: VV, ..Default::default() });
        return (1..n).fold(v, |v, i| insert(e, v, xs[i as usize], lane, false, false, i));
    }
    let mut vs: Vec<ValueId> = xs
        .into_iter()
        .map(|x| if lane == 64 { e.v(&x86::MovqRg { src1: x, dst: VV, ..Default::default() }) } else { e.v(&x86::MovdRg { src1: x, dst: VV, ..Default::default() }) })
        .collect();
    if lane == 32 {
        vs = vs.chunks(2).map(|p| e.v(&x86::PunpckldqRr { src1: p[0], src2: p[1], dst: VV, ..Default::default() })).collect();
    }
    e.v(&x86::PunpcklqdqRr { src1: vs[0], src2: vs[1], dst: VV, ..Default::default() })
}

fn shift(rw: &mut Rewriter<'_, '_>, op: OpId, k: Shift, lhs: ValueId, rhs: ValueId, res: Ty) -> bool {
    let Some((lane, false)) = lanes(res) else { return false };
    if lane == 8 || (k == Shift::AShr && lane == 64) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(src1) = e.get(lhs) else { return false };
    let Some(imm) = const_shift(&e, rhs, lane) else {
        let Some(s) = e.get(rhs) else { return false };
        let v = shift_lanes(&mut e, k, lane, src1, s);
        Cast::replace(e.rw, op, &[v]);
        return true;
    };
    let dst = VV;
    let v = match (k, lane) {
        (Shift::Shl, 16) => e.v(&x86::PsllwRi { src1, imm, dst, ..Default::default() }),
        (Shift::Shl, 32) => e.v(&x86::PslldRi { src1, imm, dst, ..Default::default() }),
        (Shift::Shl, _) => e.v(&x86::PsllqRi { src1, imm, dst, ..Default::default() }),
        (Shift::LShr, 16) => e.v(&x86::PsrlwRi { src1, imm, dst, ..Default::default() }),
        (Shift::LShr, 32) => e.v(&x86::PsrldRi { src1, imm, dst, ..Default::default() }),
        (Shift::LShr, _) => e.v(&x86::PsrlqRi { src1, imm, dst, ..Default::default() }),
        (Shift::AShr, 16) => e.v(&x86::PsrawRi { src1, imm, dst, ..Default::default() }),
        (Shift::AShr, _) => e.v(&x86::PsradRi { src1, imm, dst, ..Default::default() }),
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 移位的规则：根是 llvm op `T`
struct VShift<T> {
    k: Shift,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VShift<T> {
    const fn new(k: Shift) -> Self {
        Self { k, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VShift<llvm::ShlOp> {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        shift(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VShift<llvm::LShrOp> {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        shift(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VShift<llvm::AShrOp> {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        shift(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

/// 浮点二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FBin {
    Add,
    Sub,
    Mul,
    Div,
}

fn fbinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: Ty) -> bool {
    let Some((lane, true)) = lanes(res) else { return false };
    let mut e = Emit::new(rw, op);
    let (Some(src1), Some(src2)) = (e.get(lhs), e.get(rhs)) else { return false };
    let dst = VV;
    let v = match (k, lane) {
        (FBin::Add, 32) => e.v(&x86::AddpsRr { src1, src2, dst, ..Default::default() }),
        (FBin::Add, _) => e.v(&x86::AddpdRr { src1, src2, dst, ..Default::default() }),
        (FBin::Sub, 32) => e.v(&x86::SubpsRr { src1, src2, dst, ..Default::default() }),
        (FBin::Sub, _) => e.v(&x86::SubpdRr { src1, src2, dst, ..Default::default() }),
        (FBin::Mul, 32) => e.v(&x86::MulpsRr { src1, src2, dst, ..Default::default() }),
        (FBin::Mul, _) => e.v(&x86::MulpdRr { src1, src2, dst, ..Default::default() }),
        (FBin::Div, 32) => e.v(&x86::DivpsRr { src1, src2, dst, ..Default::default() }),
        (FBin::Div, _) => e.v(&x86::DivpdRr { src1, src2, dst, ..Default::default() }),
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 浮点二元运算的规则：根是 llvm op `T`
struct VFloat<T> {
    k: FBin,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VFloat<T> {
    const fn new(k: FBin) -> Self {
        Self { k, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FAddOp> {
    type Root = llvm::FAddOp;

    fn rewrite(&self, r: &llvm::FAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FSubOp> {
    type Root = llvm::FSubOp;

    fn rewrite(&self, r: &llvm::FSubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FMulOp> {
    type Root = llvm::FMulOp;

    fn rewrite(&self, r: &llvm::FMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FDivOp> {
    type Root = llvm::FDivOp;

    fn rewrite(&self, r: &llvm::FDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res)
    }
}

/// llvm.fneg：与符号位异或
struct VFNeg;

impl<'a> Rule<'a> for VFNeg {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, true)) = lanes(rw.ssa().cfg().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.operand) else { return false };
        let m = const128(&mut e, splat_bits(lane, 1u128 << (lane - 1)));
        let v = e.v(&x86::XorpsRr { src1: a, src2: m, dst: VV, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.icmp（向量）
struct VICmp;

impl<'a> Rule<'a> for VICmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, false)) = lanes(rw.ssa().value(r.lhs).ty()) else { return false };
        use ICmpPredicate as P;
        if lane == 64 && !matches!(r.predicate, P::Eq | P::Ne) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let (Some(mut a), Some(mut b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let dst = VV;
        let eq = |e: &mut Emit<'_, '_, '_>, src1: ValueId, src2: ValueId| match lane {
            8 => e.v(&x86::PcmpeqbRr { src1, src2, dst, ..Default::default() }),
            16 => e.v(&x86::PcmpeqwRr { src1, src2, dst, ..Default::default() }),
            32 => e.v(&x86::PcmpeqdRr { src1, src2, dst, ..Default::default() }),
            _ => {
                let d = e.v(&x86::PcmpeqdRr { src1, src2, dst, ..Default::default() });
                let s = pshufd(e, d, [1, 0, 3, 2]);
                e.v(&x86::PandRr { src1: d, src2: s, dst, ..Default::default() })
            }
        };
        let gt = |e: &mut Emit<'_, '_, '_>, src1: ValueId, src2: ValueId| gt_mask(e, lane, false, src1, src2);
        if matches!(r.predicate, P::Ugt | P::Uge | P::Ult | P::Ule) {
            let s = const128(&mut e, splat_bits(lane, 1u128 << (lane - 1)));
            a = e.v(&x86::PxorRr { src1: a, src2: s, dst, ..Default::default() });
            b = e.v(&x86::PxorRr { src1: b, src2: s, dst, ..Default::default() });
        }
        let v = match r.predicate {
            P::Eq => eq(&mut e, a, b),
            P::Ne => {
                let x = eq(&mut e, a, b);
                not(&mut e, x)
            }
            P::Sgt | P::Ugt => gt(&mut e, a, b),
            P::Slt | P::Ult => gt(&mut e, b, a),
            P::Sge | P::Uge => {
                let x = gt(&mut e, b, a);
                not(&mut e, x)
            }
            P::Sle | P::Ule => {
                let x = gt(&mut e, a, b);
                not(&mut e, x)
            }
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 整数 `a > b` 的掩码（`unsigned` 时先翻转符号位）；`i64` 不做
fn gt_mask(e: &mut Emit<'_, '_, '_>, lane: u32, unsigned: bool, a: ValueId, b: ValueId) -> ValueId {
    let (mut a, mut b) = (a, b);
    if unsigned {
        let s = const128(e, splat_bits(lane, 1u128 << (lane - 1)));
        a = e.v(&x86::PxorRr { src1: a, src2: s, dst: VV, ..Default::default() });
        b = e.v(&x86::PxorRr { src1: b, src2: s, dst: VV, ..Default::default() });
    }
    match lane {
        8 => e.v(&x86::PcmpgtbRr { src1: a, src2: b, dst: VV, ..Default::default() }),
        16 => e.v(&x86::PcmpgtwRr { src1: a, src2: b, dst: VV, ..Default::default() }),
        _ => e.v(&x86::PcmpgtdRr { src1: a, src2: b, dst: VV, ..Default::default() }),
    }
}

/// `llvm.intr.smax` / `smin` / `umax` / `umin`（向量）：比较后合并
struct VMinMax<T> {
    unsigned: bool,
    max: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VMinMax<T> {
    const fn new(unsigned: bool, max: bool) -> Self {
        Self { unsigned, max, _t: core::marker::PhantomData }
    }
}

fn min_max(rw: &mut Rewriter<'_, '_>, op: OpId, unsigned: bool, max: bool, a: ValueId, b: ValueId, res: Ty) -> bool {
    let Some((lane, false)) = lanes(res) else { return false };
    if lane == 64 || is_mask(res) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    let v = minmax_vec(&mut e, unsigned, max, lane, x, y);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 道宽 `lane`（不是 64）的最大 / 最小：比较后合并
fn minmax_vec(e: &mut Emit<'_, '_, '_>, unsigned: bool, max: bool, lane: u32, x: ValueId, y: ValueId) -> ValueId {
    let m = gt_mask(e, lane, unsigned, x, y);
    if max { blend(e, m, x, y) } else { blend(e, m, y, x) }
}

impl<'a> Rule<'a> for VMinMax<llvm::SMaxOp> {
    type Root = llvm::SMaxOp;

    fn rewrite(&self, r: &llvm::SMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res)
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::SMinOp> {
    type Root = llvm::SMinOp;

    fn rewrite(&self, r: &llvm::SMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res)
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::UMaxOp> {
    type Root = llvm::UMaxOp;

    fn rewrite(&self, r: &llvm::UMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res)
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::UMinOp> {
    type Root = llvm::UMinOp;

    fn rewrite(&self, r: &llvm::UMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res)
    }
}

/// `cmpps` / `cmppd` 的谓词：（imm, 是否对调两个操作数）；要两次比较的（`one`、`ueq`）与 `false` / `true` 为 `None`
fn cmpp_imm(p: FCmpPredicate) -> Option<(i64, bool)> {
    use FCmpPredicate as P;
    Some(match p {
        P::Oeq => (0, false),
        P::Olt => (1, false),
        P::Ole => (2, false),
        P::Ogt => (1, true),
        P::Oge => (2, true),
        P::Uno => (3, false),
        P::Une => (4, false),
        P::Uge => (5, false),
        P::Ugt => (6, false),
        P::Ule => (5, true),
        P::Ult => (6, true),
        P::Ord => (7, false),
        _ => return None,
    })
}

/// llvm.fcmp（向量）
struct VFCmp;

impl<'a> Rule<'a> for VFCmp {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, true)) = lanes(rw.ssa().value(r.lhs).ty()) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let cmp = |e: &mut Emit<'_, '_, '_>, imm: i64, swap: bool| {
            let (src1, src2) = if swap { (b, a) } else { (a, b) };
            if lane == 32 {
                e.v(&x86::CmppsRri { src1, src2, imm, dst: VV, ..Default::default() })
            } else {
                e.v(&x86::CmppdRri { src1, src2, imm, dst: VV, ..Default::default() })
            }
        };
        use FCmpPredicate as P;
        let v = match r.predicate {
            P::False => const128(&mut e, 0),
            P::True => {
                let z = const128(&mut e, 0);
                ones(&mut e, z)
            }
            P::One => {
                let o = cmp(&mut e, 7, false);
                let n = cmp(&mut e, 4, false);
                e.v(&x86::PandRr { src1: o, src2: n, dst: VV, ..Default::default() })
            }
            P::Ueq => {
                let u = cmp(&mut e, 3, false);
                let q = cmp(&mut e, 0, false);
                e.v(&x86::PorRr { src1: u, src2: q, dst: VV, ..Default::default() })
            }
            p => {
                let Some((imm, swap)) = cmpp_imm(p) else { return false };
                cmp(&mut e, imm, swap)
            }
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.select（向量）
struct VSelect;

impl<'a> Rule<'a> for VSelect {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if lanes(rw.ssa().cfg().interners().legacy_type(r.res)).is_none() {
            return false;
        }
        let scalar = !is_mask(rw.ssa().value(r.condition).ty());
        let mut e = Emit::new(rw, op);
        let (Some(c), Some(t), Some(f)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let m = if scalar {
            let n = e.neg(c);
            splat(&mut e, n, 32, false)
        } else {
            c
        };
        let v = blend(&mut e, m, t, f);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.bitcast：128 位向量之间不用指令
struct VBitcast;

/// `i1` 向量（`arg`，每道全 0 / 全 1）→ 同位数的整数，第 i 位是第 i 道（同 LLVM 的 movmsk）：16 道 `pmovmskb`，8 道先
/// `packsswb` 成字节（结果低 8 位，高位是重复的一份，窄整数高位本来就不定义），4 道 `movmskps`，2 道 `movmskpd`。
/// 掩码来自 `icmp slt x, 0` 时直接取 `x` 各道的符号位，不先比较（`packsswb` 饱和不改符号）
fn mask_bits(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, w: u32) -> bool {
    let Some((lane, _)) = lanes(rw.ssa().value(arg).ty()) else { return false };
    if count(lane) != w {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let zero = |e: &Emit<'_, '_, '_>, v: ValueId| {
        e.rw.ssa().value(v).defining::<llvm::ZeroOp>().is_some() || const_lanes(e, v, lane).is_some_and(|l| l.iter().all(|&x| x == 0))
    };
    let src = match e.rw.ssa().value(arg).defining::<llvm::ICmpOp>() {
        Some(c) if c.predicate == ICmpPredicate::Slt && zero(&e, c.rhs) => c.lhs,
        _ => arg,
    };
    let Some(x) = e.get(src) else { return false };
    let m = match lane {
        8 => e.v(&x86::PmovmskbGr { src1: x, dst: XD, ..Default::default() }),
        16 => {
            let b = e.v(&x86::PacksswbRr { src1: x, src2: x, dst: VV, ..Default::default() });
            e.v(&x86::PmovmskbGr { src1: b, dst: XD, ..Default::default() })
        }
        32 => e.v(&x86::MovmskpsRr { src1: x, dst: XD, ..Default::default() }),
        64 => e.v(&x86::MovmskpdRr { src1: x, dst: XD, ..Default::default() }),
        _ => return false,
    };
    Cast::replace(e.rw, op, &[m]);
    true
}

impl<'a> Rule<'a> for VBitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(r.arg);
        if is_mask(ty)
            && let TypeData::Integer { width, .. } = *rw.ssa().cfg().interners().legacy_type(r.res)
        {
            return mask_bits(rw, op, r.arg, width);
        }
        // i128 ↔ 128 位向量：i128 是两个通用寄存器（低、高）。进：两个 `movq xmm, r` 再 `punpcklqdq` 拼；出：`movq r, xmm` 取低半、
        // `pshufd [2, 3, 2, 3]` 后再 `movq` 取高半（同 LLVM SSE2 的 i128 bitcast；sha2 sha512 x86 compress 内联后的常量表读）
        let res_ty = rw.ssa().cfg().interners().legacy_type(r.res);
        let into_vec = super::emit::is_wide(ty) && lanes(res_ty).is_some() && !is_mask(res_ty);
        let from_vec = super::emit::is_wide(res_ty) && lanes(ty).is_some() && !is_mask(ty);
        if into_vec || from_vec {
            let mut e = Emit::new(rw, op);
            if into_vec {
                let Some(ps) = e.parts(r.arg) else { return false };
                let [lo, hi] = ps[..] else { return false };
                let lo = e.v(&x86::MovqRg { src1: lo, dst: VV, ..Default::default() });
                let hi = e.v(&x86::MovqRg { src1: hi, dst: VV, ..Default::default() });
                let v = e.v(&x86::PunpcklqdqRr { src1: lo, src2: hi, dst: VV, ..Default::default() });
                Cast::replace(e.rw, op, &[v]);
            } else {
                let Some(v) = e.get(r.arg) else { return false };
                let lo = e.v(&x86::MovqGr { src1: v, dst: XV, ..Default::default() });
                let t = pshufd(&mut e, v, [2, 3, 2, 3]);
                let hi = e.v(&x86::MovqGr { src1: t, dst: XV, ..Default::default() });
                Cast::replace_many(e.rw, op, &[lo, hi]);
            }
            return true;
        }
        if lanes(ty).is_none() || lanes(rw.ssa().cfg().interners().legacy_type(r.res)).is_none() || is_mask(ty) || is_mask(rw.ssa().cfg().interners().legacy_type(r.res)) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        Cast::replace(e.rw, op, &[a]);
        true
    }
}

/// 整数向量 → 浮点向量（道数相同）：先加宽到 32 位（短向量逐级 punpckl，见 [`widen`]）再 `cvtdq2ps`（4 × f32）/
/// `cvtdq2pd`（2 × f64，读低 2 道）。SSE2 没有 32 / 64 位无符号与 64 位整数的转换：不转（vector_op 答否）
fn int_to_fp(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: Ty) -> bool {
    let (Some((l, n)), Some((fl, true))) = (int_lanes(rw.ssa().value(arg).ty()), lanes(res)) else { return false };
    if n != count(fl) || !matches!(l, 8 | 16 | 32) || (l == 32 && !signed) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(x) = e.get(arg) else { return false };
    let x = if l < 32 {
        let Some(x) = widen(&mut e, x, l, 32, signed) else { return false };
        x
    } else {
        x
    };
    let v = if fl == 32 { e.v(&x86::Cvtdq2psRr { src1: x, dst: VV, ..Default::default() }) } else { e.v(&x86::Cvtdq2pdRr { src1: x, dst: VV, ..Default::default() }) };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 浮点向量 → 整数向量（道数相同，向零舍入）：`cvttps2dq`（4 × f32）/ `cvttpd2dq`（2 × f64，写低 2 道）得 32 位，
/// 更窄的再截（见 [`narrow`]；无符号的值在 i32 的正数范围里，有符号转换也对）。32 位无符号、64 位整数不转
fn fp_to_int(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: Ty) -> bool {
    let (Some((fl, true)), Some((l, n))) = (lanes(rw.ssa().value(arg).ty()), int_lanes(res)) else { return false };
    if n != count(fl) || !matches!(l, 8 | 16 | 32) || (l == 32 && !signed) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let x = if fl == 32 { e.v(&x86::Cvttps2dqRr { src1: a, dst: VV, ..Default::default() }) } else { e.v(&x86::Cvttpd2dqRr { src1: a, dst: VV, ..Default::default() }) };
    let v = if l < 32 {
        let Some(v) = narrow(&mut e, x, 32, l) else { return false };
        v
    } else {
        x
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.sitofp / uitofp（向量）
struct VIToFP<T> {
    signed: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VIToFP<T> {
    const fn new(signed: bool) -> Self {
        Self { signed, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VIToFP<llvm::SIToFPOp> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        int_to_fp(rw, op, self.signed, r.arg, &res)
    }
}

impl<'a> Rule<'a> for VIToFP<llvm::UIToFPOp> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        int_to_fp(rw, op, self.signed, r.arg, &res)
    }
}

/// llvm.fptosi / fptoui（向量）
struct VFPToI<T> {
    signed: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VFPToI<T> {
    const fn new(signed: bool) -> Self {
        Self { signed, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VFPToI<llvm::FPToSIOp> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        fp_to_int(rw, op, self.signed, r.arg, &res)
    }
}

impl<'a> Rule<'a> for VFPToI<llvm::FPToUIOp> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        fp_to_int(rw, op, self.signed, r.arg, &res)
    }
}

/// llvm.sext / zext：`i1` 向量 → 同道数的整数向量（道宽相同：掩码就是符号扩展；零扩展再逻辑右移）
struct VExtMask<T> {
    zero: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VExtMask<T> {
    const fn new(zero: bool) -> Self {
        Self { zero, _t: core::marker::PhantomData }
    }
}

fn ext_mask(rw: &mut Rewriter<'_, '_>, op: OpId, zero: bool, arg: ValueId, res: Ty) -> bool {
    let from = rw.ssa().value(arg).ty().clone();
    let Some((lane, false)) = lanes(res) else { return false };
    if !is_mask(&from) || lanes(&from) != Some((lane, false)) || (zero && lane == 8) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(m) = e.get(arg) else { return false };
    let imm = i64::from(lane - 1);
    let v = match (zero, lane) {
        (false, _) => m,
        (true, 16) => e.v(&x86::PsrlwRi { src1: m, imm, dst: VV, ..Default::default() }),
        (true, 32) => e.v(&x86::PsrldRi { src1: m, imm, dst: VV, ..Default::default() }),
        (true, _) => e.v(&x86::PsrlqRi { src1: m, imm, dst: VV, ..Default::default() }),
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

impl<'a> Rule<'a> for VExtMask<llvm::SExtOp> {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ext_mask(rw, op, self.zero, r.arg, &res)
    }
}

impl<'a> Rule<'a> for VExtMask<llvm::ZExtOp> {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ext_mask(rw, op, self.zero, r.arg, &res)
    }
}

/// llvm.intr.fmuladd：可不融合（同 LLVM 在没有 FMA 时）：先乘后加；标量 `f32` / `f64` 也在这里
struct FMulAdd;

impl<'a> Rule<'a> for FMulAdd {
    type Root = llvm::FMulAddOp;

    fn rewrite(&self, r: &llvm::FMulAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(rw.ssa().cfg().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(a), Some(b), Some(k)) = (e.get(r.a), e.get(r.b), e.get(r.c)) else { return false };
        let dst = VV;
        let v = match c {
            Class::F32 => {
                let m = e.v(&x86::MulssRr { src1: a, src2: b, dst, ..Default::default() });
                e.v(&x86::AddssRr { src1: m, src2: k, dst, ..Default::default() })
            }
            Class::F64 => {
                let m = e.v(&x86::MulsdRr { src1: a, src2: b, dst, ..Default::default() });
                e.v(&x86::AddsdRr { src1: m, src2: k, dst, ..Default::default() })
            }
            Class::V { lane: 32, float: true, bits: 128 } => {
                let m = e.v(&x86::MulpsRr { src1: a, src2: b, dst, ..Default::default() });
                e.v(&x86::AddpsRr { src1: m, src2: k, dst, ..Default::default() })
            }
            Class::V { lane: 64, float: true, bits: 128 } => {
                let m = e.v(&x86::MulpdRr { src1: a, src2: b, dst, ..Default::default() });
                e.v(&x86::AddpdRr { src1: m, src2: k, dst, ..Default::default() })
            }
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.mlir.constant（向量）
struct VConstant;

impl<'a> Rule<'a> for VConstant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, _)) = lanes(rw.ssa().cfg().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::new(rw, op);
        let res = e.rw.ssa().op(op).result(0);
        let Some(mut ls) = const_lanes(&e, res, lane) else { return false };
        // `i1` 向量：每道 0 / 1 展开成全 0 / 全 1
        if is_mask(e.rw.ssa().cfg().interners().legacy_type(r.res)) {
            ls.iter_mut().for_each(|x| *x = if *x & 1 == 1 { u128::MAX } else { 0 });
        }
        let v = const128(&mut e, pack(lane, &ls));
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（向量）：全 0
struct VZero<T>(core::marker::PhantomData<fn() -> T>);

impl<T> VZero<T> {
    const fn new() -> Self {
        Self(core::marker::PhantomData)
    }
}

fn vzero(rw: &mut Rewriter<'_, '_>, op: OpId, ty: Ty) -> bool {
    if lanes(ty).is_none() {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let v = const128(&mut e, 0);
    Cast::replace(e.rw, op, &[v]);
    true
}

impl<'a> Rule<'a> for VZero<llvm::ZeroOp> {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, r: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h3 = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        vzero(rw, op, &h3)
    }
}

impl<'a> Rule<'a> for VZero<llvm::PoisonOp> {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, r: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        vzero(rw, op, &h2)
    }
}

impl<'a> Rule<'a> for VZero<llvm::UndefOp> {
    type Root = llvm::UndefOp;

    fn rewrite(&self, r: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        vzero(rw, op, &h1)
    }
}

/// llvm.extractelement（常量下标）
struct VExtract;

impl<'a> Rule<'a> for VExtract {
    type Root = llvm::ExtractElementOp;

    fn rewrite(&self, r: &llvm::ExtractElementOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(r.vector);
        let Some((lane, float)) = lanes(ty) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(i) = e.const_int(r.position).and_then(|i| u32::try_from(i).ok()).filter(|&i| i < count(lane)) else { return false };
        let Some(v) = e.get(r.vector) else { return false };
        let x = extract(&mut e, v, lane, float, is_mask(ty), i);
        Cast::replace(e.rw, op, &[x]);
        true
    }
}

/// llvm.insertelement（常量下标）
struct VInsert;

impl<'a> Rule<'a> for VInsert {
    type Root = llvm::InsertElementOp;

    fn rewrite(&self, r: &llvm::InsertElementOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, float)) = lanes(rw.ssa().cfg().interners().legacy_type(r.res)) else { return false };
        let mask = is_mask(rw.ssa().cfg().interners().legacy_type(r.res));
        let mut e = Emit::new(rw, op);
        let Some(i) = e.const_int(r.position).and_then(|i| u32::try_from(i).ok()).filter(|&i| i < count(lane)) else { return false };
        // 常量道插进常量向量（poison / undef / zero，或已装成常量的向量）：直接装合成的 128 位常量，不逐道铺满再按掩码合并
        // （sha256 每轮的 [K0, K1, K2, K3] 原来每道 `mov; movd; pshufd; movabs 掩码; pand / pandn / por`，掩码还溢出）
        if !float && !mask && let Some(k) = e.const_int(r.value) {
            let base = {
                let ssa = e.rw.ssa();
                // 底向量可能已经转换过：认一层包着它的 unrealized_conversion_cast（sha256 第一道插进的 poison 就是这样，
                // 1731a5cf6 只认 llvm 层的 poison，cur33 没触发）
                let mut v = r.vector;
                if let Some(c) = ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
                    && let [x] = c.inputs[..]
                {
                    v = x;
                }
                let val = ssa.value(v);
                (val.defining::<llvm::PoisonOp>().is_some() || val.defining::<llvm::UndefOp>().is_some() || val.defining::<llvm::ZeroOp>().is_some()).then_some(0u128)
            };
            let base = match base {
                Some(b) => Some(b),
                None => e.get(r.vector).and_then(|v| const_bits(&e, v)),
            };
            // 底向量不是常量：往后看单用户的 insertelement 链，整条链把所有道都覆盖成常量时，这一条直接装链末的常量（后面各条
            // 覆盖成同样的值，语义不变；它们随后看到常量底也折掉）。sha256 每轮的 [K0..K3] 链底是上一轮的值
            let base = base.or_else(|| {
                let ssa = e.rw.ssa();
                let n = count(lane) as usize;
                let m = if lane == 128 { u128::MAX } else { (1u128 << lane) - 1 };
                let mut lanes: Vec<Option<u128>> = alloc::vec![None; n];
                lanes[i as usize] = Some((k as u128) & m);
                let mut cur = ssa.op(op).result(0);
                loop {
                    let uses = ssa.value(cur).uses();
                    let [u] = uses else { break };
                    let Some(next) = ssa.op(u.op).get::<llvm::InsertElementOp>() else { break };
                    if next.vector != cur {
                        break;
                    }
                    let (Some(j), Some(kj)) = (e.const_int(next.position).and_then(|j| usize::try_from(j).ok()).filter(|&j| j < n), e.const_int(next.value)) else { break };
                    lanes[j] = Some((kj as u128) & m);
                    cur = ssa.op(u.op).result(0);
                }
                lanes.iter().all(Option::is_some).then(|| pack(lane, &lanes.iter().map(|x| x.unwrap_or(0)).collect::<Vec<_>>()))
            });
            if let Some(b) = base {
                let m = if lane == 128 { u128::MAX } else { (1u128 << lane) - 1 };
                let sh = lane * i;
                let bits = (b & !(m << sh)) | (((k as u128) & m) << sh);
                let x = const128(&mut e, bits);
                Cast::replace(e.rw, op, &[x]);
                return true;
            }
        }
        let (Some(v), Some(s)) = (e.get(r.vector), e.get(r.value)) else { return false };
        let x = insert(&mut e, v, s, lane, float, mask, i);
        Cast::replace(e.rw, op, &[x]);
        true
    }
}

/// `shufflevector` 的掩码（`-1` 为不定，取 `None`）
fn shuffle_mask(a: Attr) -> Option<Vec<Option<u32>>> {
    let AttrData::DenseArray { values, .. } = a else { return None };
    Some(values.iter().map(|&k| u32::try_from(k).ok()).collect())
}

/// llvm.shufflevector（两个源与结果是同一种 128 位向量）
struct VShuffle;

impl<'a> Rule<'a> for VShuffle {
    type Root = llvm::ShuffleVectorOp;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ssa().value(r.v1).ty().clone();
        let Some((lane, float)) = lanes(rw.ssa().cfg().interners().legacy_type(r.res)) else { return false };
        if lanes(&src) != Some((lane, float)) || is_mask(&src) != is_mask(rw.ssa().cfg().interners().legacy_type(r.res)) {
            return false;
        }
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        let n = count(lane);
        if mask.len() != n as usize || mask.iter().flatten().any(|&k| k >= 2 * n) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        // 标量铺满各道（`insertelement` 放到与它同一轮、在它之后转换，见 `mod.rs` 的 `round`，这里还看得到）
        if !is_mask(&src)
            && let Some(x) = splat_scalar(&e, e.rw.ssa().op(op).result(0))
            && let Some(x) = e.get(x)
        {
            let v = splat(&mut e, x, lane, float);
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let (Some(a), Some(b)) = (e.get(r.v1), e.get(r.v2)) else { return false };
        let v = if lane >= 32 {
            // 换成 32 位道：64 位道 k 是 32 位道 2k、2k + 1
            let per = lane / 32;
            let m32: Vec<Option<u32>> = mask.iter().flat_map(|&k| (0..per).map(move |j| k.map(|k| k * per + j))).collect();
            let pick = |src: u32| -> [u32; 4] { core::array::from_fn(|i| m32[i].filter(|&k| k / 4 == src).map_or(i as u32, |k| k % 4)) };
            let from_a = m32.iter().all(|k| k.is_none_or(|k| k < 4));
            let from_b = m32.iter().all(|k| k.is_none_or(|k| k >= 4));
            if from_a {
                pshufd(&mut e, a, pick(0))
            } else if from_b {
                pshufd(&mut e, b, pick(1))
            } else {
                let pa = pshufd(&mut e, a, pick(0));
                let pb = pshufd(&mut e, b, pick(1));
                let sel: Vec<u128> = m32.iter().map(|k| if k.is_none_or(|k| k < 4) { u128::from(u32::MAX) } else { 0 }).collect();
                let m = const128(&mut e, pack(32, &sel));
                blend(&mut e, m, pa, pb)
            }
        } else {
            // 16 / 8 位道：从第一个源起，逐道换掉不在原位的
            let mut v = a;
            for (i, &k) in mask.iter().enumerate() {
                let Some(k) = k else { continue };
                if k == i as u32 {
                    continue;
                }
                let (s, j) = if k < n { (a, k) } else { (b, k - n) };
                let x = extract(&mut e, s, lane, false, false, j);
                v = insert(&mut e, v, x, lane, false, false, i as u32);
            }
            v
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 短向量的（道宽, 道数）：xmm 低位、不到 128 位的整数向量（SPEC 12.20）；其余为 `None`
fn short_lanes(t: Ty) -> Option<(u32, u32)> {
    match Class::of(t)? {
        Class::V { lane, float: false, bits } if bits < 128 && !is_mask(t) => Some((lane, bits / lane)),
        _ => None,
    }
}

/// 向量的（道宽, 道数）：整向量或短向量（整数、非掩码）
fn int_lanes(t: Ty) -> Option<(u32, u32)> {
    match lanes(t) {
        Some((lane, false)) if !is_mask(t) => Some((lane, count(lane))),
        Some(_) => None,
        None => short_lanes(t),
    }
}

/// 取连续的一段道成短向量（道宽不变；循环向量化加宽前先取低半 / 高半）：从第 0 道起的就是原值（短向量放 xmm 低位、高位
/// 不定），从别处起的 `pshufd` 挪到低位。起点不在 32 位边界、或跨两个源的不做
struct VSubvector;

impl<'a> Rule<'a> for VSubvector {
    type Root = llvm::ShuffleVectorOp;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some((lane, n)), Some((to, m))) = (int_lanes(rw.ssa().value(r.v1).ty()), short_lanes(rw.ssa().cfg().interners().legacy_type(r.res))) else { return false };
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        // 第 i 道取自第 k 道：起点 k - i 处处相同（不定的道不管）
        let Some(first) = mask.iter().zip(0u32..).find_map(|(k, i)| (*k)?.checked_sub(i)) else { return false };
        if lane != to || mask.len() != m as usize || mask.iter().zip(0u32..).any(|(k, i)| k.is_some_and(|k| k != first + i)) {
            return false;
        }
        let (src, at) = if first + m <= n {
            (r.v1, first)
        } else if first >= n && first + m <= 2 * n {
            (r.v2, first - n)
        } else {
            return false;
        };
        if at * lane % 32 != 0 {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(src) else { return false };
        let d = at * lane / 32;
        let v = if d == 0 { x } else { pshufd(&mut e, x, core::array::from_fn(|i| (d + i as u32).min(3))) };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 低半各道与 `b` 的对应道交错（`punpckl*`，道宽 `lane`）：`b` 为 0 即零扩展、为符号掩码即符号扩展
fn unpack_lo(e: &mut Emit<'_, '_, '_>, lane: u32, a: ValueId, b: ValueId) -> Option<ValueId> {
    Some(match lane {
        8 => e.v(&x86::PunpcklbwRr { src1: a, src2: b, dst: VV, ..Default::default() }),
        16 => e.v(&x86::PunpcklwdRr { src1: a, src2: b, dst: VV, ..Default::default() }),
        32 => e.v(&x86::PunpckldqRr { src1: a, src2: b, dst: VV, ..Default::default() }),
        _ => return None,
    })
}

/// 各道从 `from` 位逐级加宽到 `to` 位（同 LLVM 的 SSE2 展开）：零扩展与 0 交错；符号扩展与 `pcmpgt(0, x)` 的符号掩码交错
fn widen(e: &mut Emit<'_, '_, '_>, v: ValueId, from: u32, to: u32, signed: bool) -> Option<ValueId> {
    // 零向量不用 `pxor v, v`：pxor 是两地址、绑定 v，v 之后还要用就得先 `movaps` 拷一份再清零（kern::ops::bounds 每级加宽一对）；
    // const128(0) 不读 v，`mov r, 0` 可重做
    let zero = const128(e, 0);
    let (mut x, mut l) = (v, from);
    while l < to {
        let hi = if signed {
            match l {
                8 => e.v(&x86::PcmpgtbRr { src1: zero, src2: x, dst: VV, ..Default::default() }),
                16 => e.v(&x86::PcmpgtwRr { src1: zero, src2: x, dst: VV, ..Default::default() }),
                32 => e.v(&x86::PcmpgtdRr { src1: zero, src2: x, dst: VV, ..Default::default() }),
                _ => return None,
            }
        } else {
            zero
        };
        x = unpack_lo(e, l, x, hi)?;
        l *= 2;
    }
    Some(x)
}

/// 各道从 `from` 位逐级截到 `to` 位、放进低位（同 LLVM 的 SSE2 展开）：16 → 8 `pand` 0xff 后 `packuswb`；
/// 32 → 16 `pslld` / `psrad` 16 符号扩展低半后 `packssdw`；64 → 32 `pshufd` 取偶数个 32 位
fn narrow(e: &mut Emit<'_, '_, '_>, v: ValueId, from: u32, to: u32) -> Option<ValueId> {
    let (mut x, mut l) = (v, from);
    while l > to {
        x = match l {
            16 => {
                let m = const128(e, splat_bits(16, 0xff));
                let t = e.v(&x86::PandRr { src1: x, src2: m, dst: VV, ..Default::default() });
                e.v(&x86::PackuswbRr { src1: t, src2: t, dst: VV, ..Default::default() })
            }
            32 => {
                let t = e.v(&x86::PslldRi { src1: x, imm: 16, dst: VV, ..Default::default() });
                let t = e.v(&x86::PsradRi { src1: t, imm: 16, dst: VV, ..Default::default() });
                e.v(&x86::PackssdwRr { src1: t, src2: t, dst: VV, ..Default::default() })
            }
            64 => pshufd(e, x, [0, 2, 2, 3]),
            _ => return None,
        };
        l /= 2;
    }
    Some(x)
}

/// `zext` / `sext`（道数不变、道加宽，源是短向量）
fn ext_short(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: Ty) -> bool {
    let from = rw.ty_of(arg);
    let (Some((l, n)), Some((r, m))) = (short_lanes(from), int_lanes(res)) else { return false };
    if n != m || r <= l {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(x) = e.get(arg) else { return false };
    let Some(v) = widen(&mut e, x, l, r, signed) else { return false };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 短向量的加宽：根是 `zext` / `sext`
struct VExtShort<T> {
    signed: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VExtShort<T> {
    const fn new(signed: bool) -> Self {
        Self { signed, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VExtShort<llvm::ZExtOp> {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ext_short(rw, op, self.signed, r.arg, &res)
    }
}

impl<'a> Rule<'a> for VExtShort<llvm::SExtOp> {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        ext_short(rw, op, self.signed, r.arg, &res)
    }
}

/// `trunc`（道数不变、道变窄，结果是短向量）
struct VTruncShort;

impl<'a> Rule<'a> for VTruncShort {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let from = rw.ty_of(r.arg);
        let (Some((l, n)), Some((t, m))) = (int_lanes(from), short_lanes(rw.ssa().cfg().interners().legacy_type(r.res))) else { return false };
        if n != m || t >= l {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.arg) else { return false };
        let Some(v) = narrow(&mut e, x, l, t) else { return false };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `llvm.intr.vector.reduce.*` 的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Red {
    Int(IBin),
    MinMax { unsigned: bool, max: bool },
}

/// 向量归约（循环向量化的收尾，出循环时做一次）：两两折半——高半挪到低处（64 / 32 位一步 `pshufd`，
/// 16 / 8 位一步在 32 / 16 位单元里逻辑右移），与自身合并，最后取第 0 道（同 LLVM 的 SSE2 展开）。
/// `i8` 乘、`i64` 最值没有指令，不做；`i1` 向量只做与 / 或 / 异或
fn reduce(rw: &mut Rewriter<'_, '_>, op: OpId, k: Red, v: ValueId) -> bool {
    let ty = rw.ty_of(v);
    let Some((lane, false)) = lanes(ty) else { return false };
    let mask = is_mask(ty);
    match k {
        Red::Int(IBin::Mul) if lane == 8 || mask => return false,
        Red::MinMax { .. } if lane == 64 || mask => return false,
        Red::Int(IBin::Add | IBin::Sub) if mask => return false,
        _ => {}
    }
    let mut e = Emit::new(rw, op);
    let Some(mut x) = e.get(v) else { return false };
    let mut half = 64;
    while half >= lane {
        let t = match half {
            64 => pshufd(&mut e, x, [2, 3, 2, 3]),
            32 => pshufd(&mut e, x, [1, 1, 1, 1]),
            16 => e.v(&x86::PsrldRi { src1: x, imm: 16, dst: VV, ..Default::default() }),
            _ => e.v(&x86::PsrlwRi { src1: x, imm: 8, dst: VV, ..Default::default() }),
        };
        x = match k {
            Red::Int(b) => ivec(&mut e, b, lane, x, t),
            Red::MinMax { unsigned, max } => minmax_vec(&mut e, unsigned, max, lane, x, t),
        };
        half /= 2;
    }
    let r = extract(&mut e, x, lane, false, mask, 0);
    Cast::replace(e.rw, op, &[r]);
    true
}

/// 向量归约的规则：根是 llvm op `T`
struct VReduce<T> {
    k: Red,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> VReduce<T> {
    const fn new(k: Red) -> Self {
        Self { k, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceAddOp> {
    type Root = llvm::VectorReduceAddOp;

    fn rewrite(&self, r: &llvm::VectorReduceAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceMulOp> {
    type Root = llvm::VectorReduceMulOp;

    fn rewrite(&self, r: &llvm::VectorReduceMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceAndOp> {
    type Root = llvm::VectorReduceAndOp;

    fn rewrite(&self, r: &llvm::VectorReduceAndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceOrOp> {
    type Root = llvm::VectorReduceOrOp;

    fn rewrite(&self, r: &llvm::VectorReduceOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceXorOp> {
    type Root = llvm::VectorReduceXorOp;

    fn rewrite(&self, r: &llvm::VectorReduceXorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceSMaxOp> {
    type Root = llvm::VectorReduceSMaxOp;

    fn rewrite(&self, r: &llvm::VectorReduceSMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceSMinOp> {
    type Root = llvm::VectorReduceSMinOp;

    fn rewrite(&self, r: &llvm::VectorReduceSMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceUMaxOp> {
    type Root = llvm::VectorReduceUMaxOp;

    fn rewrite(&self, r: &llvm::VectorReduceUMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceUMinOp> {
    type Root = llvm::VectorReduceUMinOp;

    fn rewrite(&self, r: &llvm::VectorReduceUMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_)
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(VReduce::<llvm::VectorReduceAddOp>::new(Red::Int(IBin::Add)))
        .add(VReduce::<llvm::VectorReduceMulOp>::new(Red::Int(IBin::Mul)))
        .add(VReduce::<llvm::VectorReduceAndOp>::new(Red::Int(IBin::And)))
        .add(VReduce::<llvm::VectorReduceOrOp>::new(Red::Int(IBin::Or)))
        .add(VReduce::<llvm::VectorReduceXorOp>::new(Red::Int(IBin::Xor)))
        .add(VReduce::<llvm::VectorReduceSMaxOp>::new(Red::MinMax { unsigned: false, max: true }))
        .add(VReduce::<llvm::VectorReduceSMinOp>::new(Red::MinMax { unsigned: false, max: false }))
        .add(VReduce::<llvm::VectorReduceUMaxOp>::new(Red::MinMax { unsigned: true, max: true }))
        .add(VReduce::<llvm::VectorReduceUMinOp>::new(Red::MinMax { unsigned: true, max: false }));
    t.add(VExtShort::<llvm::ZExtOp>::new(false)).add(VExtShort::<llvm::SExtOp>::new(true)).add(VTruncShort);
    t.add(VInt::<llvm::AddOp>::new(IBin::Add));
    t.add(VInt::<llvm::SubOp>::new(IBin::Sub));
    t.add(VInt::<llvm::MulOp>::new(IBin::Mul));
    t.add(VInt::<llvm::AndOp>::new(IBin::And));
    t.add(VInt::<llvm::OrOp>::new(IBin::Or));
    t.add(VInt::<llvm::XOrOp>::new(IBin::Xor));
    t.add(VShift::<llvm::ShlOp>::new(Shift::Shl));
    t.add(VShift::<llvm::LShrOp>::new(Shift::LShr));
    t.add(VShift::<llvm::AShrOp>::new(Shift::AShr));
    t.add(VFloat::<llvm::FAddOp>::new(FBin::Add));
    t.add(VFloat::<llvm::FSubOp>::new(FBin::Sub));
    t.add(VFloat::<llvm::FMulOp>::new(FBin::Mul));
    t.add(VFloat::<llvm::FDivOp>::new(FBin::Div));
    t.add(VFNeg);
    t.add(VICmp);
    t.add(VFCmp);
    t.add(VSelect);
    t.add(VBitcast);
    t.add(VIToFP::<llvm::SIToFPOp>::new(true)).add(VIToFP::<llvm::UIToFPOp>::new(false));
    t.add(VFPToI::<llvm::FPToSIOp>::new(true)).add(VFPToI::<llvm::FPToUIOp>::new(false));
    t.add(VExtMask::<llvm::SExtOp>::new(false));
    t.add(VExtMask::<llvm::ZExtOp>::new(true));
    t.add(FMulAdd);
    t.add(VMinMax::<llvm::SMaxOp>::new(false, true));
    t.add(VMinMax::<llvm::SMinOp>::new(false, false));
    t.add(VMinMax::<llvm::UMaxOp>::new(true, true));
    t.add(VMinMax::<llvm::UMinOp>::new(true, false));
    t.add(VConstant);
    t.add(VZero::<llvm::ZeroOp>::new());
    t.add(VZero::<llvm::PoisonOp>::new());
    t.add(VZero::<llvm::UndefOp>::new());
    t.add(VExtract);
    t.add(VInsert);
    t.add(VShuffle);
    t.add(VSubvector);
}
