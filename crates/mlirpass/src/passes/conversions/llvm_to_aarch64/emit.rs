//! 生成 aarch64 指令的小工具：都插在被转换的 op 之前，结果是虚拟寄存器。不是 pass。
//!
//! 值的约定（同 LLVM，SPEC 12.20.1）：`i64` 与指针放 `x`；`i8` / `i16` / `i32` 放 `w`（或当 `w` 读的 `x`），**高位不定义**，
//! 32 位及更窄的运算用 W 形式；真要 64 位时才显式扩展（`sxtw` / `uxtw` / `ubfx`，或带扩展的 `add x, x, w, sxtw` 与
//! `[x, w, sxtw]`），比 32 位窄的比较、有符号除余与算术右移先扩展。`i1` 为 0 / 1。浮点放 `s` / `d`。
//!
//! 编号 31 的 live-in：入口块里**第一个** `!aarch64.x<31>` 参数是进入函数时的 `sp`，其余的是零寄存器
//! （寄存器分配按此认 `sp`，见 `aarch64_regalloc.rs`），所以零寄存器总在 `sp` 之后添。

use mlirformat::{Reg, ApInt, Shaped};
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Dim, Op, OpId, ShapedKind, Ty, TypeData, ValueId, AttrData, Attr, StaticSingleAssignment, Context, TypeTrait};
use mlirformat::dialects::aarch64::{self, Cond, FloatReg, FpSize, Fpr, Gpr, Lo12, PcRel, Symbol, VBytes};

use crate::behaviors::{AnyExt, Dest, Features, Full, IntForm, ISel, KnownBits, Ret, Test, Word};
use mlircontext::At;
use mlirformat::dialects::aarch64::Aapcs64;
use super::ctrl::{Conv, emit_call};
use mlirformat::dialects::llvm::{AtomicOrdering, ICmpPredicate};
use mlirformat::dialects::aarch64::GprX;
use crate::passes::conversions::Cast;
use crate::layout::LlvmTy;
use crate::Rewriter;

/// 一块里循环移位不少于这么多条时 ror 不折进按位运算（见 shifted_logic）
const RORBLK_MIN: usize = 16;

/// 64 位虚拟通用寄存器
pub(super) const XV: Gpr = Gpr { wide: true, num: None };

/// 零寄存器 / sp 的编号
pub(super) const R31: u8 = 31;

/// 寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Class {
    /// 通用寄存器，值的位宽（指针为 64）
    X(u32),
    /// 浮点寄存器：单精度 / 双精度
    F32,
    F64,
    /// 向量（一个 `v` 寄存器）：每道 `lane` 位，`float` 为浮点道，共 `bits` 位（`i1` 向量是比较结果的掩码，道宽 = 128 / 道数）。
    /// `bits` < 128 的是短向量（循环向量化里比最宽的道窄的值，SPEC 12.20）：放在寄存器低位，只做读写与加宽 / 截断
    V { lane: u32, float: bool, bits: u32 },
}

impl Class {
    /// llvm 类型放在哪类寄存器；放不下（向量、聚合、`i128` …）为 `None`
    pub(super) fn of(ctx: &Context, t: Ty) -> Option<Self> {
        match ctx.ty_data(t) {
            TypeData::Integer { width, .. } if width <= &64 => Some(Self::X(*width)),
            &TypeData::Index => Some(Self::X(64)),
            &TypeData::Float(mlircontext::FloatKind::F32) => Some(Self::F32),
            &TypeData::Float(mlircontext::FloatKind::F64) => Some(Self::F64),
            _ if mlirformat::dialects::llvm::LlvmPtr::of(t, ctx).is_some() => Some(Self::X(64)),
            _ if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::Vector => {
                let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
                let n = u32::try_from(*n).ok()?;
                let (bits, float) = match ctx.ty_data(s.elem) {
                    TypeData::Integer { width: 1, .. } => (128 / n.max(1), false),
                    TypeData::Integer { width, .. } => (*width, false),
                    &TypeData::Float(mlircontext::FloatKind::F32) => (32, true),
                    &TypeData::Float(mlircontext::FloatKind::F64) => (64, true),
                    _ => return None,
                };
                let total = bits * n;
                let short = matches!(ctx.ty_data(s.elem), TypeData::Integer { width: 1, .. }) && total != 128;
                (matches!(bits, 8 | 16 | 32 | 64) && matches!(total, 16 | 32 | 64 | 128) && !short).then_some(Self::V { lane: bits, float, bits: total })
            }
            _ => None,
        }
    }

    /// llvm 类型占的各个寄存器：标量一个；`i128` 两个 `x`（低半、高半，同 LLVM 类型合法化的 `ExpandInteger`）
    pub(super) fn parts(ctx: &Context, t: Ty) -> Option<Vec<Self>> {
        match Self::of(ctx, t) {
            Some(c) => Some(alloc::vec![c]),
            None if is_wide(ctx, t) => Some(alloc::vec![Self::X(64), Self::X(64)]),
            None => None,
        }
    }

    /// 虚拟寄存器类型
    pub(super) fn virt(self, ctx: &Context) -> Ty {
        match self {
            Self::X(_) => XV.ty(ctx),
            Self::F32 => Fpr { size: FpSize::S, num: None }.ty(ctx),
            Self::F64 => Fpr { size: FpSize::D, num: None }.ty(ctx),
            Self::V { .. } => Fpr { size: FpSize::Q, num: None }.ty(ctx),
        }
    }

    /// 调用约定的分类
    pub(super) const fn abi(self) -> mlirformat::AbiClass {
        match self {
            Self::X(w) => mlirformat::AbiClass::Int(w),
            Self::F32 => mlirformat::AbiClass::F32,
            Self::F64 => mlirformat::AbiClass::F64,
            Self::V { bits, .. } => mlirformat::AbiClass::Vec(bits),
        }
    }

    /// 整数位宽；浮点为 `None`
    pub(super) const fn width(self) -> Option<u32> {
        match self {
            Self::X(w) => Some(w),
            _ => None,
        }
    }

    /// 标量浮点的大小（向量为 `None`）
    pub(super) const fn fp(self) -> Option<FpSize> {
        match self {
            Self::F32 => Some(FpSize::S),
            Self::F64 => Some(FpSize::D),
            Self::V { .. } | Self::X(_) => None,
        }
    }

    /// 放在浮点 / SIMD 寄存器里时的大小（向量为 `q`）；通用寄存器为 `None`
    pub(super) const fn fp_reg(self) -> Option<FpSize> {
        match self {
            Self::V { bits: 128, .. } => Some(FpSize::Q),
            Self::V { bits: 64, .. } => Some(FpSize::D),
            Self::V { bits: 32, .. } => Some(FpSize::S),
            Self::V { .. } => Some(FpSize::H),
            _ => self.fp(),
        }
    }

    /// 128 位向量
    pub(super) const fn is_vec(self) -> bool {
        matches!(self, Self::V { .. })
    }

    /// 标量浮点（不含向量）
    pub(super) const fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }
}

/// `i1` 向量（寄存器里每道展开成全 0 / 全 1，内存里是按位压紧的，不能直接存取）
pub(super) fn is_mask(ctx: &Context, t: Ty) -> bool {
    Shaped::of(t, ctx).is_some_and(|s| s.kind == ShapedKind::Vector && matches!(ctx.ty_data(s.elem), TypeData::Integer { width: 1, .. }))
}

/// `i128`：放在一对 `x` 寄存器里（见 `conversions/isel/wide.rs`）
pub(super) fn is_wide(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Integer { width: 128, .. })
}

/// 浮点虚拟寄存器
pub(super) const fn fv(size: FpSize) -> FloatReg {
    FloatReg { size, num: None }
}

/// 64 位的逻辑立即数（`and` / `orr` / `eor` 的 `#imm`）能编码：某个 2..64 位的元素重复而成，元素是一段循环连续的 1
/// ORR + MOVK：把第 `hw` 个半字换成另一个半字（或 0 / 0xFFFF）后是逻辑立即数 `x`：`orr #x` 再 `movk` 回第 `hw` 个半字
/// （同 LLVM AArch64ExpandImm 的 tryOrrMovk）
fn orr_movk(u: u64) -> Option<(u64, u8)> {
    let half = |x: u64, hw: u8| (x >> (16 * hw)) & 0xFFFF;
    for hw in 0..4u8 {
        let mut cands: Vec<u64> = (0..4u8).filter(|&k| k != hw).map(|k| half(u, k)).collect();
        cands.extend([0, 0xFFFF]);
        for c in cands {
            let x = (u & !(0xFFFF << (16 * hw))) | (c << (16 * hw));
            if x != u && logical_imm(x) {
                return Some((x, hw));
            }
        }
    }
    None
}

/// ORR + ORR：`u` 是 2..=32 位单元的重复、单元里（循环地看）恰有两段 1：两段各自重复成逻辑立即数 `a`、`b`，`a | b == u`
/// （同 LLVM AArch64ExpandImm 的 tryOrrOfLogicalImmediates；0x5c5c… = 0x1c1c… | 0x4444…）
fn orr_orr(u: u64) -> Option<(u64, u64)> {
    let rep = |e: u64, size: u32| (0..64 / size).fold(0u64, |acc, i| acc | (e << (i * size)));
    for size in [2u32, 4, 8, 16, 32] {
        let mask = (1u64 << size) - 1;
        let e = u & mask;
        if rep(e, size) != u || e == 0 || e == mask {
            continue;
        }
        // 单元内（不循环）各段 1：（起点，长度）
        let mut runs: Vec<(u32, u32)> = Vec::new();
        let mut i = 0;
        while i < size {
            if e >> i & 1 == 1 {
                let s = i;
                while i < size && e >> i & 1 == 1 {
                    i += 1;
                }
                runs.push((s, i - s));
            } else {
                i += 1;
            }
        }
        // 首段从第 0 位起、末段到最高位：循环地是一段
        let wrap = runs.len() >= 2 && runs[0].0 == 0 && runs.last().is_some_and(|&(s, l)| s + l == size);
        let segs: Vec<u64> = if wrap {
            let mut v: Vec<u64> = runs[1..runs.len() - 1].iter().map(|&(s, l)| ((1u64 << l) - 1) << s).collect();
            let (s0, l0) = runs[0];
            let (s1, l1) = runs[runs.len() - 1];
            v.push((((1u64 << l0) - 1) << s0) | (((1u64 << l1) - 1) << s1));
            v
        } else {
            runs.iter().map(|&(s, l)| ((1u64 << l) - 1) << s).collect()
        };
        if segs.len() != 2 {
            continue;
        }
        let (a, b) = (rep(segs[0], size), rep(segs[1], size));
        if logical_imm(a) && logical_imm(b) {
            return Some((a, b));
        }
    }
    None
}

pub(super) fn logical_imm(v: u64) -> bool {
    if v == 0 || v == u64::MAX {
        return false;
    }
    let mut size = 64u32;
    while size > 2 {
        let half = size / 2;
        let mask = (1u64 << half) - 1;
        if (v & mask) != ((v >> half) & mask) {
            break;
        }
        size = half;
    }
    let mask = if size == 64 { u64::MAX } else { (1u64 << size) - 1 };
    let e = v & mask;
    // 循环右移一位后与自身异或：恰有两处变化即只有一段 1
    let rot = ((e >> 1) | (e << (size - 1))) & mask;
    (e ^ rot).count_ones() == 2
}

/// 整数原语的位宽：[`Full`]（X 寄存器）或 [`Word`]（W 寄存器，写入清高 32 位）；aarch64 的差异都在各自的实现里
pub(crate) trait Width: IntForm + Sized {
    /// 整数原语的位宽
    const BITS: u8 = if Self::W32 { 32 } else { 64 };
    /// 整数原语的结果寄存器
    fn rd() -> Gpr;
    /// 比较用的零寄存器
    fn zr() -> Gpr;
    /// 常量放进寄存器
    fn li(e: &mut Emit<'_, '_, '_, Self>, k: i64) -> ValueId;
    /// 加减的另一边是扩展来的值时用带扩展的形式（`add x, x, w, sxtw`）：扩展的源与扩展方式
    fn ext_src(ctx: &Context, e: &Emit<'_, '_, '_, Self>, v: ValueId) -> Option<(ValueId, u8)>;
}

impl Width for Full {
    fn rd() -> Gpr {
        XV
    }

    fn zr() -> Gpr {
        Gpr { wide: true, num: Some(R31) }
    }

    fn li(e: &mut Emit<'_, '_, '_, Self>, k: i64) -> ValueId {
        e.li64(k)
    }

    fn ext_src(ctx: &Context, e: &Emit<'_, '_, '_, Self>, v: ValueId) -> Option<(ValueId, u8)> {
        e.ext_src(ctx, v)
    }
}

impl Width for Word {
    fn rd() -> Gpr {
        Gpr { wide: false, num: None }
    }

    fn zr() -> Gpr {
        Gpr { wide: false, num: Some(R31) }
    }

    fn li(e: &mut Emit<'_, '_, '_, Self>, k: i64) -> ValueId {
        e.li32(k as u32)
    }

    /// W 形式没有带扩展的加减
    fn ext_src(_: &Context, _: &Emit<'_, '_, '_, Self>, _: ValueId) -> Option<(ValueId, u8)> {
        None
    }
}

/// 往被转换的 op 前插指令；整数原语的位宽是类型参数 `W`（[`Full`] / [`Word`]）
pub(crate) struct Emit<'r, 's, 'a, W = Full> {
    pub(super) rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
    width: PhantomData<fn() -> W>,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self {
        Self { rw, at, width: PhantomData }
    }
}

/// 乘常量拆成的移位加减（[`MulImm::of`]）
#[derive(Clone, Copy)]
pub(super) enum MulImm {
    /// `a << s`
    Shl(u8),
    /// `a + (a << s)`
    AddShl(u8),
    /// `a - (a << s)`
    SubShl(u8),
    /// `(a << s) - a`
    ShlSub(u8),
}

impl MulImm {
    /// `bits` 位的乘常量 `c`（结果的低位对即可）：2 的幂、2 的幂 ± 1、1 - 2 的幂；拆不划算为 `None`，走 `mul`
    pub(super) fn of(c: i64, bits: u32) -> Option<Self> {
        let k = |p: u64| (p.is_power_of_two() && p.trailing_zeros() < bits).then(|| p.trailing_zeros() as u8);
        if c > 1 && let Some(s) = k(c as u64) {
            return Some(Self::Shl(s));
        }
        if c > 2 && let Some(s) = k(c as u64 - 1) {
            return Some(Self::AddShl(s));
        }
        if c < -1 && let Some(s) = k(1u64.wrapping_sub(c as u64)) {
            return Some(Self::SubShl(s));
        }
        if c > 2 && let Some(s) = k(c as u64 + 1) {
            return Some(Self::ShlSub(s));
        }
        None
    }
}

impl<'r, 's, 'a, W: Width> Emit<'r, 's, 'a, W> {
    /// `bic`：`a & ~b`（掩码合并展开用，见 `merge.rs`）
    pub(super) fn bic(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::BicShift { rn: a, rm: b, rd: self.xv(), shift: 0, amount: 0, ..Default::default() })
    }

    /// 已转换的值 `v` 已知落在 `[0, 返回值]` 里：`and` 低位掩码、`ubfm` 零扩展 / 取位段、`sbfm` 符号扩展（源已知非负且装得下）、`movz` 常量
    pub(super) fn known_max(&self, mut v: ValueId) -> Option<u64> {
        let ssa = self.rw.ssa();
        // 顺着源往上走：源的上界 `m` 不超过 `fits` 时，`v` 的上界是 `m.min(cap)`；超过、或源没有上界时是 `other`
        let (mut fits, mut cap, mut other) = (u64::MAX, u64::MAX, None);
        let max = loop {
            let val = ssa.value(v);
            if let Some(a) = val.defining::<aarch64::AndImm>() {
                if a.imm <= fits {
                    cap = cap.min(a.imm);
                    (fits, other) = (u64::MAX, Some(cap));
                }
                v = a.rn;
            } else if let Some(s) = val.defining::<aarch64::Sbfm>()
                && s.immr == 0
            {
                fits = fits.min((1 << s.imms) - 1);
                v = s.rn;
            } else {
                break self.own_max(v);
            }
        };
        max.filter(|&m| m <= fits).map(|m| m.min(cap)).or(other)
    }

    /// 只看定义 `v` 的那条指令就知道的上界（见 [`Self::known_max`]）
    fn own_max(&self, v: ValueId) -> Option<u64> {
        let val = self.rw.ssa().value(v);
        if let Some(m) = val.defining::<aarch64::Movz>() {
            return Some(u64::from(m.imm16) << (16 * u32::from(m.hw)));
        }
        if let Some(u) = val.defining::<aarch64::Ubfm>() {
            let bits = if u.rd.wide { 64 } else { 32 };
            // 取位段（`imms >= immr`）：宽 imms - immr + 1；左移（`imms < immr`）：宽 imms + 1 再左移，按上界算
            let width = if u.imms >= u.immr { u32::from(u.imms - u.immr) + 1 } else { (u32::from(u.imms) + 1 + (bits - u32::from(u.immr))).min(bits) };
            let by_width = if width >= 64 { u64::MAX } else { (1u64 << width) - 1 };
            return Some(by_width);
        }
        None
    }

    /// 同 LLVM：`fmov d, x`；`cnt v.8b`；`addv b, v.8b`；`fmov w, s`（`addv` 清了其余位，32 位读出即零扩展）
    pub(super) fn popcount(&mut self, a: ValueId) -> ValueId {
        let d = self.v(&aarch64::FmovToFp { rn: a, rd: Fpr { size: FpSize::D, num: None }, wide: true, ..Default::default() });
        let b8 = VBytes { q: false, num: None };
        let c = self.v(&aarch64::CntV { rn: d, rd: b8, ..Default::default() });
        let s = self.v(&aarch64::AddvB { rn: c, rd: aarch64::FprB { num: None }, ..Default::default() });
        self.v(&aarch64::FmovToGp { rn: s, rd: Gpr { wide: false, num: None }, from: FpSize::S, ..Default::default() })
    }

    /// `adds` / `subs`（移位寄存器形式，单用户的常量移位并进来）：结果与 NZCV；`hs` 即加的进位、`lo` 即减的借位
    pub(super) fn add_flags(&mut self, a: ValueId, b: ValueId, sub: bool) -> (ValueId, ValueId) {
        let (rn, (rm, shift, amount)) = match (self.shifted(b), sub) {
            (Some(s), _) => (a, s),
            (None, false) => match self.shifted(a) {
                Some(s) => (b, s),
                None => (a, (b, 0, 0)),
            },
            (None, true) => (a, (b, 0, 0)),
        };
        let rd = self.xv();
        let n = if sub {
            self.rw.create(&aarch64::SubsShift { rn, rm, rd, shift, amount, ..Default::default() }, self.at)
        } else {
            self.rw.create(&aarch64::AddsShift { rn, rm, rd, shift, amount, ..Default::default() }, self.at)
        };
        let op = self.rw.ssa().op(n);
        (op.results()[0], op.results()[1])
    }

    /// `adds lo, a0, b0` + `adc hi, a1, b1`（减：`subs` + `sbc`）；高半已知为 0 的用零寄存器（`adc hi, a1, xzr` 即
    /// LLVM 的 `cinc hi, a1, hs`）
    pub(super) fn add_carry(&mut self, (a0, a1): (ValueId, Option<ValueId>), (b0, b1): (ValueId, Option<ValueId>), sub: bool) -> (ValueId, ValueId) {
        let a1 = a1.unwrap_or_else(|| self.zero());
        let b1 = b1.unwrap_or_else(|| self.zero());
        let n = if sub {
            self.rw.create(&aarch64::SubsShift { rn: a0, rm: b0, rd: self.xv(), shift: 0, amount: 0, ..Default::default() }, self.at)
        } else {
            self.rw.create(&aarch64::AddsShift { rn: a0, rm: b0, rd: self.xv(), shift: 0, amount: 0, ..Default::default() }, self.at)
        };
        let (lo, carry) = (self.rw.ssa().op(n).results()[0], self.rw.ssa().op(n).results()[1]);
        let hi = if sub {
            self.v(&aarch64::Sbc { rn: a1, rm: b1, carry, rd: self.xv(), ..Default::default() })
        } else {
            self.v(&aarch64::Adc { rn: a1, rm: b1, carry, rd: self.xv(), ..Default::default() })
        };
        (lo, hi)
    }

    /// 逻辑左移常量位
    /// 同 LLVM AArch64 的 `decomposeMulByConstant`：`2^k`：`lsl`；`2^k + 1`：`add x, x, x, lsl #k`；`1 - 2^k`：
    /// `sub x, x, x, lsl #k`；`2^k - 1`：`lsl` 再 `sub`（两条 1 拍的整数运算，`mul` 3 拍以上，链上更短）
    pub(super) fn mul_imm(&mut self, a: ValueId, m: MulImm) -> ValueId {
        match m {
            MulImm::Shl(s) => self.shl(a, s),
            MulImm::AddShl(s) => self.v(&aarch64::AddShift { rn: a, rm: a, rd: self.xv(), shift: 0, amount: s, ..Default::default() }),
            MulImm::SubShl(s) => self.v(&aarch64::SubShift { rn: a, rm: a, rd: self.xv(), shift: 0, amount: s, ..Default::default() }),
            MulImm::ShlSub(s) => {
                let t = self.shl(a, s);
                self.v(&aarch64::SubShift { rn: t, rm: a, rd: self.xv(), shift: 0, amount: 0, ..Default::default() })
            }
        }
    }

    /// `ldr w` / `ldrh` / `ldrb`（零扩展）、16 字节 `ldr q`（复制就地展开用，见 intr.rs copy_inline）
    pub(super) fn narrow_kind(bytes: u8) -> Option<Class> {
        match bytes {
            1 => Some(Class::X(8)),
            2 => Some(Class::X(16)),
            4 => Some(Class::X(32)),
            16 => Some(Class::V { lane: 8, float: false, bits: 128 }),
            _ => None,
        }
    }

    /// `br_table`：下标直接用分到的寄存器（限 x0 ~ x15）、占位就是下标，x16 / x17 由寄存器分配当作被破坏（同 LLVM 的
    /// JumpTableDest16 用任意寄存器的下标；原 JTFREE，第十三轮转默认，不再把下标拷进 x16、`movz x17, #0`）
    pub(super) fn br_table(&mut self, index: ValueId, targets: Vec<mlircontext::BlockId>, at: At) {
        self.rw.create_at(&aarch64::BrTable { index, scratch: index, targets, ..Default::default() }, at);
    }

    /// `umull`（即 `umaddl` 加零寄存器）：只读两边的 W
    /// `ubfm x, x, #0, #31`（uxtw）的源；W 型虚拟寄存器的值（写 W 清零高 32 位，如 `ldr w`）就是它自己
    pub(super) fn u32_src(&self, ctx: &Context, x: ValueId) -> Option<ValueId> {
        let v = self.rw.ssa().value(x);
        if let Some(u) = v.defining::<aarch64::Ubfm>()
            && u.immr == 0
            && u.imms == 31
            && u.rd.num.is_none()
        {
            return Some(u.rn);
        }
        Gpr::from_type(ctx, v.ty()).is_ok_and(|g| !g.wide && g.num.is_none()).then_some(x)
    }

    pub(super) fn umull(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ra = self.zero();
        self.v(&aarch64::Umaddl { rn: a, rm: b, ra, rd: GprX::default(), ..Default::default() })
    }

    /// `ccmp` / `ccmn`（立即数 0..31 / -31..-1，否则寄存器）；`#nzcv` 取让 `cond` 为 `want` 的标志
    pub(super) fn ccmp(&mut self, a: ValueId, b: Result<i64, ValueId>, wide: bool, flags: ValueId, pcond: u8, cond: u8, want: bool) -> Option<ValueId> {
        // 各条件码成立的一组 NZCV（N 8、Z 4、C 2、V 1）；条件码 ^ 1 是它的反面
        let sat = |c: u8| -> u32 {
            match c {
                0 | 13 => 4,
                2 | 8 => 2,
                4 | 11 => 8,
                6 => 1,
                _ => 0,
            }
        };
        let nzcv = mlirformat::UImm::<4>(if want { sat(cond) } else { sat(cond ^ 1) });
        let pc = Cond(pcond);
        let n = match b {
            Ok(k) if (0..32).contains(&k) => self.rw.create(&aarch64::CcmpImm { wide, rn: a, imm5: mlirformat::UImm::<5>(k as u32), flags, nzcv, cond: pc, ..Default::default() }, self.at),
            Ok(k) if (-31..0).contains(&k) => self.rw.create(&aarch64::CcmnImm { wide, rn: a, imm5: mlirformat::UImm::<5>((-k) as u32), flags, nzcv, cond: pc, ..Default::default() }, self.at),
            Ok(k) => {
                let rm = self.li(k);
                self.rw.create(&aarch64::CcmpReg { wide, rn: a, rm, flags, nzcv, cond: pc, ..Default::default() }, self.at)
            }
            Err(rm) => self.rw.create(&aarch64::CcmpReg { wide, rn: a, rm, flags, nzcv, cond: pc, ..Default::default() }, self.at),
        };
        Some(self.rw.ssa().op(n).results()[0])
    }

    /// 同一处、整数原语 `V` 位宽的发射器（重借用）
    fn view<V>(&mut self) -> Emit<'_, 's, 'a, V> {
        Emit { rw: &mut *self.rw, at: self.at, width: PhantomData }
    }

    /// 整数原语的结果寄存器
    fn xv(&self) -> Gpr {
        W::rd()
    }

    /// 整数原语的位宽
    const fn bits(&self) -> u8 {
        W::BITS
    }

    /// `v` 是全 1（`movn #0`，或还没转的 llvm 常量 `-1`）
    fn is_ones(&self, ctx: &Context, v: ValueId) -> bool {
        let ssa = self.rw.ssa();
        if let Some(m) = ssa.value(v).defining::<aarch64::Movn>() {
            return m.imm16 == 0 && m.hw == 0 && (m.rd.wide || W::BITS == 32);
        }
        ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>().is_some_and(|c| matches!(c.inputs[..], [x] if self.const_int(ctx, x) == Some(-1)))
    }

    /// 变量移位的位数：`lslv` / `lsrv` / `asrv` 只看低 log2(位宽) 位，位数是 `and y, #imm`、`imm` 的这几位全是 1 时直接用 `y`
    /// （inflate 解码环的 `and x, y, #0x3f; lsr x, x, x`，同 LLVM）。`and` 还有别的
    /// 使用者时照样留给它们
    fn shift_amount(&self, s: ValueId) -> ValueId {
        let low = u64::from(W::BITS) - 1;
        match self.rw.ssa().value(s).defining::<aarch64::AndImm>() {
            Some(a) if a.rd.num.is_none() && a.imm & low == low => a.rn,
            _ => s,
        }
    }

    /// `v` 是只被一处用的按位取反（`eor x, 全1` 或 `orn zr, x`，同宽）时的 `x`：`and` / `orr` / `eor` 改成
    /// `bic` / `orn` / `eon`（同 LLVM）
    fn inverted(&self, ctx: &Context, v: ValueId) -> Option<ValueId> {
        let ssa = self.rw.ssa();
        let val = ssa.value(v);
        if val.uses().len() != 1 {
            return None;
        }
        let wide = W::BITS == 64;
        if let Some(x) = val.defining::<aarch64::EorShift>()
            && x.amount == 0
            && x.rd.num.is_none()
            && x.rd.wide == wide
        {
            if self.is_ones(ctx, x.rm) {
                return Some(x.rn);
            }
            if self.is_ones(ctx, x.rn) {
                return Some(x.rm);
            }
        }
        let o = val.defining::<aarch64::OrnShift>()?;
        (o.amount == 0 && o.rd.num.is_none() && o.rd.wide == wide && self.is_zero_reg(ctx, o.rn)).then_some(o.rm)
    }

    /// 同 [`Self::shifted`]，再加循环右移（`ror` 即 `extr x, x, x, #r`，shift 字段 3）：`and` / `orr` / `eor` 用，`add` / `sub` 没有
    fn shifted_logic(&self, v: ValueId) -> Option<(ValueId, u8, u8)> {
        if let Some(s) = self.shifted(v) {
            return Some(s);
        }
        let ssa = self.rw.ssa();
        let val = ssa.value(v);
        let x = val.defining::<aarch64::Extr>()?;
        if !(val.uses().len() == 1 && x.rn == x.rm && x.lsb != 0 && x.rd.num.is_none() && x.rd.wide == (W::BITS == 64)) {
            return None;
        }
        // 本块里循环移位（已选成的 extr x, x, x 与还没选的 llvm fshl / fshr 同源）
        // 不少于 RORBLK_MIN 条时不折。按块数是吞吐受限的便宜近似：带 ror 移位操作数的逻辑运算在 Apple 核上能发的端口少，sha1/256/512
        // 整轮展开的大块里几十上百条，拆成单独的 ror 发得更快（NOROR 一律不折时各 −4%）；siphash 每块几条、串行延迟受限，折进去省一条
        // （NOROR 时 sip +6%、op_dyn_calls +3.5%，超 1.1× 的线）。原 RORDEP（按定义先后）分不开这两种，已删
        let blk = ssa.op(val.defining_op()?).parent_block()?;
        let rotates = ssa
            .block(blk)
            .ops()
            .filter(|&o| {
                let op = ssa.op(o);
                if let Some(e) = op.get::<aarch64::Extr>() {
                    return e.rn == e.rm && e.lsb != 0;
                }
                (op.is::<mlirformat::dialects::llvm::FshlOp>() || op.is::<mlirformat::dialects::llvm::FshrOp>()) && op.operands().first() == op.operands().get(1)
            })
            .take(RORBLK_MIN)
            .count();
        // 只在被移位的值是加法算出来的时候不折：sha1 的 c = rol(b, 30)、sha256 的 Σ0(a) / Σ1(e) 移的都是本轮加法链算出的 a / e，
        // 几轮并行、吞吐受限；siphash 折进去的那几条移的是上一步 eor 的结果（v1 = rotl(v1, 13) 之前 v1 ^= v2），照折省一条。
        // 统筹第十四轮只按块数分时 sha1 0.948 / sha256 0.962 / sha512 0.966，但 sip 1.053
        let by_add = ssa.value(x.rn).defining_op().is_some_and(|d| {
            let o = ssa.op(d);
            o.is::<aarch64::AddShift>() || o.is::<aarch64::AddImm>() || o.is::<aarch64::AddExt>() || o.is::<aarch64::Madd>()
        });
        if rotates >= RORBLK_MIN && by_add {
            return None;
        }
        Some((x.rn, 3, x.lsb))
    }

    /// `v` 是只被一处用的常量移位（`lsl` / `lsr` 即 `ubfm`，`asr` 即 `sbfm`，同宽）时的（源，shift 字段，位数）：
    /// 用它的 `add` / `sub` / `and` / `orr` / `eor` 改成移位寄存器形式直接读源（同 LLVM，省一条；移位没人用了，收尾删掉）
    fn shifted(&self, v: ValueId) -> Option<(ValueId, u8, u8)> {
        let val = self.rw.ssa().value(v);
        if val.uses().len() != 1 {
            return None;
        }
        let bits = W::BITS;
        let (rn, rd, signed, immr, imms) = if let Some(b) = val.defining::<aarch64::Ubfm>() {
            (b.rn, b.rd, false, b.immr, b.imms)
        } else {
            let b = val.defining::<aarch64::Sbfm>()?;
            (b.rn, b.rd, true, b.immr, b.imms)
        };
        if rd.num.is_some() || (!rd.wide && bits == 64) {
            return None;
        }
        // 64 位的移位给 32 位的使用者：只看低 32 位，`ubfx x, x, #r, #(32 - r)` 即 `lsr w, #r`，`lsl x, #s` 即 `lsl w, #s`
        if rd.wide && bits == 32 {
            return match (signed, immr, imms) {
                (false, r, 31) if (1..32).contains(&r) => Some((rn, 1, r)),
                (false, r, m) if (32..63).contains(&m) && r == m + 1 => Some((rn, 0, 63 - m)),
                _ => None,
            };
        }
        match (signed, immr, imms) {
            // asr #immr / lsr #immr
            (s, r, m) if m == bits - 1 && r != 0 => Some((rn, if s { 2 } else { 1 }, r)),
            // lsl #(bits - 1 - imms)：immr = imms + 1
            (false, r, m) if m < bits - 1 && r == m + 1 => Some((rn, 0, bits - 1 - m)),
            _ => None,
        }
    }

    /// 64 位常量放进 X：`movz` / `movn` + `movk`，或 `orr xzr, #imm`
    fn li64(&mut self, v: i64) -> ValueId {
        let u = v as u64;
        let half = |x: u64, hw: u8| ((x >> (16 * hw)) & 0xFFFF) as u16;
        let zeros = (0..4).filter(|&hw| half(u, hw) == 0).count();
        let ones = (0..4).filter(|&hw| half(u, hw) == 0xFFFF).count();
        if zeros < 3 && ones < 3 && logical_imm(u) {
            let z = self.zero();
            return self.v(&aarch64::OrrImm { rn: z, rd: XV, imm: u, ..Default::default() });
        }
        // movz / movn + movk 要 3 条以上时，照 LLVM AArch64ExpandImm 再试两种两条式（json skip_to_escape 的 SWAR 掩码
        // 4 条 → 2 条；原 LI2，第十三轮转默认）
        if zeros.max(ones) < 2 {
            if let Some((x, hw)) = orr_movk(u) {
                let z = self.zero();
                let r = self.v(&aarch64::OrrImm { rn: z, rd: XV, imm: x, ..Default::default() });
                return self.v(&aarch64::Movk { rd_in: r, rd: XV, imm16: half(u, hw), hw, ..Default::default() });
            }
            if let Some((a, b)) = orr_orr(u) {
                let z = self.zero();
                let r = self.v(&aarch64::OrrImm { rn: z, rd: XV, imm: a, ..Default::default() });
                return self.v(&aarch64::OrrImm { rn: r, rd: XV, imm: b, ..Default::default() });
            }
        }
        let (mut r, skip) = if ones > zeros {
            // movn：从全 1 出发，第一个不是 0xFFFF 的半字（全是 0xFFFF 时取 0）
            let hw = (0..4).find(|&hw| half(u, hw) != 0xFFFF).unwrap_or(0);
            (self.v(&aarch64::Movn { rd: XV, imm16: !half(u, hw), hw, ..Default::default() }), (hw, 0xFFFF))
        } else {
            let hw = (0..4).find(|&hw| half(u, hw) != 0).unwrap_or(0);
            (self.v(&aarch64::Movz { rd: XV, imm16: half(u, hw), hw, ..Default::default() }), (hw, 0))
        };
        for hw in 0..4u8 {
            if hw != skip.0 && half(u, hw) != skip.1 {
                r = self.v(&aarch64::Movk { rd_in: r, rd: XV, imm16: half(u, hw), hw, ..Default::default() });
            }
        }
        r
    }

    /// 32 位常量放进 W：`orr wzr, #imm`，或 `movz` / `movn` + `movk`
    fn li32(&mut self, u: u32) -> ValueId {
        let w = Gpr { wide: false, num: None };
        let (h0, h1) = ((u & 0xFFFF) as u16, (u >> 16) as u16);
        let rep = u64::from(u) | (u64::from(u) << 32);
        if h0 != 0 && h1 != 0 && h0 != 0xFFFF && h1 != 0xFFFF && logical_imm(rep) {
            let z = self.zero();
            return self.v(&aarch64::OrrImm { rn: z, rd: w, imm: u64::from(u), ..Default::default() });
        }
        if h1 == 0xFFFF {
            return self.v(&aarch64::Movn { rd: w, imm16: !h0, hw: 0, ..Default::default() });
        }
        if h0 == 0xFFFF && h1 != 0 {
            return self.v(&aarch64::Movn { rd: w, imm16: !h1, hw: 1, ..Default::default() });
        }
        if h0 == 0 && h1 != 0 {
            return self.v(&aarch64::Movz { rd: w, imm16: h1, hw: 1, ..Default::default() });
        }
        let r = self.v(&aarch64::Movz { rd: w, imm16: h0, hw: 0, ..Default::default() });
        if h1 == 0 { r } else { self.v(&aarch64::Movk { rd_in: r, rd: w, imm16: h1, hw: 1, ..Default::default() }) }
    }

    /// 比较用的零寄存器（同 [`Emit::xv`] 的位宽）
    fn zr(&self) -> Gpr {
        W::zr()
    }

    /// 插一条指令，返回它
    pub(super) fn op<T: Op>(&mut self, t: &T) -> OpId {
        self.rw.create(t, self.at)
    }

    /// 插一条指令，返回第一个结果
    pub(super) fn v<T: Op>(&mut self, t: &T) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().op(n).results()[0]
    }

    /// 插一条设标志的指令，返回标志（第二个结果）
    fn flags<T: Op>(&mut self, t: &T) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().op(n).results()[1]
    }

    /// 值 `v` 占的各个寄存器里的值（见 [`Class::parts`]）
    pub(super) fn parts(&mut self, ctx: &Context, v: ValueId) -> Option<Vec<ValueId>> {
        if Class::of(ctx, self.rw.ssa().value(v).ty()).is_some() {
            return Some(alloc::vec![self.get(v)?]);
        }
        let (lo, hi) = self.pair(v)?;
        Some(alloc::vec![lo, hi])
    }

    /// 所在函数的入口块（函数头还没换时是 `llvm.func`）
    fn entry(&self) -> mlircontext::BlockId {
        let ssa = self.rw.ssa();
        let f = ssa.op(self.at).ancestors().find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>() || ssa.op(o).is::<mlirformat::dialects::llvm::LLVMFuncOp>()).expect("转换的 op 在函数里");
        ssa.region(ssa.op(f).regions()[0]).blocks()[0]
    }

    /// 入口块里第 `k` 个（从 0 起）`!aarch64.x<31>` 参数，不够就添
    fn r31(&mut self, ctx: &Context, k: usize) -> ValueId {
        let entry = self.entry();
        loop {
            let ssa = self.rw.ssa();
            let found: alloc::vec::Vec<ValueId> = ssa.block(entry).args().iter().copied().filter(|&v| Gpr::from_type(ctx, ssa.value(v).ty()) == Ok(Gpr::x(R31))).collect();
            if let Some(&v) = found.get(k) {
                return v;
            }
            let h_ty = Gpr::x(R31).ty(ctx);
            self.rw.add_arg(entry, h_ty);
        }
    }

    /// 进入函数时的 `sp`
    pub(super) fn sp(&mut self, ctx: &Context) -> ValueId {
        self.r31(ctx, 0)
    }

    /// 入口块里物理寄存器 `r` 的 live-in（编号不为 31；没有就添一个入口块参数）
    pub(super) fn live_in(&mut self, ctx: &Context, r: Gpr) -> ValueId {
        let entry = self.entry();
        if let Some(&v) = self.rw.ssa().block(entry).args().iter().find(|&&v| Gpr::from_type(ctx, self.rw.ssa().value(v).ty()) == Ok(r)) {
            return v;
        }
        let h_ty = r.ty(ctx);
        self.rw.add_arg(entry, h_ty)
    }

    // ---- 整数 ----

    /// `rd = a + c`（`c` 任意；`a` / `rd` 可以是 sp）
    pub(super) fn add_imm_to(&mut self, a: ValueId, c: i64, rd: Gpr) -> ValueId {
        if (0..4096).contains(&c) {
            return self.v(&aarch64::AddImm { rn: a, rd, imm: Lo12::Imm(c), lsl12: false, ..Default::default() });
        }
        if (-4095..0).contains(&c) {
            return self.v(&aarch64::SubImm { rn: a, rd, imm12: (-c) as u16, lsl12: false, ..Default::default() });
        }
        let m = c.unsigned_abs();
        if m < 1 << 24 {
            // 高 12 位向上取整（先减多一点再加回，帧对象的最深处就是第一条的偏移），c 为正时直接分两段加
            if c > 0 {
                let t = self.v(&aarch64::AddImm { rn: a, rd, imm: Lo12::Imm((m >> 12) as i64), lsl12: true, ..Default::default() });
                return if m & 0xFFF == 0 { t } else { self.v(&aarch64::AddImm { rn: t, rd, imm: Lo12::Imm((m & 0xFFF) as i64), lsl12: false, ..Default::default() }) };
            }
            let hi = m.div_ceil(4096);
            let t = self.v(&aarch64::SubImm { rn: a, rd, imm12: hi as u16, lsl12: true, ..Default::default() });
            let back = hi * 4096 - m;
            return if back == 0 { t } else { self.v(&aarch64::AddImm { rn: t, rd, imm: Lo12::Imm(back as i64), lsl12: false, ..Default::default() }) };
        }
        let k = self.li(c);
        if !rd.wide {
            return self.v(&aarch64::AddShift { rn: a, rm: k, rd, shift: 0, amount: 0, ..Default::default() });
        }
        self.v(&aarch64::AddExt { rn: a, rm: k, rd, option: 3, amount: 0, ..Default::default() })
    }

    /// `v` 是只被一处用的取负（`sub zr, x` 或 `sub (movz #0), x`，宽 `wide`）时的 `x`：`a + v` 改成 `sub a, x`
    fn negated(&self, ctx: &Context, v: ValueId, wide: bool) -> Option<ValueId> {
        let ssa = self.rw.ssa();
        let val = ssa.value(v);
        let s = val.defining::<aarch64::SubShift>()?;
        // 常量最后一轮才转：这时 `0` 还是 llvm 常量接的类型转换
        let cast_zero = ssa.value(s.rn).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>().is_some_and(|c| matches!(c.inputs[..], [x] if self.const_int(ctx, x) == Some(0)));
        let zero = self.is_zero_reg(ctx, s.rn) || cast_zero || ssa.value(s.rn).defining::<aarch64::Movz>().is_some_and(|m| m.imm16 == 0);
        (val.uses().len() == 1 && zero && s.amount == 0 && s.rd.num.is_none() && s.rd.wide == wide).then_some(s.rm)
    }

    /// `a + (b << sh)`；`b` 是扩展来的、`sh` 不超过 4 时用带扩展的形式 `add x, x, w, sxtw #sh`（同 LLVM）；`b` 是取负的
    /// `-x` 时 `sub a, x, lsl #sh`（同 LLVM）
    pub(super) fn add_lsl(&mut self, ctx: &Context, a: ValueId, b: ValueId, sh: u8) -> ValueId {
        if let Some(x) = self.negated(ctx, b, true) {
            return self.v(&aarch64::SubShift { rn: a, rm: x, rd: XV, shift: 0, amount: sh, ..Default::default() });
        }
        if sh <= 4
            && !self.is_zero_reg(ctx, a)
            && let Some((src, option)) = self.ext_src(ctx, b)
        {
            return self.v(&aarch64::AddExt { rn: a, rm: src, rd: XV, option, amount: sh, ..Default::default() });
        }
        self.v(&aarch64::AddShift { rn: a, rm: b, rd: XV, shift: 0, amount: sh, ..Default::default() })
    }

    /// `a - (b << sh)`；`b` 是扩展来的、`sh` 不超过 4 时用带扩展的形式 `sub x, x, w, sxtw #sh`（同 LLVM）
    pub(super) fn sub_lsl(&mut self, ctx: &Context, a: ValueId, b: ValueId, sh: u8) -> ValueId {
        if sh <= 4
            && !self.is_zero_reg(ctx, a)
            && let Some((src, option)) = self.ext_src(ctx, b)
        {
            return self.v(&aarch64::SubExt { rn: a, rm: src, rd: XV, option, amount: sh, ..Default::default() });
        }
        self.v(&aarch64::SubShift { rn: a, rm: b, rd: XV, shift: 0, amount: sh, ..Default::default() })
    }

    /// `v` 是从低 8 / 16 / 32 位扩展到 64 位的（`ubfm` / `sbfm x, x, #0, #7|15|31`，即 uxtb … sxtw）时的
    /// （源，带扩展形式的 option）：`add` / `sub` / 寄存器偏移的取数存数直接读源
    pub(super) fn ext_src(&self, ctx: &Context, v: ValueId) -> Option<(ValueId, u8)> {
        let val = self.rw.ssa().value(v);
        let (rn, rd, signed, immr, imms) = if let Some(b) = val.defining::<aarch64::Ubfm>() {
            (b.rn, b.rd, false, b.immr, b.imms)
        } else {
            let b = val.defining::<aarch64::Sbfm>()?;
            (b.rn, b.rd, true, b.immr, b.imms)
        };
        if !rd.wide || rd.num.is_some() || immr != 0 {
            return None;
        }
        let size = match imms {
            7 => 0,
            15 => 1,
            31 => 2,
            _ => return None,
        };
        // 源是零寄存器时 31 号在带扩展的形式里也是零寄存器（Rm），但不值得：留给常量折叠
        if Gpr::from_type(ctx, self.rw.ssa().value(rn).ty()).is_ok_and(|g| g.num.is_some()) {
            return None;
        }
        Some((rn, size | u8::from(signed) << 2))
    }

    /// 寄存器拷贝（`mov`，即 `add rd, a, #0`），结果为 `rd`（虚拟或物理）
    pub(super) fn mv_to(&mut self, ctx: &Context, a: ValueId, rd: Gpr) -> ValueId {
        // `add` 的编号 31 是 sp：零寄存器拷成 `movz #0`
        if self.is_zero_reg(ctx, a) {
            return self.v(&aarch64::Movz { rd, imm16: 0, hw: 0, ..Default::default() });
        }
        // 一条指令的常量（`movz` / `movn`、零寄存器上的 `orr #imm`）在目标寄存器里重新物化，
        // 不经原来的寄存器拷贝（同一常量给几个实参时 `mov x11, #1; mov x3, x11; mov x4, x11` → 各自 `mov`；原来的没人用就删）
        let ssa = self.rw.ssa();
        let wide = |g: Gpr| g.wide == rd.wide;
        if let Some(m) = ssa.value(a).defining::<aarch64::Movz>().filter(|m| m.rd.num.is_none() && wide(m.rd)) {
            return self.v(&aarch64::Movz { rd, ..m });
        }
        if let Some(m) = ssa.value(a).defining::<aarch64::Movn>().filter(|m| m.rd.num.is_none() && wide(m.rd)) {
            return self.v(&aarch64::Movn { rd, ..m });
        }
        if let Some(m) = ssa.value(a).defining::<aarch64::OrrImm>().filter(|m| m.rd.num.is_none() && wide(m.rd))
            && self.is_zero_reg(ctx, m.rn)
        {
            return self.v(&aarch64::OrrImm { rd, ..m });
        }
        self.v(&aarch64::AddImm { rn: a, rd, imm: Lo12::Imm(0), lsl12: false, ..Default::default() })
    }

    /// `v` 是零寄存器：入口块里不是第一个的 `!aarch64.x<31>` 参数
    pub(super) fn is_zero_reg(&self, ctx: &Context, v: ValueId) -> bool {
        let ssa = self.rw.ssa();
        if Gpr::from_type(ctx, ssa.value(v).ty()) != Ok(Gpr::x(R31)) {
            return false;
        }
        let entry = self.entry();
        ssa.block(entry).args().iter().copied().find(|&x| Gpr::from_type(ctx, ssa.value(x).ty()) == Ok(Gpr::x(R31))) != Some(v)
    }

    /// 浮点寄存器拷贝（`fmov`），结果为 `rd`
    pub(super) fn fmv_to(&mut self, a: ValueId, rd: Fpr) -> ValueId {
        if rd.size == FpSize::Q {
            // 整个 128 位：`mov vd.16b, vn.16b`（`orr`）
            return self.v(&aarch64::OrrV { rn: a, rm: a, rd: VBytes { q: true, num: rd.num }, ..Default::default() });
        }
        self.v(&aarch64::Fmov { rn: a, rd: FloatReg { size: rd.size, num: rd.num }, ..Default::default() })
    }

    // ---- 比较 ----

    // ---- 地址 ----

    /// 全局符号的地址（`adrp` + `add :lo12:`）
    pub(super) fn addr_of(&mut self, name: &str) -> ValueId {
        let sym = Symbol { name: name.into(), addend: 0 };
        let hi = self.v(&aarch64::Adrp { rd: XV, target: PcRel::Symbol(sym.clone()), ..Default::default() });
        self.v(&aarch64::AddImm { rn: hi, rd: XV, imm: Lo12::Symbol(sym), lsl12: false, ..Default::default() })
    }
}

impl<'s, 'a, W: Width> ISel<'s, 'a> for Emit<'_, 's, 'a, W> {
    type W32<'e>
        = Emit<'e, 's, 'a, Word>
    where
        Self: 'e;

    fn w32(&mut self) -> Emit<'_, 's, 'a, Word> {
        self.view()
    }


    fn replace(&mut self, op: OpId, with: &[ValueId]) {
        Cast::replace(self.rw, op, with);
    }

    fn replace_many(&mut self, op: OpId, parts: &[ValueId]) {
        Cast::replace_many(self.rw, op, parts);
    }

    /// 落空为 `fallthrough`，否则 `b`
    fn jump(&mut self, (dest, dest_args): Dest, fall: bool, at: At) {
        let rw = &mut *self.rw;
        if fall {
            rw.create_at(&aarch64::Fallthrough { dest, dest_args }, at);
        } else {
            rw.create_at(&aarch64::B { dest, dest_args, ..Default::default() }, at);
        }
    }

    /// `b.cond`（取反即条件码最低位取反）；寄存器非零为 `cbnz`，取反为 `cbz`
    fn cond_jump(&mut self, test: Test<ValueId>, negate: bool, (dest, dest_args): Dest, (fall, fall_args): Dest, at: At) {
        let rw = &mut *self.rw;
        match test {
            Test::Flags(flags, cond) => {
                let cond = Cond(if negate { cond ^ 1 } else { cond });
                rw.create_at(&aarch64::BCond { flags, cond, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
            Test::Nonzero(rt, low) if negate => {
                rw.create_at(&aarch64::Cbz { rt, wide: !low, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
            Test::Nonzero(rt, low) => {
                rw.create_at(&aarch64::Cbnz { rt, wide: !low, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
            Test::Bit(rt, bit) if negate => {
                rw.create_at(&aarch64::Tbz { rt, bit, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
            Test::Bit(rt, bit) => {
                rw.create_at(&aarch64::Tbnz { rt, bit, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
        }
    }


    /// `subs xzr, v, k` / `subs xzr, v, #k` / `adds xzr, v, #-k`
    fn cmp_at(&mut self, rn: ValueId, rhs: Result<ValueId, i64>, at: At) -> ValueId {
        let rw = &mut *self.rw;
        let rd = Gpr::x(R31);
        let cmp = match rhs {
            Ok(k) => rw.create_at(&aarch64::SubsShift { rn, rm: k, rd, shift: 0, amount: 0, ..Default::default() }, at),
            Err(k) if k >= 0 => rw.create_at(&aarch64::SubsImm { rn, rd, imm12: k as u16, lsl12: false, ..Default::default() }, at),
            Err(k) => rw.create_at(&aarch64::AddsImm { rn, rd, imm12: (-k) as u16, lsl12: false, ..Default::default() }, at),
        };
        rw.ssa().op(cmp).results()[1]
    }

    const FEATURES: Features = Features {
        saturating_fcvt: true,
        cvtf_w32: true,
        bit_test: true,
        zero_reg_sub: true,
    };
    const EQ: u8 = 0;
    const NE: u8 = 1;
    const LO: u8 = 3;

    fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.rw
    }

    fn ir(&self) -> &StaticSingleAssignment<'_> {
        self.rw.ssa()
    }

    /// llvm 值 `v` 在寄存器里的值（类型换成虚拟寄存器；`v` 已转换过时取转换后的）
    fn get(&mut self, v: ValueId) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let c = Class::of(ctx, self.rw.ssa().value(v).ty())?;
        let virt = c.virt(ctx);
        // 转换前已是同一类的物理寄存器（如一对寄存器里的零寄存器）：直接用，免得留下转不掉的 物理 → llvm → 虚拟
        if let Some(cast) = self.rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [input] = cast.inputs[..]
            && let (TypeData::Extended { name: a, .. }, TypeData::Extended { name: b, .. }) = (ctx.ty_data(self.rw.ssa().value(input).ty()), ctx.ty_data(virt))
            && (a == b
                || (c.is_vec() && Fpr::from_type(ctx, self.rw.ssa().value(input).ty()).is_ok_and(|f| f.size == FpSize::Q))
                // 虚拟的 w 寄存器（零扩展的取数 `ldrb` / `ldrh` / `ldr w`）：写 w 清零高 32 位，当 x 读就是零扩展的值
                || (matches!(c, Class::X(_)) && Gpr::from_type(ctx, self.rw.ssa().value(input).ty()).is_ok_and(|g| !g.wide && g.num.is_none())))
        {
            // 零寄存器（一对寄存器里为 0 的半边）不能原样交出去：`add_imm` / `subs_imm` / 取数存数的基址里 31 号是 SP
            if Gpr::from_type(ctx, self.rw.ssa().value(input).ty()).is_ok_and(|g| g.num == Some(R31)) {
                return Some(self.li(0));
            }
            return Some(input);
        }
        Some(Cast::to(self.rw, v, virt, self.at))
    }

    /// `i128` 值 `v` 的（低半，高半）：常量直接放进寄存器；已转换的取转换前的一对值；否则插一个一转二的转换
    /// （定义 `v` 的 op 转换后由 `ReconcileUnrealizedCasts` 接上）
    fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)> {
        let ctx = self.rw.ctx();
        if !is_wide(ctx, self.rw.ssa().value(v).ty()) {
            return None;
        }
        if let Some(k) = self.const_wide(v) {
            // 物化在常量 op 自己的位置（llvm-remat-constants 已把它放到循环外），不在用处：mulhi64 的魔数原来每圈重算
            // （mov + 3 × movk）。机器层 LICM 不提无 operand 的物化，只能在这里放对
            let here = self.at;
            if let Some(d) = self.rw.ssa().value(v).defining_op() {
                self.at = d;
            }
            let (lo, hi) = (k as i64, (k >> 64) as i64);
            let lo = if lo == 0 { self.zero() } else { self.li(lo) };
            let hi = if hi == 0 { self.zero() } else { self.li(hi) };
            self.at = here;
            return Some((lo, hi));
        }
        // 已转换的：两半可能有物理寄存器（零寄存器），直接用
        if let Some(c) = self.rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [lo, hi] = c.inputs[..]
            && Gpr::from_type(ctx, self.rw.ssa().value(lo).ty()).is_ok()
            && Gpr::from_type(ctx, self.rw.ssa().value(hi).ty()).is_ok()
        {
            return Some((lo, hi));
        }
        let g: Ty = XV.ty(ctx);
        let at = self.at;
        let p = Cast::to_many(self.rw, v, &[g.clone(), g], at);
        Some((p[0], p[1]))
    }

    /// 值 `v` 若是 `i128` 常量（`llvm.mlir.constant`），它的值
    fn const_wide(&self, v: ValueId) -> Option<i128> {
        let ctx = self.rw.ctx();
        let c = self.rw.ssa().value(v).defining::<mlirformat::dialects::llvm::ConstantOp>()?;
        if !is_wide(ctx, c.res) {
            return None;
        }
        if !matches!(ctx.attr_data(c.value), AttrData::Int { .. } | AttrData::WideInt { .. }) {
            return None;
        }
        // 按 128 位读（负数、超出 i128 的无符号写法都按 2^128 回绕）
        Some(ApInt::of_attr(ctx, c.value, ctx.int(128))?.signed())
    }

    /// 零寄存器
    fn zero(&mut self) -> ValueId {
        let ctx = self.rw.ctx();
        self.r31(ctx, 1)
    }

    /// 64 位加扩展来的值用带扩展的形式（`add x, x, w, sxtw`）
    /// 带扩展的形式里编号 31 的 `Rn` 是 `sp` 不是零寄存器：`a` 是零寄存器时不用（`neg` 即 `sub zr, ..`）
    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        if !self.is_zero_reg(ctx, a)
            && let Some((src, option)) = W::ext_src(ctx, self, b)
        {
            return self.v(&aarch64::AddExt { rn: a, rm: src, rd: XV, option, amount: 0, ..Default::default() });
        }
        if !self.is_zero_reg(ctx, b)
            && let Some((src, option)) = W::ext_src(ctx, self, a)
        {
            return self.v(&aarch64::AddExt { rn: b, rm: src, rd: XV, option, amount: 0, ..Default::default() });
        }
        // `a + (-x)`：`sub a, x`（取负没人用了，收尾删掉）
        if let Some(x) = self.negated(ctx, b, W::BITS == 64) {
            return self.v(&aarch64::SubShift { rn: a, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        if let Some(x) = self.negated(ctx, a, W::BITS == 64) {
            return self.v(&aarch64::SubShift { rn: b, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        if let Some((rm, shift, amount)) = self.shifted(b) {
            return self.v(&aarch64::AddShift { rn: a, rm, rd: self.xv(), shift, amount, ..Default::default() });
        }
        if let Some((rm, shift, amount)) = self.shifted(a) {
            return self.v(&aarch64::AddShift { rn: b, rm, rd: self.xv(), shift, amount, ..Default::default() });
        }
        self.v(&aarch64::AddShift { rn: a, rm: b, rd: self.xv(), shift: 0, amount: 0, ..Default::default() })
    }

    /// `a + c`（`c` 任意）
    fn add_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        self.add_imm_to(a, c, self.xv())
    }

    /// 带扩展的形式里编号 31 的 `Rn` 是 `sp`：`a` 是零寄存器（`neg`）时不用
    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        if !self.is_zero_reg(ctx, a)
            && let Some((src, option)) = W::ext_src(ctx, self, b)
        {
            return self.v(&aarch64::SubExt { rn: a, rm: src, rd: XV, option, amount: 0, ..Default::default() });
        }
        if let Some((rm, shift, amount)) = self.shifted(b) {
            return self.v(&aarch64::SubShift { rn: a, rm, rd: self.xv(), shift, amount, ..Default::default() });
        }
        self.v(&aarch64::SubShift { rn: a, rm: b, rd: self.xv(), shift: 0, amount: 0, ..Default::default() })
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        if let Some(x) = self.inverted(ctx, b) {
            return self.v(&aarch64::BicShift { rn: a, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        if let Some(x) = self.inverted(ctx, a) {
            return self.v(&aarch64::BicShift { rn: b, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        let (a, (b, shift, amount)) = match (self.shifted_logic(b), self.shifted_logic(a)) {
            (Some(s), _) => (a, s),
            (None, Some(s)) => (b, s),
            _ => (a, (b, 0, 0)),
        };
        self.v(&aarch64::AndShift { rn: a, rm: b, rd: self.xv(), shift, amount, ..Default::default() })
    }

    /// `a & imm`（`imm` 须能编码，见 [`logical_imm`]）。`a` 是只给它用的常量移位时合成位段提取（同 LLVM）：
    /// `(x >> k) & (2^n - 1)`（逻辑或算术右移，`k + n` 不超过位宽，掩码去掉了高位）→ `ubfx #k, #n`；
    /// `(x << k) & ((2^n - 1) << k)` → `ubfiz #k, #n`
    fn and_imm(&mut self, a: ValueId, imm: u64) -> ValueId {
        let bits = u32::from(W::BITS);
        let low = |m: u64| (m != 0 && (m & m.wrapping_add(1)) == 0).then(|| m.trailing_ones());
        if let Some((src, shift, k)) = self.shifted(a) {
            let k32 = u32::from(k);
            match shift {
                1 | 2 if let Some(n) = low(imm) && k32 + n <= bits => {
                    return self.v(&aarch64::Ubfm { rn: src, rd: self.xv(), immr: k, imms: (k32 + n - 1) as u8, ..Default::default() });
                }
                0 if imm.trailing_zeros() == k32 && let Some(n) = low(imm >> k32) && k32 + n <= bits => {
                    return self.v(&aarch64::Ubfm { rn: src, rd: self.xv(), immr: ((bits - k32) % bits) as u8, imms: (n - 1) as u8, ..Default::default() });
                }
                _ => {}
            }
        }
        // W 形式的 `and` 读的是只给它用的 64 位逻辑右移 `lsr x, #k`
        // （`k` ≥ 32，[`Self::shifted`] 不当 32 位移位认），掩码是低 `n` 位、`k + n` ≤ 64：一条 64 位 `ubfx x, x, #k, #n`
        // （结果只有低 `n` 位，W 的使用者照读）。libm rem_pio2 / exp 取指数 `lsr x, #52; and w, #0x7ff` → `ubfx`（同 LLVM）。
        // 移位还有别的使用者时照样从源取（移位留给它们；它们也合成了就没人用，最后删掉）
        if W::W32
            && let Some(n) = low(imm)
        {
            let val = self.rw.ssa().value(a);
            if let Some(b) = val.defining::<aarch64::Ubfm>()
                && b.rd.wide
                && b.rd.num.is_none()
                && b.imms == 63
                && b.immr >= 32
                && u32::from(b.immr) + n <= 64
            {
                return self.v(&aarch64::Ubfm { rn: b.rn, rd: XV, immr: b.immr, imms: (u32::from(b.immr) + n - 1) as u8, ..Default::default() });
            }
        }
        self.v(&aarch64::AndImm { rn: a, rd: self.xv(), imm, ..Default::default() })
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        // `(x & ~(2^n - 1)) | (y & (2^n - 1))`（两边都只给这里用）：`bfxil x, y, #0, #n`，一条
        // （同 LLVM 的位段插入；hex 解码把一个字节放进低 8 位：`and; ubfx; orr` → `bfxil`）
        {
            let bits = u32::from(W::BITS);
            let full = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let ssa = self.rw.ssa();
            let single = |v: ValueId| ssa.value(v).uses().len() == 1;
            // `v` 是 `y & (2^n - 1)`（`and #imm` 或 `ubfx #0, #n`）：（y，n）
            let low = |v: ValueId| -> Option<(ValueId, u32)> {
                if let Some(m) = ssa.value(v).defining::<aarch64::AndImm>()
                    && m.imm != 0
                    && (m.imm & m.imm.wrapping_add(1)) == 0
                {
                    return Some((m.rn, m.imm.trailing_ones()));
                }
                let u = ssa.value(v).defining::<aarch64::Ubfm>()?;
                (u.immr == 0).then(|| (u.rn, u32::from(u.imms) + 1))
            };
            // `v` 是 `x & ~(2^n - 1)`：（x，n）
            let high = |v: ValueId| -> Option<(ValueId, u32)> {
                let m = ssa.value(v).defining::<aarch64::AndImm>()?;
                let lowmask = !m.imm & full;
                (lowmask != 0 && (lowmask & lowmask.wrapping_add(1)) == 0).then(|| (m.rn, lowmask.trailing_ones()))
            };
            for (p, q) in [(a, b), (b, a)] {
                if let (Some((x, n)), Some((y, n2))) = (high(p), low(q))
                    && n == n2
                    && n < bits
                    && single(p)
                    && single(q)
                {
                    return self.v(&aarch64::Bfm { rd_in: x, rn: y, rd: self.xv(), immr: 0, imms: (n - 1) as u8, ..Default::default() });
                }
            }
        }
        if let Some(x) = self.inverted(ctx, b) {
            return self.v(&aarch64::OrnShift { rn: a, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        if let Some(x) = self.inverted(ctx, a) {
            return self.v(&aarch64::OrnShift { rn: b, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        let (a, (b, shift, amount)) = match (self.shifted_logic(b), self.shifted_logic(a)) {
            (Some(s), _) => (a, s),
            (None, Some(s)) => (b, s),
            _ => (a, (b, 0, 0)),
        };
        self.v(&aarch64::OrrShift { rn: a, rm: b, rd: self.xv(), shift, amount, ..Default::default() })
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        // 全 1：`mvn`（`orn rd, zr, a`），一条
        if self.is_ones(ctx, b) && !self.is_ones(ctx, a) {
            let z = self.zero();
            return self.v(&aarch64::OrnShift { rn: z, rm: a, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        if let Some(x) = self.inverted(ctx, b) {
            return self.v(&aarch64::EonShift { rn: a, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        if let Some(x) = self.inverted(ctx, a) {
            return self.v(&aarch64::EonShift { rn: b, rm: x, rd: self.xv(), shift: 0, amount: 0, ..Default::default() });
        }
        let (a, (b, shift, amount)) = match (self.shifted_logic(b), self.shifted_logic(a)) {
            (Some(s), _) => (a, s),
            (None, Some(s)) => (b, s),
            _ => (a, (b, 0, 0)),
        };
        self.v(&aarch64::EorShift { rn: a, rm: b, rd: self.xv(), shift, amount, ..Default::default() })
    }

    fn not(&mut self, a: ValueId) -> ValueId {
        let ones = Emit::li(self, -1);
        Emit::xor(self, a, ones)
    }

    /// `-a`
    fn neg(&mut self, a: ValueId) -> ValueId {
        let z = self.zero();
        self.sub(z, a)
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let z = self.zero();
        self.v(&aarch64::Madd { rn: a, rm: b, ra: z, rd: self.xv(), ..Default::default() })
    }

    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::Umulh { rn: a, rm: b, rd: GprX::default(), ..Default::default() })
    }

    fn mulhs(&mut self, a: ValueId, b: ValueId) -> Option<ValueId> {
        Some(self.v(&aarch64::Smulh { rn: a, rm: b, rd: GprX::default(), ..Default::default() }))
    }

    /// `asr hi, lo, #63`（`sbfm #63, #63`）
    fn sign_of(&self, hi: ValueId, lo: ValueId) -> bool {
        self.rw.ssa().value(hi).defining::<aarch64::Sbfm>().is_some_and(|s| s.rn == lo && s.immr == 63 && s.imms == 63)
    }

    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        self.v(&aarch64::Madd { rn: a, rm: b, ra: c, rd: self.xv(), ..Default::default() })
    }


    /// `and x, #2^k` 的第 k 位；`lsr x, #(宽 - 1)`（`ubfm x, #63, #63` / W 的 `#31, #31`）的最高位
    /// `sub #d`，或 `add` 负的立即数
    fn minus_imm(&self, v: ValueId) -> Option<(ValueId, i64)> {
        let val = self.rw.ssa().value(v);
        if let Some(s) = val.defining::<aarch64::SubImm>().filter(|s| !s.lsl12) {
            return Some((s.rn, i64::from(s.imm12)));
        }
        let a = val.defining::<aarch64::AddImm>().filter(|a| !a.lsl12)?;
        match a.imm {
            Lo12::Imm(k) if k < 0 => Some((a.rn, -k)),
            _ => None,
        }
    }

    fn single_bit(&self, x: ValueId) -> Option<(ValueId, u8)> {
        let val = self.rw.ssa().value(x);
        if let Some(a) = val.defining::<aarch64::AndImm>()
            && a.imm.is_power_of_two()
        {
            return Some((a.rn, a.imm.trailing_zeros() as u8));
        }
        let u = val.defining::<aarch64::Ubfm>()?;
        let top = if u.rd.wide { 63 } else { 31 };
        (u.immr == top && u.imms == top).then_some((u.rn, top))
    }

    /// i32 及更窄的值高位不定义（SPEC 12.20.1，同 LLVM）
    type HighBits = AnyExt;

    /// 零扩展的取数（`ldrb` / `ldrh` / `ldr w`）、符号扩展到 x 的取数（`ldrsb` / `ldrsh` / `ldrsw`），见 `mem.rs` 的 Load
    fn known_bits(&self, v: ValueId) -> KnownBits {
        let v = self.rw.ssa().value(v);
        let x_reg = |r: aarch64::DataReg| matches!(r, aarch64::DataReg::Gpr(g) if g.wide);
        if v.defining::<aarch64::Ldrb>().is_some() || v.defining::<aarch64::LdrbReg>().is_some() {
            return KnownBits::zext_from(8);
        }
        if v.defining::<aarch64::LdarB>().is_some() {
            return KnownBits::zext_from(8);
        }
        if v.defining::<aarch64::LdarH>().is_some() {
            return KnownBits::zext_from(16);
        }
        if v.defining::<aarch64::LdarW>().is_some() {
            return KnownBits::zext_from(32);
        }
        if v.defining::<aarch64::Ldrh>().is_some() || v.defining::<aarch64::LdrhReg>().is_some() {
            return KnownBits::zext_from(16);
        }
        if v.defining::<aarch64::Ldr>().is_some_and(|l| matches!(l.rt, aarch64::DataReg::Gpr(g) if !g.wide)) || v.defining::<aarch64::LdrReg>().is_some_and(|l| matches!(l.rt, aarch64::DataReg::Gpr(g) if !g.wide)) {
            return KnownBits::zext_from(32);
        }
        if v.defining::<aarch64::Ldrsb>().is_some_and(|l| x_reg(l.rt)) || v.defining::<aarch64::LdrsbReg>().is_some_and(|l| x_reg(l.rt)) {
            return KnownBits::sext_from(8);
        }
        if v.defining::<aarch64::Ldrsh>().is_some_and(|l| x_reg(l.rt)) || v.defining::<aarch64::LdrshReg>().is_some_and(|l| x_reg(l.rt)) {
            return KnownBits::sext_from(16);
        }
        if v.defining::<aarch64::Ldrsw>().is_some() || v.defining::<aarch64::LdrswReg>().is_some() {
            return KnownBits::sext_from(32);
        }
        // `sxtb` / `sxth` / `sxtw`（X 形式的 `sbfm x, #0, #k`）出来的也算
        if let Some(s) = v.defining::<aarch64::Sbfm>()
            && s.immr == 0
            && s.rd.wide
        {
            return KnownBits::sext_from(s.imms + 1);
        }
        KnownBits::UNKNOWN
    }

    /// `msub`
    fn mul_sub(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        self.v(&aarch64::Msub { rn: a, rm: b, ra: c, rd: self.xv(), ..Default::default() })
    }


    fn shl(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&aarch64::Ubfm { rn: a, rd: self.xv(), immr: (self.bits() - s) % self.bits(), imms: self.bits() - 1 - s, ..Default::default() })
    }

    /// 逻辑右移常量位
    fn lshr(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        // （原 UBFX64）W 形式右移 64 位的 `lsr x, #k`（`k` ≥ 32）：一条 `lsr x, #(k + s)`（结果不到 32 位）。
        // libm exp 的 `lsr x, #32; lsr w, #31` → `lsr x, #63`（同 LLVM）
        if W::W32 {
            let val = self.rw.ssa().value(a);
            if let Some(b) = val.defining::<aarch64::Ubfm>()
                && b.rd.wide
                && b.rd.num.is_none()
                && b.imms == 63
                && b.immr >= 32
                && u32::from(b.immr) + u32::from(s) < 64
            {
                return self.v(&aarch64::Ubfm { rn: b.rn, rd: XV, immr: b.immr + s, imms: 63, ..Default::default() });
            }
        }
        self.v(&aarch64::Ubfm { rn: a, rd: self.xv(), immr: s, imms: self.bits() - 1, ..Default::default() })
    }

    /// 算术右移常量位
    fn ashr(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&aarch64::Sbfm { rn: a, rd: self.xv(), immr: s, imms: self.bits() - 1, ..Default::default() })
    }

    fn shl_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        let s = self.shift_amount(s);
        self.v(&aarch64::Lslv { rn: a, rm: s, rd: self.xv(), ..Default::default() })
    }

    fn lshr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        let s = self.shift_amount(s);
        self.v(&aarch64::Lsrv { rn: a, rm: s, rd: self.xv(), ..Default::default() })
    }

    fn ashr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        let s = self.shift_amount(s);
        self.v(&aarch64::Asrv { rn: a, rm: s, rd: self.xv(), ..Default::default() })
    }

    /// 低 `w` 位符号扩展到 64 位
    fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        if w >= 64 {
            return a;
        }
        self.v(&aarch64::Sbfm { rn: a, rd: XV, immr: 0, imms: (w - 1) as u8, ..Default::default() })
    }

    /// 低 `w` 位零扩展到 64 位
    fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        if w >= 64 {
            return a;
        }
        self.v(&aarch64::Ubfm { rn: a, rd: XV, immr: 0, imms: (w - 1) as u8, ..Default::default() })
    }

    fn clz(&mut self, a: ValueId) -> ValueId {
        self.v(&aarch64::Clz { rn: a, rd: self.xv(), ..Default::default() })
    }

    /// `rbit` + `clz`
    fn ctz(&mut self, a: ValueId) -> ValueId {
        let r = self.v(&aarch64::Rbit { rn: a, rd: self.xv(), ..Default::default() });
        self.v(&aarch64::Clz { rn: r, rd: self.xv(), ..Default::default() })
    }




    /// 物理寄存器（零寄存器等）拷进虚拟寄存器
    fn to_virt(&mut self, x: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        match Gpr::from_type(ctx, self.rw.ssa().value(x).ty()) {
            Ok(g) if g.num.is_some() => self.mv_to(ctx, x, XV),
            _ => x,
        }
    }

    /// `cbnz`
    fn branch_test(&mut self, c: ValueId) -> crate::behaviors::Test<ValueId> {
        crate::behaviors::Test::Nonzero(c, false)
    }

    fn reverse(&mut self, a: ValueId, bytes: bool) -> Option<ValueId> {
        Some(if bytes {
            self.v(&aarch64::Rev { rn: a, rd: self.xv(), ..Default::default() })
        } else {
            self.v(&aarch64::Rbit { rn: a, rd: self.xv(), ..Default::default() })
        })
    }


    /// `cmp a, b`，返回标志
    fn cmp(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.flags(&aarch64::SubsShift { rn: a, rm: b, rd: self.zr(), shift: 0, amount: 0, ..Default::default() })
    }

    /// `cmp a, #0`（`subs zr, a, #0`，同 LLVM；不用 `cmp a, xzr`：分配前的 `sink_sub_into_cmp` 只认立即数 0，把前面的
    /// `sub r, a, #k` 合成 `subs`——bsearch 倒数计数每圈的 `sub x6, x6, #4 … cmp x6, xzr; b.ne`，LLVM 一条 `adds; b.ne`）
    fn test(&mut self, a: ValueId) -> ValueId {
        Emit::cmp_imm(self, a, 0)
    }

    /// 条件成立为 1，否则 0（`cset`）
    fn setcc(&mut self, flags: ValueId, cond: u8) -> ValueId {
        let z = self.zero();
        self.v(&aarch64::Csinc { rn: z, rm: z, flags, rd: self.xv(), cond: Cond(cond ^ 1), ..Default::default() })
    }

    /// 一边是全 1（`mov #-1` 即 `movn #0`）时 `csinv rd, 另一边, zr`（同 LLVM，省掉物化全 1）
    fn select(&mut self, flags: ValueId, cc: u8, t: ValueId, f: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        let ones = |e: &Self, v: ValueId| {
            e.rw.ssa().value(v).defining::<aarch64::Movn>().is_some_and(|m| m.imm16 == 0 && m.hw == 0 && m.rd.num.is_none() && (m.rd.wide || W::BITS == 32))
        };
        if ones(self, t) && !ones(self, f) {
            let z = self.zero();
            return self.v(&aarch64::Csinv { rn: f, rm: z, flags, rd: self.xv(), cond: Cond(cc ^ 1), ..Default::default() });
        }
        if ones(self, f) && !ones(self, t) {
            let z = self.zero();
            return self.v(&aarch64::Csinv { rn: t, rm: z, flags, rd: self.xv(), cond: Cond(cc), ..Default::default() });
        }
        // 常量操作数不先装寄存器——0 用零寄存器；相差 1 的两个常量
        // （K / K + 1）出 `csinc`（`select c, 1, 0` 即 `cset`、`select c, 0, 1` 即 `cset` 取反，K 为 0 时一个寄存器都不用）。
        // kern::regex 每字节的 `mov x1, #0; csel w2, w2, w1` 与 `mov x1, #1; mov x2, #2; csel x24, x1, x2`
        let k = |e: &Self, v: ValueId| -> Option<i64> {
            if e.is_zero_reg(ctx, v) {
                return Some(0);
            }
            e.rw.ssa().value(v).defining::<aarch64::Movz>().filter(|m| m.rd.num.is_none() && (m.rd.wide || W::BITS == 32)).map(|m| i64::from(m.imm16) << (16 * u32::from(m.hw)))
        };
        let zr = |e: &mut Self, v: ValueId| if k(e, v) == Some(0) { e.zero() } else { v };
        match (k(self, t), k(self, f)) {
            // f = t + 1：成立取 t，不成立取 t + 1
            (Some(a), Some(b)) if b == a.wrapping_add(1) => {
                let r = zr(self, t);
                return self.v(&aarch64::Csinc { rn: r, rm: r, flags, rd: self.xv(), cond: Cond(cc), ..Default::default() });
            }
            // t = f + 1：条件取反
            (Some(a), Some(b)) if a == b.wrapping_add(1) => {
                let r = zr(self, f);
                return self.v(&aarch64::Csinc { rn: r, rm: r, flags, rd: self.xv(), cond: Cond(cc ^ 1), ..Default::default() });
            }
            (Some(0), _) | (_, Some(0)) => {
                let (t, f) = (zr(self, t), zr(self, f));
                return self.v(&aarch64::Csel { rn: t, rm: f, flags, rd: self.xv(), cond: Cond(cc), ..Default::default() });
            }
            _ => {}
        }
        self.v(&aarch64::Csel { rn: t, rm: f, flags, rd: self.xv(), cond: Cond(cc), ..Default::default() })
    }

    fn cc(p: ICmpPredicate) -> u8 {
        match p {
            ICmpPredicate::Eq => 0,
            ICmpPredicate::Ne => 1,
            ICmpPredicate::Uge => 2,
            ICmpPredicate::Ult => 3,
            ICmpPredicate::Ugt => 8,
            ICmpPredicate::Ule => 9,
            ICmpPredicate::Sge => 10,
            ICmpPredicate::Slt => 11,
            ICmpPredicate::Sgt => 12,
            ICmpPredicate::Sle => 13,
        }
    }

    type MemKind = Class;
    type Addr = super::mem::MemAddr;

    fn atomic_fence(&mut self, o: mlirformat::dialects::llvm::AtomicOrdering) {
        let _ = o;
        super::mem::dmb(&mut self.view::<Full>());
    }

    fn rmw_supported(bin: mlirformat::dialects::llvm::AtomicBinOp) -> bool {
        use mlirformat::dialects::llvm::AtomicBinOp as B;
        matches!(bin, B::Xchg | B::Add | B::Sub | B::And | B::Or | B::Xor)
    }

    fn atomic_rmw(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicRMWOp) -> bool {
        super::atomic::atomic_rmw(&mut *self.rw, op, r)
    }

    fn cmpxchg(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicCmpXchgOp) -> bool {
        super::atomic::cmpxchg(&mut *self.rw, op, r)
    }

    fn mem_kind(ctx: &Context, t: Ty, _load: bool) -> Option<Class> {
        super::mem::mem_kind(ctx, t)
    }

    fn symbol_addr(&mut self, name: &str) -> ValueId {
        self.view::<Full>().addr_of(name)
    }

    /// 线程局部量的地址由 `threadlocal.address` 那条规则生成（TLS 序列）
    fn addr_of_skip(&self, op: OpId) -> bool {
        let ssa = self.rw.ssa();
        let uses = ssa.value(ssa.op(op).results()[0]).uses();
        !uses.is_empty() && uses.iter().all(|u| ssa.op(u.op).is::<mlirformat::dialects::llvm::ThreadlocalAddressOp>())
    }

    fn word_kind() -> Class {
        Class::X(64)
    }


    fn load_sext_only(&self, op: OpId) -> bool {
        super::mem::only_sext(self.rw, op)
    }

    fn addr(&mut self, p: ValueId, k: Class) -> super::mem::MemAddr {
        let ctx = self.rw.ctx();
        super::mem::mem_addr(ctx, &self.view::<Full>(), p, k)
    }

    /// 偏移不是宽度的倍数时编码层自己用不缩放的（`ldur` 一类，偏移都很小）
    fn addr_imm(&mut self, p: ValueId, off: i32) -> super::mem::MemAddr {
        super::mem::MemAddr::Imm(p, aarch64::Lo12::Imm(off.into()))
    }

    fn load(&mut self, k: Class, a: &super::mem::MemAddr, sext: bool) -> ValueId {
        super::mem::mem_load(&mut self.view::<Full>(), k, a.clone(), sext)
    }

    fn store(&mut self, k: Class, a: &super::mem::MemAddr, v: ValueId) {
        super::mem::mem_store(&mut self.view::<Full>(), k, a.clone(), v);
    }

    fn load_ordered(&mut self, k: Class, p: ValueId, o: Option<AtomicOrdering>, sext: bool) -> Option<ValueId> {
        super::mem::load_acquire(&mut self.view::<Full>(), k, p, o, sext)
    }

    fn store_ordered(&mut self, k: Class, p: ValueId, o: Option<AtomicOrdering>, v: ValueId) -> bool {
        super::mem::store_release(&mut self.view::<Full>(), k, p, o, v)
    }

    fn mem_fence(&mut self, o: Option<AtomicOrdering>, _scope: Option<Attr>, load: bool, after: bool) {
        super::mem::mem_fence(&mut self.view::<Full>(), o, load, after);
    }

    fn funnel(&mut self, f: &crate::behaviors::Funnel) -> Option<ValueId> {
        self.view::<Full>().funnel_fast(f)
    }

    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>> {
        let ctx = self.rw.ctx();
        let rets: Vec<Class> = rets.iter().map(|r| match r {
            Ret::X64 => Class::X(64),
            Ret::F32 => Class::F32,
            Ret::F64 => Class::F64,
        }).collect();
        emit_call(ctx, &mut self.view::<Full>(), Ok(name), args, &Conv::<Aapcs64>::default(), &rets)
    }

    /// llvm 值 `v` 若是整数常量，按其位宽规范化后的值

    fn li(&mut self, v: i64) -> ValueId {
        W::li(self, v)
    }

    fn arith_flags(&mut self, a: ValueId, b: Result<ValueId, i64>, sub: bool) -> Option<(ValueId, ValueId)> {
        let k = match b {
            Ok(b) => return Some(self.add_flags(a, b, sub)),
            Err(k) => k,
        };
        let (imm12, rd) = (u16::try_from(k.unsigned_abs()).ok().filter(|&i| i < 4096)?, self.xv());
        // 加负数即减它的相反数：V 相同（C 不同，见 `imm_flags`）
        let n = if sub == (k >= 0) {
            self.rw.create(&aarch64::SubsImm { rn: a, rd, imm12, lsl12: false, ..Default::default() }, self.at)
        } else {
            self.rw.create(&aarch64::AddsImm { rn: a, rd, imm12, lsl12: false, ..Default::default() }, self.at)
        };
        let op = self.rw.ssa().op(n);
        Some((op.results()[0], op.results()[1]))
    }

    /// 负立即数要换成反过来的运算，进位就不对了
    fn imm_flags(k: i64, signed: bool) -> bool {
        Self::imm_arith(k) && (signed || k >= 0)
    }

    /// 有符号看 V（`vs`）；无符号加看进位（`hs`）、减看借位（`lo`）
    fn overflow_cc(signed: bool, sub: bool) -> Option<u8> {
        Some(match (signed, sub) {
            (true, _) => 6,
            (false, false) => Self::cc(ICmpPredicate::Uge),
            (false, true) => Self::cc(ICmpPredicate::Ult),
        })
    }

    /// `cmp a, #c`（`c` 放不进立即数时先放进寄存器），返回标志
    fn cmp_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        if (0..4096).contains(&c) {
            return self.flags(&aarch64::SubsImm { rn: a, rd: self.zr(), imm12: c as u16, lsl12: false, ..Default::default() });
        }
        if (-4095..0).contains(&c) {
            return self.flags(&aarch64::AddsImm { rn: a, rd: self.zr(), imm12: (-c) as u16, lsl12: false, ..Default::default() });
        }
        // 低 12 位为 0、高位放得进 12 位的用移位立即数 `cmp a, #k, lsl #12`，不先把常量放进
        // 寄存器（map get 扫描循环每圈的 `mov x15, #0x100000`；同 LLVM）
        if c != 0 && c.unsigned_abs() & 0xfff == 0 && c.unsigned_abs() >> 12 < 4096 {
            let imm12 = (c.unsigned_abs() >> 12) as u16;
            return if c > 0 {
                self.flags(&aarch64::SubsImm { rn: a, rd: self.zr(), imm12, lsl12: true, ..Default::default() })
            } else {
                self.flags(&aarch64::AddsImm { rn: a, rd: self.zr(), imm12, lsl12: true, ..Default::default() })
            };
        }
        let k = self.li(c);
        self.cmp(a, k)
    }


    fn width_of(ctx: &Context, t: Ty) -> Option<u32> {
        Class::of(ctx, t).and_then(Class::width)
    }


    fn layout_ty(ctx: &Context, t: Ty) -> Option<LlvmTy> {
        LlvmTy::of(ctx, t)
    }

    /// `add x, x, w, lsl #s`（元素大小是不到 64 的 2 的幂），否则乘加
    fn gep_index(&mut self, acc: ValueId, v: ValueId, scale: i64) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let mut e = self.view::<Full>();
        let x = e.get(v)?;
        // 窄下标的高位不定义：按 LLVM 语义符号扩展到 64 位（`sxtw` 由 `add_lsl` 折成 `add x, x, w, sxtw #s`）
        let x = match Self::width_of(ctx, e.rw.ssa().value(v).ty()) {
            Some(w) if w < 64 => e.sext(x, w),
            _ => x,
        };
        Some(match scale {
            s if s > 0 && (s as u64).is_power_of_two() && s < 1 << 6 => e.add_lsl(ctx, acc, x, s.trailing_zeros() as u8),
            // 负的 2 的幂（倒着走的指针 `p - i * 16`）：`sub x, base, x, lsl #4`（同 LLVM），不装常量再乘
            s if s < 0 && s.unsigned_abs().is_power_of_two() && s.unsigned_abs() < 1 << 6 => e.sub_lsl(ctx, acc, x, s.unsigned_abs().trailing_zeros() as u8),
            // 拆得成移位加减的常量不用乘法；其余与基址合成一条 `madd`（同 LLVM）
            s => match MulImm::of(s, 64) {
                Some(m) => {
                    let z = e.mul_imm(x, m);
                    e.add(acc, z)
                }
                None => {
                    let k = e.li(s);
                    e.mul_add(x, k, acc)
                }
            },
        })
    }

    fn imm_arith(k: i64) -> bool {
        k.unsigned_abs() < 4096
    }

    /// 还认移位的 12 位立即数（`cmp x, #k, lsl #12`）
    fn imm_cmp(k: i64) -> bool {
        Self::imm_arith(k) || k != 0 && k.unsigned_abs() & 0xfff == 0 && k.unsigned_abs() >> 12 < 4096
    }

    fn imm_logic(k: i64) -> bool {
        logical_imm(k as u64)
    }

    fn or_imm(&mut self, a: ValueId, k: i64) -> ValueId {
        self.v(&aarch64::OrrImm { rn: a, rd: self.xv(), imm: k as u64, ..Default::default() })
    }

    fn xor_imm(&mut self, a: ValueId, k: i64) -> ValueId {
        self.v(&aarch64::EorImm { rn: a, rd: self.xv(), imm: k as u64, ..Default::default() })
    }

    /// `sdiv` / `udiv`；余数 a - (a / b) * b（`msub`）
    fn divrem(&mut self, signed: bool, rem: bool, a: ValueId, b: ValueId) -> ValueId {
        let q = if signed {
            self.v(&aarch64::Sdiv { rn: a, rm: b, rd: self.xv(), ..Default::default() })
        } else {
            self.v(&aarch64::Udiv { rn: a, rm: b, rd: self.xv(), ..Default::default() })
        };
        if !rem {
            return q;
        }
        self.v(&aarch64::Msub { rn: q, rm: b, ra: a, rd: self.xv(), ..Default::default() })
    }


}
