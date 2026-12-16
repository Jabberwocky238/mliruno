//! 128 位向量的选指令规则（NEON）。不是 pass。
//!
//! - 值的约定：`vector<16xi8>` / `<8xi16>` / `<4xi32>` / `<2xi64>` / `<4xf32>` / `<2xf64>` 放一个 `q` 寄存器。
//!   `i1` 向量（比较的结果）每道展开成全 0 / 全 1，道宽 = 128 / 道数，正好是比较的操作数的道宽，可直接作 `select` 的掩码；
//!   内存里的 `i1` 向量是按位压紧的，不做存取（见 `mem.rs`）。排列由各指令自己定（`v0.4s` …），寄存器的类型只说是向量。
//! - 整数：`add` / `sub` / `mul`（`i64` 两道各用标量 `mul`）/ `and` / `orr` / `eor`；移位用 `ushl` / `sshl`（移位量为负即右移），
//!   所以移位量可以是变量；`smax` 等 `i64` 用比较 + 合并。
//! - 比较：`cmeq` / `cmgt` / `cmge` / `cmhi` / `cmhs`，`ne` 取反，小于对调两个操作数；
//!   浮点 `fcmeq` / `fcmge` / `fcmgt`（无序为假），其余谓词由它们取反、相或拼成（同 LLVM）。
//! - 浮点：`fadd` 等；`fmuladd` 先乘后加；整数 ⇄ 浮点同宽转换 `scvtf` / `ucvtf` / `fcvtzs` / `fcvtzu`。
//! - `select`：`(t & m) | (f & ~m)`（`and` + `bic` + `orr`）；条件是标量 `i1` 时先铺满。
//! - 常量：两个 64 位的半各 `fmov d, x`，再 `zip1 .2d` 拼起来；全 0 只装一次。
//! - 铺满：`fmov` 进第 0 道后与自身 `zip1`，道宽逐次翻倍到 64 位。
//! - 取一道（常量下标）：`ext` 把它挪到第 0 道，浮点就是结果，整数再 `fmov` 到通用寄存器并按值的约定符号扩展（`i1` 取最低位）。
//! - 放一道（常量下标）：铺满后按常量掩码合并。`shufflevector`：两个源各 `tbl` 一次（另一个源的字节下标越界取 0）再相或。
//!
//! - 加宽：`zext` / `sext`(shufflevector 取低半 / 高半) → `ushll{2}` / `sshll{2}`（道宽 8 / 16 / 32）；加宽乘：两边都是它（同一半、同符号）的乘 → `umull{2}` / `smull{2}`，再加上累加 → `umlal{2}` / `smlal{2}`；加上一个加宽值 → `uaddw{2}` / `saddw{2}`；
//!   `<4 x i32>` 取偶 / 奇道 → `uzp1` / `uzp2`，`<2 x i64>` 交换 / 拼接、取高半 → `ext #8`。
//!
//! - 短向量（不到 128 位，放寄存器低位；SPEC 12.20）：读写按位宽用 h / s / d；`zext` / `sext` 逐级 `ushll` / `sshll`，`trunc` 逐级 `xtn`。
//! - 归约 `llvm.intr.vector.reduce.{add,mul,and,or,xor,smax,smin,umax,umin}`：`ext` 两两折半后取第 0 道。
//!
//! 动态下标、宽于 128 位的向量都不做（规则不匹配，最后报"没能转换"）。

use crate::behaviors::IselExp;
use alloc::vec::Vec;

use mlircontext::{Attribute, Const, OpId, Type, ValueId};
use mlirformat::{RShift, UImm};
use mlirformat::dialects::aarch64::{self, FpSize, Fpr, Gpr, VBytes, VReg, VRegF, VSize};
use mlirformat::dialects::llvm::{self, FCmpPredicate, ICmpPredicate};

use crate::behaviors::Isel as _;
use super::super::Cast;
use super::emit::{Class, Emit, XV, is_mask};
use crate::{Rewriter, Rule, RuleTable};

/// 32 位虚拟通用寄存器
const WV: Gpr = Gpr { wide: false, num: None };
/// 128 位按字节的虚拟向量寄存器
const VB: VBytes = VBytes::Q;

/// 向量类型的（道宽, 浮点道）；不是 128 位向量为 `None`
fn lanes(t: &Type<'_>) -> Option<(u32, bool)> {
    match Class::of(t)? {
        Class::V { lane, float, bits: 128 } => Some((lane, float)),
        _ => None,
    }
}

/// 道数
const fn count(lane: u32) -> u32 {
    128 / lane
}

/// 道宽的元素大小
fn vsize(lane: u32) -> VSize {
    VSize::from_bits(lane).expect("道宽是 8 / 16 / 32 / 64")
}

/// 整数运算的 128 位虚拟寄存器（道宽 `lane`）
fn vq(lane: u32) -> VReg {
    VReg::q(vsize(lane))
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

/// 通用寄存器 `x` 的低 64 位（`wide`）或低 32 位放进向量寄存器的第 0 道，其余清零
fn to_vec(e: &mut Emit<'_, '_, '_>, x: ValueId, wide: bool) -> ValueId {
    let size = if wide { FpSize::D } else { FpSize::S };
    e.v(&aarch64::FmovToFp { rn: x, rd: Fpr { size, num: None }, wide })
}

/// `zip1`：两个源低半的各道交错
fn zip1(e: &mut Emit<'_, '_, '_>, lane: u32, a: ValueId, b: ValueId) -> ValueId {
    e.v(&aarch64::Zip1V { rn: a, rm: b, rd: vq(lane), ..Default::default() })
}

/// 两个 64 位的值拼成 128 位（`a` 在低半）：`zip1 v.2d`；`b` 是 `fcvtn` 的结果时直接 `fcvtn2` 写进高半（同 LLVM 把两半
/// `fptrunc <2 x f64>` 拼成四道，省掉一条）。`fptrunc` 先转换时，`b` 是包着 `fcvtn` 结果的
/// `unrealized_conversion_cast`（给还没转换的 shuffle 用）：剥掉再认
fn concat_halves(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId) -> ValueId {
    let ssa = e.rw.ssa();
    let mut v = b;
    while let Some(d) = ssa.value(v).defining_op()
        && ssa.op(d).is::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
        && let [x] = ssa.op(d).operands()
    {
        v = *x;
    }
    if let Some(n) = ssa.value(v).defining::<aarch64::FcvtnV2d>() {
        return e.v(&aarch64::Fcvtn2V4s { lo: a, rn: n.rn, rd: aarch64::V4s { num: None }, ..Default::default() });
    }
    zip1(e, 64, a, b)
}

/// 128 位常量装进向量寄存器
fn const128(e: &mut Emit<'_, '_, '_>, bits: u128) -> ValueId {
    // 各字节相同（含全 0）：`movi v.16b, #b` 一条；各 32 位元素相同且小于 256：`movi v.4s, #k` 一条（同 LLVM 用 MOVI 装
    // splat 常量）。一条装出的常量寄存器分配可在用处重装（aarch64 remat_op），不从一个共用的常量寄存器逐个拷到各累加器的初值
    let b0 = bits as u8;
    if bits == u128::from_ne_bytes([b0; 16]) {
        return e.v(&aarch64::MoviB { imm: mlirformat::UImm(u32::from(b0)), rd: aarch64::VBytes { q: true, num: None }, ..Default::default() });
    }
    let w0 = bits as u32;
    if w0 < 256 && (0..4).all(|k| (bits >> (32 * k)) as u32 == w0) {
        return e.v(&aarch64::MoviS { imm: mlirformat::UImm(w0), rd: aarch64::V4s::default(), ..Default::default() });
    }
    // 低 64 位是 0 时直接从零寄存器搬（`fmov d, xzr` 一条，不先 `mov x, #0`）：一条装得出的常量寄存器分配可以在用处重装
    // （aarch64 remat_op；分配前边上重装共用的零初值，kern::ops::bounds 16 个向量累加器）
    let lo = if bits as u64 == 0 { e.zero() } else { e.li(bits as u64 as i64) };
    let lo = to_vec(e, lo, true);
    let hi = (bits >> 64) as u64;
    if hi == 0 {
        return lo;
    }
    let hi = if hi == bits as u64 { lo } else {
        let h = e.li(hi as i64);
        to_vec(e, h, true)
    };
    zip1(e, 64, lo, hi)
}

/// 按位取反
fn not(e: &mut Emit<'_, '_, '_>, a: ValueId) -> ValueId {
    e.v(&aarch64::NotV { rn: a, rd: VB, ..Default::default() })
}

fn and(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId) -> ValueId {
    e.v(&aarch64::AndV { rn: a, rm: b, rd: VB, ..Default::default() })
}

fn or(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId) -> ValueId {
    e.v(&aarch64::OrrV { rn: a, rm: b, rd: VB, ..Default::default() })
}

/// `(t & m) | (f & ~m)`
fn blend(e: &mut Emit<'_, '_, '_>, m: ValueId, t: ValueId, f: ValueId) -> ValueId {
    let a = and(e, t, m);
    let b = e.v(&aarch64::BicV { rn: f, rm: m, rd: VB, ..Default::default() });
    or(e, a, b)
}

/// `v` 是铺满出来的（`dup`，各道相同）
fn is_dup(e: &Emit<'_, '_, '_>, v: ValueId) -> bool {
    let val = e.rw.ssa().value(v);
    val.defining::<aarch64::DupLane16b>().is_some()
        || val.defining::<aarch64::DupLane8h>().is_some()
        || val.defining::<aarch64::DupLane4s>().is_some()
        || val.defining::<aarch64::DupLane2d>().is_some()
        || val.defining::<aarch64::DupGpr16b>().is_some()
        || val.defining::<aarch64::DupGpr8h>().is_some()
        || val.defining::<aarch64::DupGpr4s>().is_some()
        || val.defining::<aarch64::DupGpr2d>().is_some()
        || val.defining::<aarch64::MoviB>().is_some()
        || val.defining::<aarch64::MoviS>().is_some()
}

/// `v`（已转换）是各道相同的常量 `k` 铺满的（`dup v.T, w` 的源是常量：还没转的 llvm 常量，或 `movz`）
fn dup_const(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<u64> {
    let ssa = e.rw.ssa();
    let val = ssa.value(v);
    // 两个常量铺满的按位与（Rust 的向量移位先把移位量与上道宽 - 1）
    if let Some(a) = val.defining::<aarch64::AndV>() {
        return Some(dup_const(e, a.rn)? & dup_const(e, a.rm)?);
    }
    // `movi`（splat 里一条装出的小常量）：各道的值
    if let Some(m) = val.defining::<aarch64::MoviB>() {
        return Some(u64::from(m.imm.0));
    }
    if let Some(m) = val.defining::<aarch64::MoviS>() {
        return Some(u64::from(m.imm.0));
    }
    let rn = val.defining::<aarch64::DupGpr16b>().map(|d| d.rn)
        .or_else(|| val.defining::<aarch64::DupGpr8h>().map(|d| d.rn))
        .or_else(|| val.defining::<aarch64::DupGpr4s>().map(|d| d.rn))
        .or_else(|| val.defining::<aarch64::DupGpr2d>().map(|d| d.rn))?;
    if let Some(m) = ssa.value(rn).defining::<aarch64::Movz>() {
        return Some(u64::from(m.imm16) << (16 * u32::from(m.hw)));
    }
    let c = ssa.value(rn).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()?;
    let [x] = c.inputs[..] else { return None };
    e.const_int(x).map(i64::cast_unsigned)
}

/// 第 `i` 道（向量寄存器里，道宽 `lane`）铺满各道：`dup v.T, v.Ts[i]`（同 LLVM 的 DUP (element)）
fn dup_lane(e: &mut Emit<'_, '_, '_>, v: ValueId, lane: u32, i: u32) -> ValueId {
    match lane {
        8 => e.v(&aarch64::DupLane16b { rn: v, index: UImm::<4>(i), rd: aarch64::V16b::default(), ..Default::default() }),
        16 => e.v(&aarch64::DupLane8h { rn: v, index: UImm::<3>(i), rd: aarch64::V8h::default(), ..Default::default() }),
        32 => e.v(&aarch64::DupLane4s { rn: v, index: UImm::<2>(i), rd: aarch64::V4s::default(), ..Default::default() }),
        _ => e.v(&aarch64::DupLane2d { rn: v, index: UImm::<1>(i), rd: aarch64::V2d::default(), ..Default::default() }),
    }
}

/// 标量（按值的约定：整数在通用寄存器里，浮点在 `s` / `d` 里）铺满各道：浮点 `dup v.T, v.Ts[0]`，整数 `dup v.T, w|x`
/// （同 LLVM 的 DUP (element) / DUP (general)）
fn splat(e: &mut Emit<'_, '_, '_>, x: ValueId, lane: u32, float: bool) -> ValueId {
    if float {
        return dup_lane(e, x, lane, 0);
    }
    // 标量是一条装出的小常量（`movz #k`，k < 256，或零寄存器）：8 位道 `movi v.16b, #k`、32 位道 `movi v.4s, #k`（同 LLVM），
    // 不先装进通用寄存器再 dup——一条装出的向量常量寄存器分配可在用处重装（kern::ops::mul32 的 splat(1) 作四个累加器的初值，
    // 原来 `mov x4, #1; dup v16.4s, w4` 再逐个 `mov v.16b, v16.16b`）
    // 标量常量可能还没选成 movz：还是包着 llvm 常量的 unrealized_conversion_cast（同 [`dup_const`]）
    let small = if e.is_zero_reg(x) {
        Some(0u32)
    } else if let Some(m) = e.rw.ssa().value(x).defining::<aarch64::Movz>() {
        (m.hw == 0 && m.imm16 < 256).then_some(u32::from(m.imm16))
    } else {
        e.rw
            .ssa()
            .value(x)
            .defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            .and_then(|c| match c.inputs[..] {
                [y] => e.const_int(y),
                _ => None,
            })
            .and_then(|k| u32::try_from(k).ok())
            .filter(|&k| k < 256)
    };
    if let Some(k) = small {
        match lane {
            8 => return e.v(&aarch64::MoviB { imm: UImm(k), rd: aarch64::VBytes { q: true, num: None }, ..Default::default() }),
            32 => return e.v(&aarch64::MoviS { imm: UImm(k), rd: aarch64::V4s::default(), ..Default::default() }),
            _ if k == 0 => return e.v(&aarch64::MoviB { imm: UImm(0), rd: aarch64::VBytes { q: true, num: None }, ..Default::default() }),
            _ => {}
        }
    }
    match lane {
        8 => e.v(&aarch64::DupGpr16b { rn: x, rd: aarch64::V16b::default(), ..Default::default() }),
        16 => e.v(&aarch64::DupGpr8h { rn: x, rd: aarch64::V8h::default(), ..Default::default() }),
        32 => e.v(&aarch64::DupGpr4s { rn: x, rd: aarch64::V4s::default(), ..Default::default() }),
        _ => e.v(&aarch64::DupGpr2d { rn: x, rd: aarch64::V2d::default(), ..Default::default() }),
    }
}

/// `ext`：第 `i` 道挪到第 0 道
fn to_lane0(e: &mut Emit<'_, '_, '_>, v: ValueId, lane: u32, i: u32) -> ValueId {
    if i == 0 {
        return v;
    }
    let imm = UImm::<4>(i * lane / 8);
    e.v(&aarch64::ExtV { rn: v, rm: v, imm, rd: VB, ..Default::default() })
}

/// 第 `i` 道取出成标量（按值的约定：整数在通用寄存器里符号扩展到 64 位，`i1` 为 0 / 1，浮点在第 0 道）
fn extract(e: &mut Emit<'_, '_, '_>, v: ValueId, lane: u32, float: bool, mask: bool, i: u32) -> ValueId {
    let t = to_lane0(e, v, lane, i);
    if float {
        return t;
    }
    let x = if lane == 64 {
        e.v(&aarch64::FmovToGp { rn: t, rd: XV, from: FpSize::D })
    } else {
        let w = e.v(&aarch64::FmovToGp { rn: t, rd: WV, from: FpSize::S });
        w
    };
    if mask { e.and_imm(x, 1) } else { x }
}

/// 第 `i` 道换成标量 `s`（约定同 [`extract`]；`i1` 是 0 / 1）
fn insert(e: &mut Emit<'_, '_, '_>, v: ValueId, s: ValueId, lane: u32, float: bool, mask: bool, i: u32) -> ValueId {
    use aarch64::{VLaneB, VLaneD, VLaneH, VLaneS};
    // `ins v.T[i], w|x`（整数）/ `ins v.T[i], v.T[0]`（浮点标量），一条（同 LLVM 的 `mov v.s[i], w`）；结果与 `v` 同一个
    // 寄存器（tied，`v` 之后还有用时寄存器分配先拷贝）
    if !mask {
        return match (lane, float) {
            (8, _) => e.v(&aarch64::InsGprB { acc: v, rn: s, index: UImm::<4>(i), rd: VLaneB::default(), ..Default::default() }),
            (16, _) => e.v(&aarch64::InsGprH { acc: v, rn: s, index: UImm::<3>(i), rd: VLaneH::default(), ..Default::default() }),
            (32, false) => e.v(&aarch64::InsGprS { acc: v, rn: s, index: UImm::<2>(i), rd: VLaneS::default(), ..Default::default() }),
            (32, true) => e.v(&aarch64::InsLaneS { acc: v, rn: s, index: UImm::<2>(i), rd: VLaneS::default(), ..Default::default() }),
            (_, false) => e.v(&aarch64::InsGprD { acc: v, rn: s, index: UImm::<1>(i), rd: VLaneD::default(), ..Default::default() }),
            (_, true) => e.v(&aarch64::InsLaneD { acc: v, rn: s, index: UImm::<1>(i), rd: VLaneD::default(), ..Default::default() }),
        };
    }
    let s = if mask { e.neg(s) } else { s };
    let sp = splat(e, s, lane, float);
    let mut sel = alloc::vec![0u128; count(lane) as usize];
    sel[i as usize] = u128::MAX;
    let m = const128(e, pack(lane, &sel));
    blend(e, m, sp, v)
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

/// 整数二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IBin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
}

fn ibinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: IBin, lhs: ValueId, rhs: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let Some((lane, false)) = lanes(res) else { return false };
    let mut e = Emit::new(rw, op, x);
    // 移位量是各道相同的常量：立即数形式 `shl` / `ushr` / `sshr #n`（同 LLVM，不 `neg` + `ushl`）
    let splat_n = match const_lanes(&e, rhs, lane) {
        Some(ls) if ls.first().is_some_and(|&n| ls.iter().all(|&x| x == n)) => Some(ls[0]),
        Some(_) => None,
        None => e.get(rhs).and_then(|v| dup_const(&e, v)).map(u128::from),
    };
    if matches!(k, IBin::Shl | IBin::LShr | IBin::AShr)
        && let Some(n) = splat_n
        && n < 128
        && let Some(rn) = e.get(lhs)
        && let Some(v) = shift_imm(&mut e, k, lane, rn, n as u32)
    {
        Cast::replace(e.rw, op, &[v]);
        return true;
    }
    let (Some(rn), Some(rm)) = (e.get(lhs), e.get(rhs)) else { return false };
    // 加一个只给它用的 `ushr` / `sshr #n`：`usra` / `ssra`（同 LLVM，如常数除法的修正项）
    if k == IBin::Add {
        let sra = |e: &Emit<'_, '_, '_>, v: ValueId| -> Option<(ValueId, u32, bool)> {
            let ssa = e.rw.ssa();
            let val = ssa.value(v);
            // 只给这里用：原来 llvm 值留下的类型转换（结果已没人用，收尾才删）不算
            let users = val
                .uses()
                .iter()
                .filter(|w| {
                    let o = ssa.op(w.op);
                    !(o.is::<mlirformat::dialects::builtin::UnrealizedConversionCast>() && o.results().iter().all(|&r| !ssa.value(r).has_uses()))
                })
                .count();
            if users != 1 {
                return None;
            }
            match lane {
                8 => val.defining::<aarch64::UshrV16b>().map(|u| (u.rn, u.sh.0, false)).or_else(|| val.defining::<aarch64::SshrV16b>().map(|u| (u.rn, u.sh.0, true))),
                16 => val.defining::<aarch64::UshrV8h>().map(|u| (u.rn, u.sh.0, false)).or_else(|| val.defining::<aarch64::SshrV8h>().map(|u| (u.rn, u.sh.0, true))),
                32 => val.defining::<aarch64::UshrV4s>().map(|u| (u.rn, u.sh.0, false)).or_else(|| val.defining::<aarch64::SshrV4s>().map(|u| (u.rn, u.sh.0, true))),
                64 => val.defining::<aarch64::UshrV2d>().map(|u| (u.rn, u.sh.0, false)).or_else(|| val.defining::<aarch64::SshrV2d>().map(|u| (u.rn, u.sh.0, true))),
                _ => None,
            }
        };
        let side = sra(&e, rm).map(|s| (rn, s)).or_else(|| sra(&e, rn).map(|s| (rm, s)));
        if let Some((acc, (x, n, signed))) = side {
            let v = match (lane, signed) {
                (8, false) => e.v(&aarch64::UsraV16b { acc, rn: x, sh: RShift::<8>(n), rd: aarch64::V16b::default(), ..Default::default() }),
                (8, true) => e.v(&aarch64::SsraV16b { acc, rn: x, sh: RShift::<8>(n), rd: aarch64::V16b::default(), ..Default::default() }),
                (16, false) => e.v(&aarch64::UsraV8h { acc, rn: x, sh: RShift::<16>(n), rd: aarch64::V8h::default(), ..Default::default() }),
                (16, true) => e.v(&aarch64::SsraV8h { acc, rn: x, sh: RShift::<16>(n), rd: aarch64::V8h::default(), ..Default::default() }),
                (32, false) => e.v(&aarch64::UsraV4s { acc, rn: x, sh: RShift::<32>(n), rd: aarch64::V4s::default(), ..Default::default() }),
                (32, true) => e.v(&aarch64::SsraV4s { acc, rn: x, sh: RShift::<32>(n), rd: aarch64::V4s::default(), ..Default::default() }),
                (_, false) => e.v(&aarch64::UsraV2d { acc, rn: x, sh: RShift::<64>(n), rd: aarch64::V2d::default(), ..Default::default() }),
                (_, true) => e.v(&aarch64::SsraV2d { acc, rn: x, sh: RShift::<64>(n), rd: aarch64::V2d::default(), ..Default::default() }),
            };
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
    }
    // 加 / 减一个只给它用的乘积：`mla` / `mls`（同 LLVM，如常数除法的余数 `x - q * d`）
    if matches!(k, IBin::Add | IBin::Sub) && lane < 64 {
        let mul = |e: &Emit<'_, '_, '_>, v: ValueId| {
            let val = e.rw.ssa().value(v);
            val.defining::<aarch64::MulV>().filter(|_| val.uses().len() == 1).map(|m| (m.rn, m.rm))
        };
        let fused = match (mul(&e, rm), k) {
            (Some(p), _) => Some((rn, p)),
            (None, IBin::Add) => mul(&e, rn).map(|p| (rm, p)),
            _ => None,
        };
        if let Some((acc, (a, b))) = fused {
            let v = if k == IBin::Add {
                e.v(&aarch64::MlaV { acc, rn: a, rm: b, rd: vq(lane), ..Default::default() })
            } else {
                e.v(&aarch64::MlsV { acc, rn: a, rm: b, rd: vq(lane), ..Default::default() })
            };
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
    }
    let v = ivec(&mut e, k, lane, rn, rm);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 各道按常量 `n` 移位（道宽 `lane`）：左移 `0 ≤ n < lane`，右移 `1 ≤ n ≤ lane`；超出时为 `None`
fn shift_imm(e: &mut Emit<'_, '_, '_>, k: IBin, lane: u32, rn: ValueId, n: u32) -> Option<ValueId> {
    use aarch64::{V16b, V2d, V4s, V8h};
    Some(match (k, lane) {
        (IBin::Shl, _) if n >= lane => return None,
        (IBin::Shl, 8) => e.v(&aarch64::ShlV16b { rn, sh: UImm::<3>(n), rd: V16b::default(), ..Default::default() }),
        (IBin::Shl, 16) => e.v(&aarch64::ShlV8h { rn, sh: UImm::<4>(n), rd: V8h::default(), ..Default::default() }),
        (IBin::Shl, 32) => e.v(&aarch64::ShlV4s { rn, sh: UImm::<5>(n), rd: V4s::default(), ..Default::default() }),
        (IBin::Shl, 64) => e.v(&aarch64::ShlV2d { rn, sh: UImm::<6>(n), rd: V2d::default(), ..Default::default() }),
        (_, _) if n == 0 || n > lane => return None,
        (IBin::LShr, 8) => e.v(&aarch64::UshrV16b { rn, sh: RShift::<8>(n), rd: V16b::default(), ..Default::default() }),
        (IBin::LShr, 16) => e.v(&aarch64::UshrV8h { rn, sh: RShift::<16>(n), rd: V8h::default(), ..Default::default() }),
        (IBin::LShr, 32) => e.v(&aarch64::UshrV4s { rn, sh: RShift::<32>(n), rd: V4s::default(), ..Default::default() }),
        (IBin::LShr, 64) => e.v(&aarch64::UshrV2d { rn, sh: RShift::<64>(n), rd: V2d::default(), ..Default::default() }),
        (IBin::AShr, 8) => e.v(&aarch64::SshrV16b { rn, sh: RShift::<8>(n), rd: V16b::default(), ..Default::default() }),
        (IBin::AShr, 16) => e.v(&aarch64::SshrV8h { rn, sh: RShift::<16>(n), rd: V8h::default(), ..Default::default() }),
        (IBin::AShr, 32) => e.v(&aarch64::SshrV4s { rn, sh: RShift::<32>(n), rd: V4s::default(), ..Default::default() }),
        (IBin::AShr, 64) => e.v(&aarch64::SshrV2d { rn, sh: RShift::<64>(n), rd: V2d::default(), ..Default::default() }),
        _ => return None,
    })
}

/// 道宽 `lane` 的整数二元运算（两个源已在向量寄存器里）
fn ivec(e: &mut Emit<'_, '_, '_>, k: IBin, lane: u32, rn: ValueId, rm: ValueId) -> ValueId {
    let rd = vq(lane);
    match k {
        // NEON 没有 64 位道的乘：两道各取出来用 `mul`，再拼回（同 LLVM 的标量化）
        IBin::Mul if lane == 64 => {
            let mut halves = [rn; 2];
            for (i, h) in halves.iter_mut().enumerate() {
                let a = extract(e, rn, 64, false, false, i as u32);
                let b = extract(e, rm, 64, false, false, i as u32);
                let p = e.mul(a, b);
                *h = to_vec(e, p, true);
            }
            zip1(e, 64, halves[0], halves[1])
        }
        IBin::Add => e.v(&aarch64::AddV { rn, rm, rd, ..Default::default() }),
        IBin::Sub => e.v(&aarch64::SubV { rn, rm, rd, ..Default::default() }),
        IBin::Mul => e.v(&aarch64::MulV { rn, rm, rd, ..Default::default() }),
        IBin::And => and(e, rn, rm),
        IBin::Or => or(e, rn, rm),
        IBin::Xor => e.v(&aarch64::EorV { rn, rm, rd: VB, ..Default::default() }),
        IBin::Shl => e.v(&aarch64::UshlV { rn, rm, rd, ..Default::default() }),
        IBin::LShr | IBin::AShr => {
            let n = e.v(&aarch64::NegV { rn: rm, rd, ..Default::default() });
            if k == IBin::LShr {
                e.v(&aarch64::UshlV { rn, rm: n, rd, ..Default::default() })
            } else {
                e.v(&aarch64::SshlV { rn, rm: n, rd, ..Default::default() })
            }
        }
    }
}

/// 整数二元运算的规则：根是 llvm op `T`
struct VInt<T> {
    k: IBin,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VInt<T> {
    const fn new(k: IBin, x: IselExp) -> Self {
        Self { k, _t: core::marker::PhantomData, x }
    }
}

impl<'a> Rule<'a> for VInt<llvm::AddOp> {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::SubOp> {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::MulOp> {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::AndOp> {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::OrOp> {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::XOrOp> {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::ShlOp> {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::LShrOp> {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VInt<llvm::AShrOp> {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ibinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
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

/// 已转换的 `v` 是 `dup v.T, v.T[k]`（`lane` 位道）铺满的、只给 `op` 用（经它的类型转换）：（源, k, dup, 类型转换）
fn single_dup_lane(e: &Emit<'_, '_, '_>, v: ValueId, op: OpId, lane: u32) -> Option<(ValueId, u32, OpId, OpId)> {
    let ssa = e.rw.ssa();
    let d = ssa.value(v).defining_op()?;
    let (src, k) = match lane {
        32 => ssa.op(d).get::<aarch64::DupLane4s>().map(|x| (x.rn, x.index.0))?,
        64 => ssa.op(d).get::<aarch64::DupLane2d>().map(|x| (x.rn, x.index.0))?,
        _ => return None,
    };
    let [u] = ssa.value(v).uses() else { return None };
    let cast = u.op;
    ssa.op(cast).get::<mlirformat::dialects::builtin::UnrealizedConversionCast>()?;
    let only = ssa.op(cast).results().iter().all(|&c| ssa.value(c).uses().iter().all(|w| w.op == op));
    only.then_some((src, k, d, cast))
}

fn fbinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let Some((lane, true)) = lanes(res) else { return false };
    let mut e = Emit::new(rw, op, x);
    let (Some(rn), Some(rm)) = (e.get(lhs), e.get(rhs)) else { return false };
    let rd = VRegF::q(lane == 64);
    // 乘的一边是只给它用的 `dup v.T, v.T[k]`：`fmul v.T, v.T, v.T[k]`（FMUL by element，同 LLVM），不出 dup
    if k == FBin::Mul && lhs != rhs {
        let side = single_dup_lane(&e, rm, op, lane).map(|d| (rn, d)).or_else(|| single_dup_lane(&e, rn, op, lane).map(|d| (rm, d)));
        if let Some((other, (src, idx, dup, cast))) = side {
            let v = if lane == 32 {
                e.v(&aarch64::FmulElem4s { rn: other, rm: src, index: UImm::<2>(idx), rd: aarch64::V4s::default(), ..Default::default() })
            } else {
                e.v(&aarch64::FmulElem2d { rn: other, rm: src, index: UImm::<1>(idx), rd: aarch64::V2d::default(), ..Default::default() })
            };
            Cast::replace(e.rw, op, &[v]);
            e.rw.erase(cast);
            e.rw.erase(dup);
            return true;
        }
    }
    let v = match k {
        FBin::Add => e.v(&aarch64::FaddV { rn, rm, rd, ..Default::default() }),
        FBin::Sub => e.v(&aarch64::FsubV { rn, rm, rd, ..Default::default() }),
        FBin::Mul => e.v(&aarch64::FmulV { rn, rm, rd, ..Default::default() }),
        FBin::Div => e.v(&aarch64::FdivV { rn, rm, rd, ..Default::default() }),
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 浮点二元运算的规则：根是 llvm op `T`
struct VFloat<T> {
    k: FBin,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VFloat<T> {
    const fn new(k: FBin, x: IselExp) -> Self {
        Self { k, _t: core::marker::PhantomData, x }
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FAddOp> {
    type Root = llvm::FAddOp;

    fn rewrite(&self, r: &llvm::FAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FSubOp> {
    type Root = llvm::FSubOp;

    fn rewrite(&self, r: &llvm::FSubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FMulOp> {
    type Root = llvm::FMulOp;

    fn rewrite(&self, r: &llvm::FMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

impl<'a> Rule<'a> for VFloat<llvm::FDivOp> {
    type Root = llvm::FDivOp;

    fn rewrite(&self, r: &llvm::FDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        fbinary(rw, op, self.k, r.lhs, r.rhs, &res, self.x)
    }
}

/// llvm.fneg（向量）
struct VFNeg {
    x: IselExp,
}

impl<'a> Rule<'a> for VFNeg {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, true)) = lanes(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let Some(rn) = e.get(r.operand) else { return false };
        let v = e.v(&aarch64::FnegV { rn, rd: VRegF::q(lane == 64), ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.icmp（向量）
struct VICmp {
    x: IselExp,
}

impl<'a> Rule<'a> for VICmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, false)) = lanes(rw.ssa().value(r.lhs).ty()) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let rd = vq(lane);
        use ICmpPredicate as P;
        // （指令, 是否对调两个操作数）
        let (a, b) = match r.predicate {
            P::Slt | P::Sle | P::Ult | P::Ule => (b, a),
            _ => (a, b),
        };
        let v = match r.predicate {
            P::Eq => e.v(&aarch64::CmeqV { rn: a, rm: b, rd, ..Default::default() }),
            P::Ne => {
                let x = e.v(&aarch64::CmeqV { rn: a, rm: b, rd, ..Default::default() });
                not(&mut e, x)
            }
            P::Sgt | P::Slt => e.v(&aarch64::CmgtV { rn: a, rm: b, rd, ..Default::default() }),
            P::Sge | P::Sle => e.v(&aarch64::CmgeV { rn: a, rm: b, rd, ..Default::default() }),
            P::Ugt | P::Ult => e.v(&aarch64::CmhiV { rn: a, rm: b, rd, ..Default::default() }),
            P::Uge | P::Ule => e.v(&aarch64::CmhsV { rn: a, rm: b, rd, ..Default::default() }),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.fcmp（向量）：`fcmeq` / `fcmge` / `fcmgt` 无序为假，其余由它们拼
struct VFCmp {
    x: IselExp,
}

impl<'a> Rule<'a> for VFCmp {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, true)) = lanes(rw.ssa().value(r.lhs).ty()) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let rd = VRegF::q(lane == 64);
        let eq = |e: &mut Emit<'_, '_, '_>, x: ValueId, y: ValueId| e.v(&aarch64::FcmeqV { rn: x, rm: y, rd, ..Default::default() });
        let ge = |e: &mut Emit<'_, '_, '_>, x: ValueId, y: ValueId| e.v(&aarch64::FcmgeV { rn: x, rm: y, rd, ..Default::default() });
        let gt = |e: &mut Emit<'_, '_, '_>, x: ValueId, y: ValueId| e.v(&aarch64::FcmgtV { rn: x, rm: y, rd, ..Default::default() });
        use FCmpPredicate as P;
        let v = match r.predicate {
            P::False => const128(&mut e, 0),
            P::True => {
                let z = const128(&mut e, 0);
                not(&mut e, z)
            }
            P::Oeq => eq(&mut e, a, b),
            P::Ogt => gt(&mut e, a, b),
            P::Oge => ge(&mut e, a, b),
            P::Olt => gt(&mut e, b, a),
            P::Ole => ge(&mut e, b, a),
            P::One | P::Ueq => {
                let x = gt(&mut e, a, b);
                let y = gt(&mut e, b, a);
                let o = or(&mut e, x, y);
                if r.predicate == P::One { o } else { not(&mut e, o) }
            }
            P::Ord | P::Uno => {
                let x = ge(&mut e, a, b);
                let y = gt(&mut e, b, a);
                let o = or(&mut e, x, y);
                if r.predicate == P::Ord { o } else { not(&mut e, o) }
            }
            P::Une => {
                let x = eq(&mut e, a, b);
                not(&mut e, x)
            }
            P::Ugt => {
                let x = ge(&mut e, b, a);
                not(&mut e, x)
            }
            P::Uge => {
                let x = gt(&mut e, b, a);
                not(&mut e, x)
            }
            P::Ult => {
                let x = ge(&mut e, a, b);
                not(&mut e, x)
            }
            P::Ule => {
                let x = gt(&mut e, a, b);
                not(&mut e, x)
            }
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.select（向量）
struct VSelect {
    x: IselExp,
}

impl<'a> Rule<'a> for VSelect {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if lanes(rw.ssa().interners().legacy_type(r.res)).is_none() {
            return false;
        }
        // Rust `as` 向量化后的夹紧链：整条就是一条饱和的 `fcvtzs` / `fcvtzu .4s / .2d`（链的内层在第 1 轮，见 `round`）
        if let Some(conv) = crate::behaviors::saturating_cast(rw.ssa(), r) {
            let mut e = Emit::new(rw, op, self.x);
            let Some(v) = e.get(conv) else { return false };
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let scalar = !is_mask(rw.ssa().value(r.condition).ty());
        let mut e = Emit::new(rw, op, self.x);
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

/// `smax` / `smin` / `umax` / `umin`（向量）：`i64` 用比较 + 合并
struct VMinMax<T> {
    unsigned: bool,
    max: bool,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VMinMax<T> {
    const fn new(unsigned: bool, max: bool, x: IselExp) -> Self {
        Self { unsigned, max, _t: core::marker::PhantomData, x }
    }
}

fn min_max(rw: &mut Rewriter<'_, '_>, op: OpId, unsigned: bool, max: bool, a: ValueId, b: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let Some((lane, false)) = lanes(res) else { return false };
    if is_mask(res) {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let (Some(rn), Some(rm)) = (e.get(a), e.get(b)) else { return false };
    let v = minmax_vec(&mut e, unsigned, max, lane, rn, rm);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 道宽 `lane` 的最大 / 最小（两个源已在向量寄存器里）
fn minmax_vec(e: &mut Emit<'_, '_, '_>, unsigned: bool, max: bool, lane: u32, rn: ValueId, rm: ValueId) -> ValueId {
    let rd = vq(lane);
    match (lane, unsigned, max) {
        (64, _, _) => {
            let m = if unsigned { e.v(&aarch64::CmhiV { rn, rm, rd, ..Default::default() }) } else { e.v(&aarch64::CmgtV { rn, rm, rd, ..Default::default() }) };
            if max { blend(e, m, rn, rm) } else { blend(e, m, rm, rn) }
        }
        (_, false, true) => e.v(&aarch64::SmaxV { rn, rm, rd, ..Default::default() }),
        (_, false, false) => e.v(&aarch64::SminV { rn, rm, rd, ..Default::default() }),
        (_, true, true) => e.v(&aarch64::UmaxV { rn, rm, rd, ..Default::default() }),
        (_, true, false) => e.v(&aarch64::UminV { rn, rm, rd, ..Default::default() }),
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::SMaxOp> {
    type Root = llvm::SMaxOp;

    fn rewrite(&self, r: &llvm::SMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res, self.x)
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::SMinOp> {
    type Root = llvm::SMinOp;

    fn rewrite(&self, r: &llvm::SMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res, self.x)
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::UMaxOp> {
    type Root = llvm::UMaxOp;

    fn rewrite(&self, r: &llvm::UMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res, self.x)
    }
}

impl<'a> Rule<'a> for VMinMax<llvm::UMinOp> {
    type Root = llvm::UMinOp;

    fn rewrite(&self, r: &llvm::UMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        min_max(rw, op, self.unsigned, self.max, r.a, r.b, &res, self.x)
    }
}

/// llvm.intr.fmuladd（向量与标量）：可不融合，先乘后加
struct VFMulAdd {
    x: IselExp,
}

impl<'a> Rule<'a> for VFMulAdd {
    type Root = llvm::FMulAddOp;

    fn rewrite(&self, r: &llvm::FMulAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(class) = Class::of(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b), Some(c)) = (e.get(r.a), e.get(r.b), e.get(r.c)) else { return false };
        if class.is_float() {
            let rd = super::emit::fv(class.fp().expect("浮点"));
            let m = e.v(&aarch64::Fmul { rn: a, rm: b, rd, ..Default::default() });
            let v = e.v(&aarch64::Fadd { rn: m, rm: c, rd, ..Default::default() });
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let Some((lane, true)) = lanes(&res) else { return false };
        let rd = VRegF::q(lane == 64);
        let m = e.v(&aarch64::FmulV { rn: a, rm: b, rd, ..Default::default() });
        let v = e.v(&aarch64::FaddV { rn: m, rm: c, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 整数 ⇄ 浮点的转换（整数道可比浮点道窄，见 [`convert`]）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cvt {
    SToF,
    UToF,
    FToS,
    FToU,
}

/// 转换的规则：根是 llvm op `T`
struct VCvt<T> {
    k: Cvt,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VCvt<T> {
    const fn new(k: Cvt, x: IselExp) -> Self {
        Self { k, _t: core::marker::PhantomData, x }
    }
}

fn convert(rw: &mut Rewriter<'_, '_>, op: OpId, k: Cvt, arg: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let src = rw.ty_of(arg);
    let to_float = matches!(k, Cvt::SToF | Cvt::UToF);
    // 浮点一边是整向量（道宽 `w`）；整数一边可以是道更窄的短向量（同道数），先逐级加宽 / 转换后逐级截断（同 LLVM：u32 → f64 是 ushll + ucvtf）
    let (w, int_lane) = if to_float {
        let (Some((l, n)), Some((w, true))) = (int_lanes(src), lanes(res)) else { return false };
        (w, (l <= w && n == count(w)).then_some(l))
    } else {
        let (Some((w, true)), Some((l, n))) = (lanes(src), int_lanes(res)) else { return false };
        (w, (l <= w && n == count(w)).then_some(l))
    };
    let Some(l) = int_lane else { return false };
    if w < 32 {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let Some(mut rn) = e.get(arg) else { return false };
    if to_float && l < w {
        let Some(x) = widen(&mut e, rn, l, w, k == Cvt::SToF) else { return false };
        rn = x;
    }
    let rd = VRegF::q(w == 64);
    let v = match k {
        Cvt::SToF => e.v(&aarch64::ScvtfV { rn, rd, ..Default::default() }),
        Cvt::UToF => e.v(&aarch64::UcvtfV { rn, rd, ..Default::default() }),
        Cvt::FToS => e.v(&aarch64::FcvtzsV { rn, rd, ..Default::default() }),
        Cvt::FToU => e.v(&aarch64::FcvtzuV { rn, rd, ..Default::default() }),
    };
    let v = if !to_float && l < w {
        let Some(x) = narrow(&mut e, v, w, l) else { return false };
        x
    } else {
        v
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

impl<'a> Rule<'a> for VCvt<llvm::SIToFPOp> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        convert(rw, op, self.k, r.arg, &res, self.x)
    }
}

impl<'a> Rule<'a> for VCvt<llvm::UIToFPOp> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        convert(rw, op, self.k, r.arg, &res, self.x)
    }
}

impl<'a> Rule<'a> for VCvt<llvm::FPToSIOp> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        convert(rw, op, self.k, r.arg, &res, self.x)
    }
}

impl<'a> Rule<'a> for VCvt<llvm::FPToUIOp> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        convert(rw, op, self.k, r.arg, &res, self.x)
    }
}

/// llvm.sext / zext：`i1` 向量 → 同道宽的整数向量（掩码就是符号扩展；零扩展与 1 相与）
struct VExtMask<T> {
    zero: bool,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VExtMask<T> {
    const fn new(zero: bool, x: IselExp) -> Self {
        Self { zero, _t: core::marker::PhantomData, x }
    }
}

fn ext_mask(rw: &mut Rewriter<'_, '_>, op: OpId, zero: bool, arg: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let from = rw.ty_of(arg);
    let Some((lane, false)) = lanes(res) else { return false };
    if !is_mask(from) || lanes(from) != Some((lane, false)) {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let Some(m) = e.get(arg) else { return false };
    let v = if zero {
        let one = const128(&mut e, splat_bits(lane, 1));
        and(&mut e, m, one)
    } else {
        m
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

impl<'a> Rule<'a> for VExtMask<llvm::SExtOp> {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ext_mask(rw, op, self.zero, r.arg, &res, self.x)
    }
}

impl<'a> Rule<'a> for VExtMask<llvm::ZExtOp> {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ext_mask(rw, op, self.zero, r.arg, &res, self.x)
    }
}

/// llvm.bitcast：128 位向量之间不用指令
struct VBitcast {
    x: IselExp,
}

impl<'a> Rule<'a> for VBitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(r.arg);
        if lanes(ty).is_none() || lanes(rw.ssa().interners().legacy_type(r.res)).is_none() || is_mask(ty) || is_mask(rw.ssa().interners().legacy_type(r.res)) {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let Some(a) = e.get(r.arg) else { return false };
        Cast::replace(e.rw, op, &[a]);
        true
    }
}

/// 64 位短向量的 bitcast：与 `i64` 之间 `fmov x, d` / `fmov d, x`（同 LLVM）；与别的 64 位短向量、`f64` 之间值不动
/// （都在 d 寄存器里）
struct VBitcastShort {
    x: IselExp,
}

impl<'a> Rule<'a> for VBitcastShort {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(r.arg);
        let short = |t: &Type<'_>| matches!(Class::of(t), Some(Class::V { bits: 64, .. })) && !is_mask(t);
        let in_d = |t: &Type<'_>| short(t) || matches!(t, Type::Float(mlircontext::FloatKind::F64));
        let i64_ = |t: &Type<'_>| matches!(t, Type::Integer { width: 64, .. });
        if !(short(ty) || short(rw.ssa().interners().legacy_type(r.res))) {
            return false;
        }
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::new(rw, op, self.x);
        let Some(a) = e.get(r.arg) else { return false };
        let v = if in_d(ty) && in_d(&res) {
            a
        } else if short(ty) && i64_(&res) {
            e.v(&aarch64::FmovToGp { rn: a, rd: XV, from: FpSize::D })
        } else if i64_(ty) && short(&res) {
            e.v(&aarch64::FmovToFp { rn: a, rd: Fpr { size: FpSize::D, num: None }, wide: true })
        } else {
            return false;
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `i128` 与 128 位向量之间的 bitcast：`i128` 是两个 x 寄存器，向量在 q 寄存器里——两半各插 / 取 64 位一道
/// （rand chacha20 neon 的 `[u32; 4]` 按值传后成 `i128` 读、再当 `<4 x i32>` 用）
struct VBitcastWide {
    x: IselExp,
}

impl<'a> Rule<'a> for VBitcastWide {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(r.arg);
        let i128_ = |t: &Type<'_>| matches!(t, Type::Integer { width: 128, .. });
        let v128 = |t: &Type<'_>| matches!(Class::of(t), Some(Class::V { bits: 128, .. })) && !is_mask(t);
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::new(rw, op, self.x);
        if i128_(ty) && v128(&res) {
            let Some(p) = e.parts(r.arg) else { return false };
            let [lo, hi] = p[..] else { return false };
            // `fmov d, x` 把低 64 位放进去、高位清零，再插高 64 位
            let a = e.v(&aarch64::FmovToFp { rn: lo, rd: Fpr { size: FpSize::D, num: None }, wide: true });
            let b = insert(&mut e, a, hi, 64, false, false, 1);
            Cast::replace(e.rw, op, &[b]);
            return true;
        }
        if v128(ty) && i128_(&res_ty) {
            let Some(a) = e.get(r.arg) else { return false };
            let lo = extract(&mut e, a, 64, false, false, 0);
            let hi = extract(&mut e, a, 64, false, false, 1);
            Cast::replace_many(e.rw, op, &[lo, hi]);
            return true;
        }
        false
    }
}

/// llvm.mlir.constant（向量）
struct VConstant {
    x: IselExp,
}

impl<'a> Rule<'a> for VConstant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, _)) = lanes(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let res = e.rw.ssa().op(op).result(0);
        let Some(mut ls) = const_lanes(&e, res, lane) else { return false };
        // `i1` 向量：每道 0 / 1 展开成全 0 / 全 1
        if is_mask(e.rw.ssa().interners().legacy_type(r.res)) {
            ls.iter_mut().for_each(|x| *x = if *x & 1 == 1 { u128::MAX } else { 0 });
        }
        let v = const128(&mut e, pack(lane, &ls));
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（向量）：全 0
struct VZero<T>(core::marker::PhantomData<fn() -> T>, IselExp);

impl<T> VZero<T> {
    const fn new(x: IselExp) -> Self {
        Self(core::marker::PhantomData, x)
    }
}

fn vzero(rw: &mut Rewriter<'_, '_>, op: OpId, ty: &Type<'_>, x: IselExp) -> bool {
    if lanes(ty).is_none() {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let v = const128(&mut e, 0);
    Cast::replace(e.rw, op, &[v]);
    true
}

impl<'a> Rule<'a> for VZero<llvm::ZeroOp> {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, r: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h3 = rw.ssa().interners().legacy_type(r.res).clone();
        vzero(rw, op, &h3, self.1)
    }
}

impl<'a> Rule<'a> for VZero<llvm::PoisonOp> {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, r: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = rw.ssa().interners().legacy_type(r.res).clone();
        vzero(rw, op, &h2, self.1)
    }
}

impl<'a> Rule<'a> for VZero<llvm::UndefOp> {
    type Root = llvm::UndefOp;

    fn rewrite(&self, r: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = rw.ssa().interners().legacy_type(r.res).clone();
        vzero(rw, op, &h1, self.1)
    }
}

/// llvm.extractelement（常量下标）
struct VExtract {
    x: IselExp,
}

impl<'a> Rule<'a> for VExtract {
    type Root = llvm::ExtractElementOp;

    fn rewrite(&self, r: &llvm::ExtractElementOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(r.vector);
        let Some((lane, float)) = lanes(ty) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let Some(i) = e.const_int(r.position).and_then(|i| u32::try_from(i).ok()).filter(|&i| i < count(lane)) else { return false };
        let Some(v) = e.get(r.vector) else { return false };
        let x = extract(&mut e, v, lane, float, is_mask(ty), i);
        Cast::replace(e.rw, op, &[x]);
        true
    }
}

/// llvm.insertelement（常量下标）
struct VInsert {
    x: IselExp,
}

impl<'a> Rule<'a> for VInsert {
    type Root = llvm::InsertElementOp;

    fn rewrite(&self, r: &llvm::InsertElementOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((lane, float)) = lanes(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mask = is_mask(rw.ssa().interners().legacy_type(r.res));
        let mut e = Emit::new(rw, op, self.x);
        let Some(i) = e.const_int(r.position).and_then(|i| u32::try_from(i).ok()).filter(|&i| i < count(lane)) else { return false };
        // 结果只给一个把第 `i` 道铺满的 shufflevector 用（前端的铺满：insertelement + 全 `i` 掩码）：直接铺满，那次广播读铺满的
        // 值不再出指令（见 VShuffle）
        let res = e.rw.ssa().op(op).result(0);
        // （`shufflevector %v, %v`：两个源是同一个值，同一个使用者用两次）
        if !mask
            && let [u, rest @ ..] = e.rw.ssa().value(res).uses()
            && rest.iter().all(|x| x.op == u.op)
            && let Some(sh) = e.rw.ssa().op(u.op).get::<llvm::ShuffleVectorOp>()
            && sh.v1 == res
            && shuffle_mask(&sh.mask).is_some_and(|m| m.len() == count(lane) as usize && m.iter().all(|k| k.is_none_or(|k| k == i)) && m.iter().any(Option::is_some))
        {
            let Some(s) = e.get(r.value) else { return false };
            let x = splat(&mut e, s, lane, float);
            Cast::replace(e.rw, op, &[x]);
            return true;
        }
        // 放进全 0 向量的第 0 道（rustc 后端读 64 位 NEON 向量就是这样）：`fmov d, x` / `fmov s, w` 写低位、清零其余（同 LLVM）
        if i == 0 && !float && !mask && matches!(lane, 32 | 64) && zero_vector(&e, r.vector) {
            let Some(s) = e.get(r.value) else { return false };
            // 放的是另一个向量的低 64 位（`fmov x, d` 取出来的，rustc 后端存 / 读 64 位向量就是这样）：`fmov d, d` 一条，
            // 写 d 同样清零其余位，不经通用寄存器倒一次
            if lane == 64
                && let Some(g) = e.rw.ssa().value(s).defining::<aarch64::FmovToGp>()
                && g.from == FpSize::D
            {
                let x = e.v(&aarch64::Fmov { rn: g.rn, rd: super::emit::fv(FpSize::D), ..Default::default() });
                Cast::replace(e.rw, op, &[x]);
                return true;
            }
            // 放的是只为它读的 64 位整数（`ldr x` 只给这里用）：直接读进 d（`ldr d`，同 LLVM），新的读放在原来那条读的位置
            // （中间可能有写内存的 op）
            if lane == 64
                && let Some(d) = e.rw.ssa().value(s).defining_op()
                && let Some(l) = e.rw.ssa().op(d).get::<aarch64::Ldr>()
                && matches!(l.rt, aarch64::DataReg::Gpr(g) if g.wide && g.num.is_none())
                && let [su] = e.rw.ssa().value(s).uses()
                && let cast = su.op
                && e.rw.ssa().op(cast).is::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
                && e.rw.ssa().op(cast).results().iter().all(|&c| e.rw.ssa().value(c).uses().iter().all(|u| u.op == op))
            {
                let ld = aarch64::Ldr { rt: aarch64::DataReg::Fpr(Fpr { size: FpSize::D, num: None }), ..l };
                let n = e.rw.create(&ld, d);
                let x = e.rw.ssa().op(n).result(0);
                Cast::replace(e.rw, op, &[x]);
                e.rw.erase(cast);
                e.rw.erase(d);
                return true;
            }
            let x = to_vec(&mut e, s, lane == 64);
            Cast::replace(e.rw, op, &[x]);
            return true;
        }
        let (Some(v), Some(s)) = (e.get(r.vector), e.get(r.value)) else { return false };
        let x = insert(&mut e, v, s, lane, float, mask, i);
        Cast::replace(e.rw, op, &[x]);
        true
    }
}

/// llvm 值 `v` 是全 0 向量：还没转换的 `llvm.mlir.zero`，或已经转换成 `fmov d, <0>` 的（[`vzero`]；转换会立即改接使用者，
/// 先转换了的按 llvm op 认不出）
fn zero_vector(e: &Emit<'_, '_, '_>, v: ValueId) -> bool {
    let ssa = e.rw.ssa();
    if ssa.value(v).defining::<llvm::ZeroOp>().is_some() {
        return true;
    }
    let Some(c) = ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>() else { return false };
    let [x] = c.inputs[..] else { return false };
    // 全 0 的 `movi v.16b, #0`（const128）
    if ssa.value(x).defining::<aarch64::MoviB>().is_some_and(|m| m.imm.0 == 0) {
        return true;
    }
    let Some(f) = ssa.value(x).defining::<aarch64::FmovToFp>() else { return false };
    e.is_zero_reg(f.rn) || ssa.value(f.rn).defining::<aarch64::Movz>().is_some_and(|m| m.imm16 == 0)
}

/// `shufflevector` 的掩码（`-1` 为不定，取 `None`）
fn shuffle_mask(a: &Attribute<'_>) -> Option<Vec<Option<u32>>> {
    let Attribute::DenseArray { values, .. } = a else { return None };
    Some(values.iter().map(|&k| u32::try_from(k).ok()).collect())
}

/// llvm.shufflevector（两个源与结果是同一种 128 位向量）：各源 `tbl` 一次，取另一个源的字节用越界下标（取 0），再相或
struct VShuffle {
    x: IselExp,
}

impl<'a> Rule<'a> for VShuffle {
    type Root = llvm::ShuffleVectorOp;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ty_of(r.v1);
        let Some((lane, float)) = lanes(rw.ssa().interners().legacy_type(r.res)) else { return false };
        if lanes(src) != Some((lane, float)) || is_mask(src) != is_mask(rw.ssa().interners().legacy_type(r.res)) {
            return false;
        }
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        let n = count(lane);
        if mask.len() != n as usize || mask.iter().flatten().any(|&k| k >= 2 * n) {
            return false;
        }
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.v1), e.get(r.v2)) else { return false };
        // 各道都取同一道（不定的道随它）：`dup v.T, v.Ts[k]`（同 LLVM）；源已经是铺满的（`dup` 出来的）就是它本身
        if !is_mask(&res)
            && let Some(&Some(k)) = mask.iter().find(|m| m.is_some())
            && mask.iter().all(|m| m.is_none_or(|x| x == k))
        {
            let src = if k < n { a } else { b };
            let v = if is_dup(&e, src) { src } else { dup_lane(&mut e, src, lane, k % n) };
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        // 两个源各取低半拼起来（64 位向量补成 128 位后的拼接 `[0, …, n/2-1, n, …, n+n/2-1]`）：`zip1 v.2d`
        let h = n / 2;
        if mask.iter().enumerate().all(|(i, m)| m.is_none_or(|k| k == if (i as u32) < h { i as u32 } else { n + i as u32 - h })) {
            let v = concat_halves(&mut e, a, b);
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let bytes = lane / 8;
        // 第 `src` 个源的字节下标表：别的源的、不定的道取 0xff（越界取 0）
        let table = |src: u32| -> u128 {
            let mut t = 0u128;
            for (i, &k) in mask.iter().enumerate() {
                for j in 0..bytes {
                    let idx = match k {
                        Some(k) if k / n == src => u128::from((k % n) * bytes + j),
                        _ => 0xff,
                    };
                    t |= idx << (8 * (i as u32 * bytes + j));
                }
            }
            t
        };
        let uses = |src: u32| mask.iter().flatten().any(|&k| k / n == src);
        // 试验开关（验证中，默认关）：两个源都用到时组成连号元组查一次两表 `tbl`（同 LLVM），不再两次 `tbl` 加 `orr`；
        // 表里第二个源从字节 16 起（64 位的源高半不会被下标取到）
        if a != b && uses(0) && uses(1) && self.x.tbl2 {
            let mut t = 0u128;
            for (i, &k) in mask.iter().enumerate() {
                for j in 0..bytes {
                    let idx = k.map_or(0xff, |k| u128::from((k / n) * 16 + (k % n) * bytes + j));
                    t |= idx << (8 * (i as u32 * bytes + j));
                }
            }
            let pair = aarch64::VRegList { n: 2, q: true, size: aarch64::VSize::B, num: None };
            let tup = e.v(&aarch64::VTuple { parts: vec![a, b], rd: pair, ..Default::default() });
            let idx = const128(&mut e, t);
            let v = e.v(&aarch64::Tbl2V { rn: tup, rm: idx, rd: VB, ..Default::default() });
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let mut parts = Vec::new();
        for (s, v) in [(0, a), (1, b)] {
            if uses(s) {
                let idx = const128(&mut e, table(s));
                parts.push(e.v(&aarch64::Tbl1V { rn: v, rm: idx, rd: VB, ..Default::default() }));
            }
        }
        let v = match parts[..] {
            [] => const128(&mut e, 0),
            [x] => x,
            [x, y, ..] => or(&mut e, x, y),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 128 位整数向量的几种固定洗牌用专门指令（同 LLVM 的 `isUZPMask` / `isEXTMask`），比两次 `tbl` 加 `orr` 省：
/// `<4 x i32>` 取偶 / 奇数道 → `uzp1` / `uzp2`；`<2 x i64>` 的 `[1, 2]`（或两源相同时的 `[1, 0]`）→ `ext #8`；
/// 结果放在 q 低半的 `[2, 3, ..]`（`vget_high`）→ `ext #8`
struct VShuffleSpecial {
    x: IselExp,
}

impl<'a> Rule<'a> for VShuffleSpecial {
    type Root = llvm::ShuffleVectorOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ty_of(r.v1);
        let Some((lane, false)) = lanes(rw.ssa().interners().legacy_type(r.res)) else { return false };
        if lanes(src) != Some((lane, false)) || is_mask(src) {
            return false;
        }
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        let m: Vec<u32> = mask.iter().map(|k| k.unwrap_or(u32::MAX)).collect();
        let same = r.v1 == r.v2;
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.v1), e.get(r.v2)) else { return false };
        // 恒等（rustc 后端取 64 位向量的低半时就是这样）：就是源本身
        if m.iter().enumerate().all(|(i, &k)| k as usize == i) {
            Cast::replace(e.rw, op, &[a]);
            return true;
        }
        // 偶数道 / 奇数道（交错访问 G = 2 的拆分）：`uzp1` / `uzp2`；两个源低半交错：`zip1`（各道宽，同 LLVM）
        let n = count(lane);
        let at = |f: &dyn Fn(u32) -> u32| m.len() == n as usize && m.iter().enumerate().all(|(i, &k)| k == f(i as u32));
        if at(&|i| 2 * i) {
            let v = e.v(&aarch64::Uzp1V { rn: a, rm: b, rd: vq(lane), ..Default::default() });
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        if at(&|i| 2 * i + 1) {
            let v = e.v(&aarch64::Uzp2V { rn: a, rm: b, rd: vq(lane), ..Default::default() });
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        if at(&|i| if i % 2 == 0 { i / 2 } else { n + i / 2 }) {
            let v = zip1(&mut e, lane, a, b);
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let v = match (lane, m.as_slice()) {
            (64, [1, 2]) => e.v(&aarch64::ExtV { rn: a, rm: b, imm: UImm::<4>(8), rd: VB, ..Default::default() }),
            (64, [1, 0]) if same => e.v(&aarch64::ExtV { rn: a, rm: a, imm: UImm::<4>(8), rd: VB, ..Default::default() }),
            // 高半挪到低半（其余道不用）
            (32, [2, 3, ..]) | (16, [4, 5, 6, 7, ..]) | (8, [8, 9, 10, 11, 12, 13, 14, 15, ..]) => {
                e.v(&aarch64::ExtV { rn: a, rm: a, imm: UImm::<4>(8), rd: VB, ..Default::default() })
            }
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 按 `w` 位一道看洗牌（源道宽 `lane`、两源连起来按字节编号，`None` 不定）：每个 `w` 位道要么都不定，要么是同一个源里
/// 顺序的 `w / 8` 个字节，给出起始字节（不一定对齐 `w`）；看不成为 `None`
fn lane_starts(mask: &[Option<u32>], lane: u32, w: u32) -> Option<Vec<Option<u32>>> {
    let b = lane / 8;
    let bytes: Vec<Option<u32>> = mask.iter().flat_map(|&k| (0..b).map(move |j| k.map(|k| k * b + j))).collect();
    let wb = w / 8;
    bytes
        .chunks(wb as usize)
        .map(|c| {
            let Some(j) = c.iter().position(Option::is_some) else { return Some(None) };
            let start = c[j]?.checked_sub(j as u32)?;
            let fits = start / 16 == (start + wb - 1) / 16;
            (fits && c.iter().enumerate().all(|(i, &x)| x.is_none_or(|x| x == start + i as u32))).then_some(Some(start))
        })
        .collect()
}

/// 洗牌的基底：一条指令（或什么都不做）得到的向量，各道取自哪个源道
#[derive(Clone, Copy)]
enum Base {
    /// 第 0 / 1 个源本身
    Src(u32),
    /// `uzp1` / `uzp2`（`hi`），`swap` 时两个源对调
    Uzp { hi: bool, swap: bool },
    /// `zip1`
    Zip { swap: bool },
    /// `ext`：两源（`swap` 时对调）连起来从第 `k` 道起
    Ext { k: u32, swap: bool },
    /// `dup`：铺满源道 `k`
    Dup(u32),
}

impl Base {
    /// 第 `i` 道取自哪个源道（`n` 道，两源连起来编号）
    fn lane(self, i: u32, n: u32) -> u32 {
        let sw = |k: u32, swap: bool| if swap { (k + n) % (2 * n) } else { k };
        match self {
            Base::Src(s) => s * n + i,
            Base::Uzp { hi, swap } => sw(2 * i + u32::from(hi), swap),
            Base::Zip { swap } => sw(i / 2 + (i % 2) * n, swap),
            Base::Ext { k, swap } => sw(k + i, swap),
            Base::Dup(k) => k,
        }
    }

    /// 要几条指令
    fn cost(self) -> u32 {
        u32::from(!matches!(self, Base::Src(_)))
    }

    fn emit(self, e: &mut Emit<'_, '_, '_>, w: u32, a: ValueId, b: ValueId) -> ValueId {
        let n = 128 / w;
        let pair = |swap: bool| if swap { (b, a) } else { (a, b) };
        match self {
            Base::Src(s) => if s == 0 { a } else { b },
            Base::Uzp { hi, swap } => {
                let (x, y) = pair(swap);
                if hi {
                    e.v(&aarch64::Uzp2V { rn: x, rm: y, rd: vq(w), ..Default::default() })
                } else {
                    e.v(&aarch64::Uzp1V { rn: x, rm: y, rd: vq(w), ..Default::default() })
                }
            }
            Base::Zip { swap } => {
                let (x, y) = pair(swap);
                zip1(e, w, x, y)
            }
            Base::Ext { k, swap } => {
                let (x, y) = pair(swap);
                e.v(&aarch64::ExtV { rn: x, rm: y, imm: UImm::<4>(k * w / 8), rd: VB, ..Default::default() })
            }
            Base::Dup(k) => dup_lane(e, if k < n { a } else { b }, w, k % n),
        }
    }
}

/// `ins v.T[i], v.T[j]`（道宽 `w`）：`acc` 的第 `i` 道换成 `rn` 的第 `j` 道；结果与 `acc` 同一个寄存器（tied）
fn ins_lane(e: &mut Emit<'_, '_, '_>, w: u32, acc: ValueId, rn: ValueId, i: u32, j: u32) -> ValueId {
    use aarch64::{VLaneB, VLaneD, VLaneH, VLaneS};
    match w {
        8 => e.v(&aarch64::InsLaneB { acc, rn, index: UImm::<4>(i), from: UImm::<4>(j), rd: VLaneB::default(), ..Default::default() }),
        16 => e.v(&aarch64::InsLaneH { acc, rn, index: UImm::<3>(i), from: UImm::<3>(j), rd: VLaneH::default(), ..Default::default() }),
        32 => e.v(&aarch64::InsLaneS { acc, rn, index: UImm::<2>(i), from: UImm::<2>(j), rd: VLaneS::default(), ..Default::default() }),
        _ => e.v(&aarch64::InsLaneD { acc, rn, index: UImm::<1>(i), from: UImm::<1>(j), rd: VLaneD::default(), ..Default::default() }),
    }
}

/// 常量洗牌：按各种道宽，选一条指令的基底（源本身 / `uzp` / `zip1` / `ext` / `dup`），不合的道逐个
/// `ins v.T[i], v.T[j]` 补上（源里没对齐道的字段先把源 `ext` 到位，同源同挪法共用一条），取总条数最少的；总共不超过 2 条（用到两个源时 3 条，同 `tbl` 两次加 `orr`）才用，否则留给 `tbl`。
/// 同 LLVM 的 AArch64 洗牌降级（先认单指令形状，再认 `ins` 补道，最后 `tbl`）；结构体字段的整块读（几个字段交错）
/// 就是这样拆
struct VShuffleIns {
    x: IselExp,
}

impl<'a> Rule<'a> for VShuffleIns {
    type Root = llvm::ShuffleVectorOp;
    const BENEFIT: u16 = 1;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ssa().value(r.v1).ty().clone();
        let Some((lane, float)) = lanes(rw.ssa().interners().legacy_type(r.res)) else { return false };
        if lanes(&src) != Some((lane, float)) || is_mask(rw.ssa().interners().legacy_type(r.res)) || is_mask(&src) {
            return false;
        }
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        let n0 = count(lane);
        if mask.len() != n0 as usize || mask.iter().flatten().any(|&k| k >= 2 * n0) {
            return false;
        }
        // 各道都取同一道：[`VShuffle`] 的 `dup`（源已经铺满时什么都不出）
        if let Some(&Some(k)) = mask.iter().find(|x| x.is_some())
            && mask.iter().all(|x| x.is_none_or(|x| x == k))
        {
            return false;
        }
        // 两个源是同一个值：第 k 字节与第 k + 16 字节相同
        let same = r.v1 == r.v2;
        let norm = |k: u32| if same { k % 16 } else { k };
        // 每种道宽一个方案：（道宽，各道起始字节，基底，不合的道，要的 `ext`（源, 字节数），总条数）
        let plans = [64, 32, 16, 8].into_iter().filter(|&w| w >= lane).filter_map(|w| {
            let st = lane_starts(&mask, lane, w)?;
            let (n, wb) = (128 / w, w / 8);
            let mut bases = alloc::vec![Base::Src(0), Base::Src(1)];
            for swap in [false, true] {
                bases.extend([Base::Uzp { hi: false, swap }, Base::Uzp { hi: true, swap }, Base::Zip { swap }]);
                bases.extend((1..n).map(|k| Base::Ext { k, swap }));
            }
            bases.extend(st.iter().flatten().filter(|&&s| s % wb == 0).map(|&s| Base::Dup(s / wb)));
            let plan = |b: Base| {
                let miss: Vec<(u32, u32)> = st.iter().enumerate().filter_map(|(i, s)| {
                    let s = (*s)?;
                    (norm(b.lane(i as u32, n) * wb) != norm(s)).then_some((i as u32, norm(s)))
                }).collect();
                // 起始字节没对齐道的：先把那个源 `ext` 成第 i 道正好是它（同一源同一挪法共用一条）
                let mut exts: Vec<(u32, u32)> = miss.iter().filter(|&&(_, s)| s % wb != 0).map(|&(i, s)| (s / 16, (s % 16 + 16 - i * wb) % 16)).collect();
                exts.sort_unstable();
                exts.dedup();
                let total = b.cost() + miss.len() as u32 + exts.len() as u32;
                (b, miss, exts, total)
            };
            // 条数相同时少用 `ins`：它与基底同一个寄存器，基底之后还有用时寄存器分配要先拷贝
            let (b, miss, exts, total) = bases.into_iter().map(plan).min_by_key(|p| (p.3, p.1.len()))?;
            Some((w, b, miss, exts, total))
        });
        // 总条数最少的道宽（相同时取宽的）
        let Some((w, best, miss, exts, total)) = plans.min_by_key(|p| p.4) else { return false };
        let wb = w / 8;
        let two = !same && mask.iter().flatten().any(|&k| k < n0) && mask.iter().flatten().any(|&k| k >= n0);
        if total == 0 || total > if two { 3 } else { 2 } {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.v1), e.get(r.v2)) else { return false };
        let shifted: Vec<((u32, u32), ValueId)> = exts
            .iter()
            .map(|&(src, k)| {
                let s = if src == 0 { a } else { b };
                ((src, k), e.v(&aarch64::ExtV { rn: s, rm: s, imm: UImm::<4>(k), rd: VB, ..Default::default() }))
            })
            .collect();
        let mut v = best.emit(&mut e, w, a, b);
        for (i, s) in miss {
            let (src, j) = if s % wb == 0 {
                (if s < 16 { a } else { b }, (s % 16) / wb)
            } else {
                let k = (s % 16 + 16 - i * wb) % 16;
                let Some(&(_, t)) = shifted.iter().find(|&&(x, _)| x == (s / 16, k)) else { return false };
                (t, i)
            };
            v = ins_lane(&mut e, w, v, src, i, j);
        }
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `zext` / `sext` 的源是 128 位向量取低半 / 高半的 `shufflevector`（循环向量化逐级加宽、rustc 后端的 64 位向量都这样写，
/// 同 LLVM 的 `uxtl` / `uxtl2`）：低半 `ushll` / `sshll`，高半 `ushll2` / `sshll2`，道宽 8 / 16 / 32 → 翻倍。
/// 中间那个 64 位的洗牌随后没人用，收尾时删掉
struct VWidenHalf<T> {
    signed: bool,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VWidenHalf<T> {
    const fn new(signed: bool, x: IselExp) -> Self {
        Self { signed, _t: core::marker::PhantomData, x }
    }
}

/// `op` 所在的块跳回自己（单块循环）
fn in_self_loop(e: &Emit<'_, '_, '_>, op: OpId) -> bool {
    let ssa = e.rw.ssa();
    let Some(b) = ssa.op(op).parent_block() else { return false };
    ssa.block(b).last_op().is_some_and(|t| ssa.op(t).successors().contains(&b))
}

/// `v` 直接是从内存读出来的：已选成 aarch64 的读（`ldr` / `ldp` / `ld1` 一类），或还包着 `llvm.load` 的转换
fn loaded(e: &Emit<'_, '_, '_>, v: ValueId) -> bool {
    let ssa = e.rw.ssa();
    let Some(d) = ssa.value(v).defining_op() else { return false };
    if ssa.op(d).name().starts_with("aarch64.ld") {
        return true;
    }
    ssa.value(v)
        .defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
        .is_some_and(|c| c.inputs.iter().any(|&x| ssa.value(x).defining::<llvm::LoadOp>().is_some()))
}

fn widen_half(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let Some((r, false)) = lanes(res) else { return false };
    if is_mask(res) {
        return false;
    }
    let Some(sh) = rw.ssa().value(arg).defining::<llvm::ShuffleVectorOp>() else { return false };
    let src = rw.ssa().value(sh.v1).ty().clone();
    let Some((l, false)) = lanes(&src) else { return false };
    if is_mask(&src) || r != 2 * l {
        return false;
    }
    let Some(mask) = shuffle_mask(&sh.mask) else { return false };
    let half = count(l) / 2;
    let hi = if mask.iter().enumerate().all(|(k, m)| *m == Some(k as u32)) {
        false
    } else if mask.iter().enumerate().all(|(k, m)| *m == Some(half + k as u32)) {
        true
    } else {
        return false;
    };
    if mask.len() != half as usize {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let Some(rn) = e.get(sh.v1) else { return false };
    // u8 → u32 两级半宽扩展（`ushll` 出的 8h 再取半）在单块循环里：`tbl` 一条，下标表（第 i 道取一个字节、其余字节越界
    // 取 0）是常量、提到循环外（同 LLVM 的 optimizeExtendOrTruncateConversion：只在循环里这样做；kern::ops::sum_u8 LLVM 正是
    // tbl + uaddw，删掉它 59673d039 让 sum_u8 慢 15%）。只在被扩展的字节向量直接是读出来的时候用（对照 LLVM：sum_u8 的字节来自
    // ldp q，用 tbl；sext_zext / struct_aos 的来自 uzp 解交错，LLVM 全是 ushll，用了 tbl 四个表各占一个 q 寄存器、溢出变多，
    // a9e4d16ec 的"环里没有符号扩展"判定拦不住 struct_aos）
    if l == 16 && !signed && in_self_loop(&e, op) {
        let inner = {
            let v = e.rw.ssa().value(rn);
            v.defining::<aarch64::UshllV8b>().map(|u| (u.rn, false)).or_else(|| v.defining::<aarch64::Ushll2V16b>().map(|u| (u.rn, true)))
        };
        if let Some((src, inner_hi)) = inner.filter(|&(src, _)| loaded(&e, src)) {
            let base = if inner_hi { 8 } else { 0 } + if hi { 4 } else { 0 };
            let mut t = u128::MAX;
            for i in 0..4u32 {
                t &= !(0xffu128 << (32 * i));
                t |= u128::from(base + i) << (32 * i);
            }
            let idx = const128(&mut e, t);
            let v = e.v(&aarch64::Tbl1V { rn: src, rm: idx, rd: VB, ..Default::default() });
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
    }
    let w = match (l, hi, signed) {
        (8, false, false) => e.v(&aarch64::UshllV8b { rn, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, false, false) => e.v(&aarch64::UshllV4h { rn, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, false, false) => e.v(&aarch64::UshllV2s { rn, rd: aarch64::V2d::default(), ..Default::default() }),
        (8, true, false) => e.v(&aarch64::Ushll2V16b { rn, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, true, false) => e.v(&aarch64::Ushll2V8h { rn, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, true, false) => e.v(&aarch64::Ushll2V4s { rn, rd: aarch64::V2d::default(), ..Default::default() }),
        (8, false, true) => e.v(&aarch64::SshllV8b { rn, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, false, true) => e.v(&aarch64::SshllV4h { rn, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, false, true) => e.v(&aarch64::SshllV2s { rn, rd: aarch64::V2d::default(), ..Default::default() }),
        (8, true, true) => e.v(&aarch64::Sshll2V16b { rn, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, true, true) => e.v(&aarch64::Sshll2V8h { rn, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, true, true) => e.v(&aarch64::Sshll2V4s { rn, rd: aarch64::V2d::default(), ..Default::default() }),
        _ => return false,
    };
    Cast::replace(e.rw, op, &[w]);
    true
}

impl<'a> Rule<'a> for VWidenHalf<llvm::ZExtOp> {
    type Root = llvm::ZExtOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        widen_half(rw, op, self.signed, r.arg, &res, self.x)
    }
}

impl<'a> Rule<'a> for VWidenHalf<llvm::SExtOp> {
    type Root = llvm::SExtOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        widen_half(rw, op, self.signed, r.arg, &res, self.x)
    }
}

/// 已选成 `ushll{2}` / `sshll{2}` 的加宽值
#[derive(Clone, Copy, PartialEq, Eq)]
struct Widened {
    /// 加宽前的 128 位向量（取它的低半或高半）
    src: ValueId,
    /// 取的是高半（`*2` 形式）
    hi: bool,
    /// 加宽前的道宽（8 / 16 / 32）
    from: u32,
    signed: bool,
}

impl Widened {
    /// 两个加宽值能合成一条（同一半、同道宽、同符号）
    fn pairs(self, o: Self) -> bool {
        self.hi == o.hi && self.from == o.from && self.signed == o.signed
    }
}

/// 已选成 `ushll{2}` / `sshll{2}` 的值（见 `widen_half`）
fn widened(e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<Widened> {
    let w = widened_raw(e, v)?;
    Some(high_of(e, w))
}

/// 低半加宽的源其实是另一个向量的高半（`ext #8` 挪下来，可能再经 `fmov d, d`，rustc 后端的 `vget_high` 就是这样）：
/// 改记成那个向量的高半，用 `*2` 形式直接读（同 LLVM 的 `umull2` / `umlal2`）；只是 `fmov d, d` 取的低半就直接读原向量
fn high_of(e: &Emit<'_, '_, '_>, w: Widened) -> Widened {
    if w.hi {
        return w;
    }
    let ssa = e.rw.ssa();
    // 先剥掉还没消掉的类型转换（`fmov d` 的结果是 d，这里要的是 q，`get` 接了一个转换，收尾时才对上）
    let mut s = w.src;
    while let Some(c) = ssa.value(s).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
        && let [x] = c.inputs[..]
    {
        s = x;
    }
    // `fmov d, d` 取的低 64 位
    let Some(f) = ssa.value(s).defining::<aarch64::Fmov>().filter(|f| f.rd.size == FpSize::D) else { return w };
    match ssa.value(f.rn).defining::<aarch64::ExtV>() {
        // 再往前是 `ext #8` 挪下来的高半：那个向量的高半
        Some(x) if x.rn == x.rm && x.imm == UImm::<4>(8) => Widened { src: x.rn, hi: true, ..w },
        // 只是取低半：加宽指令本来只读源的低 64 位，直接读原向量
        _ => Widened { src: f.rn, ..w },
    }
}

fn widened_raw(e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<Widened> {
    let x = e.get(v)?;
    widened_of(e, x)
}

/// 已转换的值 `x` 是 `ushll{2}` / `sshll{2}` 加宽出来的
fn widened_of(e: &Emit<'_, '_, '_>, x: ValueId) -> Option<Widened> {
    let ssa = e.rw.ssa();
    if let Some(u) = ssa.value(x).defining::<aarch64::UshllV8b>() {
        return Some(Widened { src: u.rn, hi: false, from: 8, signed: false });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::Ushll2V16b>() {
        return Some(Widened { src: u.rn, hi: true, from: 8, signed: false });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::SshllV8b>() {
        return Some(Widened { src: u.rn, hi: false, from: 8, signed: true });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::Sshll2V16b>() {
        return Some(Widened { src: u.rn, hi: true, from: 8, signed: true });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::UshllV4h>() {
        return Some(Widened { src: u.rn, hi: false, from: 16, signed: false });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::Ushll2V8h>() {
        return Some(Widened { src: u.rn, hi: true, from: 16, signed: false });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::SshllV4h>() {
        return Some(Widened { src: u.rn, hi: false, from: 16, signed: true });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::Sshll2V8h>() {
        return Some(Widened { src: u.rn, hi: true, from: 16, signed: true });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::UshllV2s>() {
        return Some(Widened { src: u.rn, hi: false, from: 32, signed: false });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::Ushll2V4s>() {
        return Some(Widened { src: u.rn, hi: true, from: 32, signed: false });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::SshllV2s>() {
        return Some(Widened { src: u.rn, hi: false, from: 32, signed: true });
    }
    if let Some(u) = ssa.value(x).defining::<aarch64::Sshll2V4s>() {
        return Some(Widened { src: u.rn, hi: true, from: 32, signed: true });
    }
    None
}

/// 已选成 `umlal{2}` / `smlal{2}` 的值：（累加值，Vn，Vm，乘数的加宽方式）
fn mlal_parts(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<(ValueId, ValueId, ValueId, Widened)> {
    let ssa = e.rw.ssa();
    if let Some(m) = ssa.value(v).defining::<aarch64::UmlalV8b>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: false, from: 8, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Umlal2V16b>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: true, from: 8, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::SmlalV8b>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: false, from: 8, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Smlal2V16b>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: true, from: 8, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::UmlalV4h>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: false, from: 16, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Umlal2V8h>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: true, from: 16, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::SmlalV4h>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: false, from: 16, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Smlal2V8h>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: true, from: 16, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::UmlalV2s>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: false, from: 32, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Umlal2V4s>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: true, from: 32, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::SmlalV2s>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: false, from: 32, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Smlal2V4s>() {
        return Some((m.acc, m.rn, m.rm, Widened { src: m.rn, hi: true, from: 32, signed: true }));
    }
    None
}

/// `v` 的使用者数（原来 llvm 值留下、结果已没人用的类型转换不算）
fn live_uses(e: &Emit<'_, '_, '_>, v: ValueId) -> usize {
    let ssa = e.rw.ssa();
    ssa.value(v)
        .uses()
        .iter()
        .filter(|w| {
            let o = ssa.op(w.op);
            !(o.is::<mlirformat::dialects::builtin::UnrealizedConversionCast>() && o.results().iter().all(|&r| !ssa.value(r).has_uses()))
        })
        .count()
}

/// 已选成 `umull{2}` / `smull{2}` 的值：（Vn，Vm，两边的加宽方式）
fn widened_product(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<(ValueId, ValueId, Widened)> {
    let (a, b, w) = widened_product_raw(e, v)?;
    // 两个乘数都是别的向量的高半：改用它们的 `*2` 形式
    let (ha, hb) = (high_of(e, Widened { src: a, ..w }), high_of(e, Widened { src: b, ..w }));
    if !w.hi && ha.hi == hb.hi {
        return Some((ha.src, hb.src, ha));
    }
    Some((a, b, w))
}

fn widened_product_raw(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<(ValueId, ValueId, Widened)> {
    let ssa = e.rw.ssa();
    if let Some(m) = ssa.value(v).defining::<aarch64::UmullV8b>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: false, from: 8, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Umull2V16b>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: true, from: 8, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::SmullV8b>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: false, from: 8, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Smull2V16b>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: true, from: 8, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::UmullV4h>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: false, from: 16, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Umull2V8h>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: true, from: 16, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::SmullV4h>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: false, from: 16, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Smull2V8h>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: true, from: 16, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::UmullV2s>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: false, from: 32, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Umull2V4s>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: true, from: 32, signed: false }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::SmullV2s>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: false, from: 32, signed: true }));
    }
    if let Some(m) = ssa.value(v).defining::<aarch64::Smull2V4s>() {
        return Some((m.rn, m.rm, Widened { src: m.rn, hi: true, from: 32, signed: true }));
    }
    None
}

/// 加宽乘：`umull{2}` / `smull{2}`
fn mull(e: &mut Emit<'_, '_, '_>, w: Widened, rn: ValueId, rm: ValueId) -> Option<ValueId> {
    Some(match (w.from, w.signed, w.hi) {
        (8, false, false) => e.v(&aarch64::UmullV8b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, false, true) => e.v(&aarch64::Umull2V16b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, true, false) => e.v(&aarch64::SmullV8b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, true, true) => e.v(&aarch64::Smull2V16b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, false, false) => e.v(&aarch64::UmullV4h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, false, true) => e.v(&aarch64::Umull2V8h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, true, false) => e.v(&aarch64::SmullV4h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, true, true) => e.v(&aarch64::Smull2V8h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, false, false) => e.v(&aarch64::UmullV2s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, false, true) => e.v(&aarch64::Umull2V4s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, true, false) => e.v(&aarch64::SmullV2s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, true, true) => e.v(&aarch64::Smull2V4s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        _ => return None,
    })
}

/// 加宽乘加：`umlal{2}` / `smlal{2}`
fn mlal(e: &mut Emit<'_, '_, '_>, w: Widened, acc: ValueId, rn: ValueId, rm: ValueId) -> Option<ValueId> {
    Some(match (w.from, w.signed, w.hi) {
        (8, false, false) => e.v(&aarch64::UmlalV8b { acc, rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, false, true) => e.v(&aarch64::Umlal2V16b { acc, rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, true, false) => e.v(&aarch64::SmlalV8b { acc, rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, true, true) => e.v(&aarch64::Smlal2V16b { acc, rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, false, false) => e.v(&aarch64::UmlalV4h { acc, rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, false, true) => e.v(&aarch64::Umlal2V8h { acc, rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, true, false) => e.v(&aarch64::SmlalV4h { acc, rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, true, true) => e.v(&aarch64::Smlal2V8h { acc, rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, false, false) => e.v(&aarch64::UmlalV2s { acc, rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, false, true) => e.v(&aarch64::Umlal2V4s { acc, rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, true, false) => e.v(&aarch64::SmlalV2s { acc, rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, true, true) => e.v(&aarch64::Smlal2V4s { acc, rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        _ => return None,
    })
}

/// 加宽加：`uaddw{2}` / `saddw{2}`（`rn` 是宽的一边）
fn addw(e: &mut Emit<'_, '_, '_>, w: Widened, rn: ValueId, rm: ValueId) -> Option<ValueId> {
    Some(match (w.from, w.signed, w.hi) {
        (8, false, false) => e.v(&aarch64::UaddwV8b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, false, true) => e.v(&aarch64::Uaddw2V16b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, true, false) => e.v(&aarch64::SaddwV8b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (8, true, true) => e.v(&aarch64::Saddw2V16b { rn, rm, rd: aarch64::V8h::default(), ..Default::default() }),
        (16, false, false) => e.v(&aarch64::UaddwV4h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, false, true) => e.v(&aarch64::Uaddw2V8h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, true, false) => e.v(&aarch64::SaddwV4h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (16, true, true) => e.v(&aarch64::Saddw2V8h { rn, rm, rd: aarch64::V4s::default(), ..Default::default() }),
        (32, false, false) => e.v(&aarch64::UaddwV2s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, false, true) => e.v(&aarch64::Uaddw2V4s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, true, false) => e.v(&aarch64::SaddwV2s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        (32, true, true) => e.v(&aarch64::Saddw2V4s { rn, rm, rd: aarch64::V2d::default(), ..Default::default() }),
        _ => return None,
    })
}

/// 结果道宽 16 / 32 / 64 的整数向量（加宽指令的结果）
fn widen_lanes(t: &Type<'_>) -> bool {
    matches!(lanes(t), Some((16 | 32 | 64, false))) && !is_mask(t)
}

/// 整数向量的 `mul`，两个操作数是同一半、同道宽、同符号的加宽值：`umull{2}` / `smull{2}`（同 LLVM 的
/// `AArch64ISD::UMULL` / `SMULL`）
struct VMulWiden {
    x: IselExp,
}

impl<'a> Rule<'a> for VMulWiden {
    type Root = llvm::MulOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !widen_lanes(rw.ssa().interners().legacy_type(r.res)) {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (widened(&mut e, r.lhs), widened(&mut e, r.rhs)) else { return false };
        if !a.pairs(b) {
            return false;
        }
        let Some(v) = mull(&mut e, a, a.src, b.src) else { return false };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 整数向量的 `add`：一边是加宽乘的积 → `umlal{2}` / `smlal{2}`；否则一边是加宽值 → `uaddw{2}` / `saddw{2}`
/// （单独的乘积 / 加宽那条没人用就删了）
struct VMulAddWiden {
    x: IselExp,
}

impl<'a> Rule<'a> for VMulAddWiden {
    type Root = llvm::AddOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !widen_lanes(rw.ssa().interners().legacy_type(r.res)) {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let (Some(x), Some(y)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        // `s + mlal(wide(c), a, b)`（中端把 `(s + c) + a·b` 结合成了 `s + (c + a·b)`）：重新结合成
        // `mlal(addw(s, c), a, b)`——`sshll` + `smlal` + `add` 三条变成 `saddw` + `smlal` 两条（同 LLVM）
        {
            for (s, t) in [(x, y), (y, x)] {
                if let Some((acc, a, b, w)) = mlal_parts(&e, t)
                    && live_uses(&e, t) == 1
                    && let Some(c) = widened_of(&e, acc)
                    && c.from == w.from
                    && live_uses(&e, acc) == 1
                    && let Some(sum) = addw(&mut e, c, s, c.src)
                    && let Some(v) = mlal(&mut e, w, sum, a, b)
                {
                    Cast::replace(e.rw, op, &[v]);
                    return true;
                }
            }
        }
        let v = match (widened_product(&e, y), widened_product(&e, x)) {
            (Some((a, b, w)), _) => mlal(&mut e, w, x, a, b),
            (None, Some((a, b, w))) => mlal(&mut e, w, y, a, b),
            (None, None) => match (widened(&mut e, r.rhs), widened(&mut e, r.lhs)) {
                (Some(w), _) => addw(&mut e, w, x, w.src),
                (None, Some(w)) => addw(&mut e, w, y, w.src),
                (None, None) => None,
            },
        };
        let Some(v) = v else { return false };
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

/// 向量归约（循环向量化的收尾，只在出循环时做一次）：两两折半——`ext #k` 把高 k 字节挪到低处与自身合并，
/// k 从 8 字节减半到一道宽，最后取第 0 道（同 LLVM 对没有 `addv` 一类指令的道宽的展开）。
/// `i1` 向量只做与 / 或 / 异或（各道全 0 / 全 1，结果取最低位）
fn reduce(rw: &mut Rewriter<'_, '_>, op: OpId, k: Red, v: ValueId, x: IselExp) -> bool {
    let ty = rw.ty_of(v);
    let Some((lane, false)) = lanes(ty) else { return false };
    let mask = is_mask(ty);
    if mask && !matches!(k, Red::Int(IBin::And | IBin::Or | IBin::Xor)) {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let Some(mut x) = e.get(v) else { return false };
    let mut bytes = 8;
    while bytes * 8 >= lane {
        let t = e.v(&aarch64::ExtV { rn: x, rm: x, imm: UImm::<4>(bytes), rd: VB, ..Default::default() });
        x = match k {
            Red::Int(b) => ivec(&mut e, b, lane, x, t),
            Red::MinMax { unsigned, max } => minmax_vec(&mut e, unsigned, max, lane, x, t),
        };
        bytes /= 2;
    }
    let r = extract(&mut e, x, lane, false, mask, 0);
    Cast::replace(e.rw, op, &[r]);
    true
}

/// 向量归约的规则：根是 llvm op `T`
struct VReduce<T> {
    k: Red,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VReduce<T> {
    const fn new(k: Red, x: IselExp) -> Self {
        Self { k, _t: core::marker::PhantomData, x }
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceAddOp> {
    type Root = llvm::VectorReduceAddOp;

    fn rewrite(&self, r: &llvm::VectorReduceAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceMulOp> {
    type Root = llvm::VectorReduceMulOp;

    fn rewrite(&self, r: &llvm::VectorReduceMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceAndOp> {
    type Root = llvm::VectorReduceAndOp;

    fn rewrite(&self, r: &llvm::VectorReduceAndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceOrOp> {
    type Root = llvm::VectorReduceOrOp;

    fn rewrite(&self, r: &llvm::VectorReduceOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceXorOp> {
    type Root = llvm::VectorReduceXorOp;

    fn rewrite(&self, r: &llvm::VectorReduceXorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceSMaxOp> {
    type Root = llvm::VectorReduceSMaxOp;

    fn rewrite(&self, r: &llvm::VectorReduceSMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceSMinOp> {
    type Root = llvm::VectorReduceSMinOp;

    fn rewrite(&self, r: &llvm::VectorReduceSMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceUMaxOp> {
    type Root = llvm::VectorReduceUMaxOp;

    fn rewrite(&self, r: &llvm::VectorReduceUMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

impl<'a> Rule<'a> for VReduce<llvm::VectorReduceUMinOp> {
    type Root = llvm::VectorReduceUMinOp;

    fn rewrite(&self, r: &llvm::VectorReduceUMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reduce(rw, op, self.k, r.in_, self.x)
    }
}

/// 短向量的（道宽, 道数）：寄存器低位、不到 128 位的整数向量（SPEC 12.20）；其余为 `None`
fn short_lanes(t: &Type<'_>) -> Option<(u32, u32)> {
    match Class::of(t)? {
        Class::V { lane, float: false, bits } if !is_mask(t) => Some((lane, bits / lane)),
        _ => None,
    }
}

/// 各道从 `from` 位逐级加宽到 `to` 位：每级 `ushll` / `sshll` 把低 64 位的各道翻倍（同 LLVM 的 `uxtl` 链）
fn widen(e: &mut Emit<'_, '_, '_>, v: ValueId, from: u32, to: u32, signed: bool) -> Option<ValueId> {
    let (mut x, mut l) = (v, from);
    while l < to {
        x = match (l, signed) {
            (8, false) => e.v(&aarch64::UshllV8b { rn: x, rd: aarch64::V8h::default(), ..Default::default() }),
            (16, false) => e.v(&aarch64::UshllV4h { rn: x, rd: aarch64::V4s::default(), ..Default::default() }),
            (32, false) => e.v(&aarch64::UshllV2s { rn: x, rd: aarch64::V2d::default(), ..Default::default() }),
            (8, true) => e.v(&aarch64::SshllV8b { rn: x, rd: aarch64::V8h::default(), ..Default::default() }),
            (16, true) => e.v(&aarch64::SshllV4h { rn: x, rd: aarch64::V4s::default(), ..Default::default() }),
            (32, true) => e.v(&aarch64::SshllV2s { rn: x, rd: aarch64::V2d::default(), ..Default::default() }),
            _ => return None,
        };
        l *= 2;
    }
    Some(x)
}

/// 各道从 `from` 位逐级截到 `to` 位：每级 `xtn` 把各道减半、放进低 64 位
fn narrow(e: &mut Emit<'_, '_, '_>, v: ValueId, from: u32, to: u32) -> Option<ValueId> {
    let (mut x, mut l) = (v, from);
    while l > to {
        // 源是只给这次截断用的常量逻辑右移、移位量不超过窄的道宽：合成 `shrn #n`（同 LLVM 的 `vshrn_n`）
        let ssa = e.rw.ssa();
        let single = ssa.value(x).uses().len() == 1;
        let shrn = match l {
            16 => ssa.value(x).defining::<aarch64::UshrV8h>().filter(|u| single && u.sh.0 <= 8).map(|u| (u.rn, u.sh.0)),
            32 => ssa.value(x).defining::<aarch64::UshrV4s>().filter(|u| single && u.sh.0 <= 16).map(|u| (u.rn, u.sh.0)),
            64 => ssa.value(x).defining::<aarch64::UshrV2d>().filter(|u| single && u.sh.0 <= 32).map(|u| (u.rn, u.sh.0)),
            _ => None,
        };
        if let Some((rn, n)) = shrn {
            x = match l {
                16 => e.v(&aarch64::ShrnV8b { rn, sh: RShift::<8>(n), rd: aarch64::V8b::default(), ..Default::default() }),
                32 => e.v(&aarch64::ShrnV4h { rn, sh: RShift::<16>(n), rd: aarch64::V4h::default(), ..Default::default() }),
                _ => e.v(&aarch64::ShrnV2s { rn, sh: RShift::<32>(n), rd: aarch64::V2s::default(), ..Default::default() }),
            };
            l /= 2;
            continue;
        }
        x = match l {
            16 => e.v(&aarch64::XtnV8b { rn: x, rd: aarch64::V8b::default(), ..Default::default() }),
            32 => e.v(&aarch64::XtnV4h { rn: x, rd: aarch64::V4h::default(), ..Default::default() }),
            64 => e.v(&aarch64::XtnV2s { rn: x, rd: aarch64::V2s::default(), ..Default::default() }),
            _ => return None,
        };
        l /= 2;
    }
    Some(x)
}

/// 向量的（道宽, 道数）：整向量或短向量（整数、非掩码）
fn int_lanes(t: &Type<'_>) -> Option<(u32, u32)> {
    match lanes(t) {
        Some((lane, false)) if !is_mask(t) => Some((lane, count(lane))),
        Some(_) => None,
        None => short_lanes(t),
    }
}

/// `zext` / `sext`（道数不变、道加宽，源是短向量）：逐级 `ushll` / `sshll`
fn ext_short(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>, x: IselExp) -> bool {
    let from = rw.ty_of(arg);
    let (Some((l, n)), Some((r, m))) = (short_lanes(from), int_lanes(res)) else { return false };
    if n != m || r <= l {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let Some(x) = e.get(arg) else { return false };
    let Some(v) = widen(&mut e, x, l, r, signed) else { return false };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 短向量的加宽：根是 `zext` / `sext`
struct VExtShort<T> {
    signed: bool,
    _t: core::marker::PhantomData<fn() -> T>,
    x: IselExp,
}

impl<T> VExtShort<T> {
    const fn new(signed: bool, x: IselExp) -> Self {
        Self { signed, _t: core::marker::PhantomData, x }
    }
}

impl<'a> Rule<'a> for VExtShort<llvm::ZExtOp> {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ext_short(rw, op, self.signed, r.arg, &res, self.x)
    }
}

impl<'a> Rule<'a> for VExtShort<llvm::SExtOp> {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        ext_short(rw, op, self.signed, r.arg, &res, self.x)
    }
}

/// `trunc`（道数不变、道变窄，结果是短向量）：逐级 `xtn`
struct VTruncShort {
    x: IselExp,
}

impl<'a> Rule<'a> for VTruncShort {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let from = rw.ty_of(r.arg);
        let (Some((l, n)), Some((t, m))) = (int_lanes(from), short_lanes(rw.ssa().interners().legacy_type(r.res))) else { return false };
        if n != m || t >= l {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let Some(x) = e.get(r.arg) else { return false };
        let Some(v) = narrow(&mut e, x, l, t) else { return false };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 向量 `bswap`（整向量或 64 位短向量，道宽 16 / 32 / 64）：`rev16` / `rev32` / `rev64`（同 LLVM）
struct VByteSwap {
    x: IselExp,
}

impl<'a> Rule<'a> for VByteSwap {
    type Root = llvm::ByteSwapOp;

    fn rewrite(&self, r: &llvm::ByteSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(Class::V { lane, float: false, bits: bits @ (64 | 128) }) = Class::of(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let Some(rn) = e.get(r.in_) else { return false };
        let rd = aarch64::VBytes { q: bits == 128, num: None };
        let v = match lane {
            16 => e.v(&aarch64::Rev16V { rn, rd, ..Default::default() }),
            32 => e.v(&aarch64::Rev32V { rn, rd, ..Default::default() }),
            64 => e.v(&aarch64::Rev64V { rn, rd, ..Default::default() }),
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 两个 64 位短向量拼成一个 128 位向量（`shufflevector a, b, [0, 1, …, 2n-1]`，道宽、整数 / 浮点不限）：
/// `zip1 v.2d, a, b`（两个源的低 64 位依次放进结果，同 LLVM 的 `mov v.d[1], b.d[0]`，一条）
struct VConcat {
    x: IselExp,
}

impl<'a> Rule<'a> for VConcat {
    type Root = llvm::ShuffleVectorOp;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ty_of(r.v1);
        let (Some(Class::V { lane, float, bits: 64 }), Some(Class::V { lane: rl, float: rf, bits: 128 })) = (Class::of(src), Class::of(rw.ssa().interners().legacy_type(r.res))) else { return false };
        if lane != rl || float != rf || is_mask(src) {
            return false;
        }
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        if mask.len() != count(lane) as usize || !mask.iter().enumerate().all(|(i, m)| m.is_none_or(|k| k as usize == i)) {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.v1), e.get(r.v2)) else { return false };
        let v = concat_halves(&mut e, a, b);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 从 128 位向量取连续的一段成 64 位短向量（`shufflevector a, b, [s, s+1, …]`，结果道数是源的一半，道宽、整数 / 浮点
/// 不限）：短向量放在 q 寄存器的低 64 位，所以从字节 0 起就是源本身，否则 `ext` 把那段挪到低位（两个源拼起来的第 `s`
/// 道起；落在 b 里时 `ext b, b`）。`vget_low` / `vget_high` 和循环向量化取一半都是这样（同 LLVM 的 `ext #8` / 直接用 d）
struct VShuffleHalf {
    x: IselExp,
}

impl<'a> Rule<'a> for VShuffleHalf {
    type Root = llvm::ShuffleVectorOp;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ty_of(r.v1);
        let (Some(Class::V { lane, float, bits: 128 }), Some(Class::V { lane: rl, float: rf, bits: 64 })) = (Class::of(src), Class::of(rw.ssa().interners().legacy_type(r.res))) else { return false };
        if lane != rl || float != rf || is_mask(src) || is_mask(rw.ssa().interners().legacy_type(r.res)) {
            return false;
        }
        let Some(mask) = shuffle_mask(&r.mask) else { return false };
        let (n, m) = (count(lane), count(lane) / 2);
        if mask.len() != m as usize {
            return false;
        }
        // 只给加宽用的取一半留给 [`VWidenHalf`]（`ushll` / `ushll2` 直接读源的低半 / 高半，不用先挪）
        let res = rw.ssa().op(op).result(0);
        if rw.ssa().value(res).uses().iter().all(|u| rw.ssa().op(u.op).is::<llvm::ZExtOp>() || rw.ssa().op(u.op).is::<llvm::SExtOp>()) {
            return false;
        }
        // 连续的一段：第一个定下的道推出起点 s，其余（不定的随它）都得对上；整段不能跨过两个源的拼接末尾
        let Some((i0, k0)) = mask.iter().enumerate().find_map(|(i, k)| k.map(|k| (i as u32, k))) else { return false };
        let Some(s) = k0.checked_sub(i0) else { return false };
        if s + m > 2 * n || !mask.iter().enumerate().all(|(i, k)| k.is_none_or(|k| k == s + i as u32)) {
            return false;
        }
        let lb = lane / 8;
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.v1), e.get(r.v2)) else { return false };
        let off = s * lb;
        let v = match off {
            0 => a,
            16 => b,
            1..=15 => e.v(&aarch64::ExtV { rn: a, rm: b, imm: UImm::<4>(off), rd: VB, ..Default::default() }),
            _ => e.v(&aarch64::ExtV { rn: b, rm: b, imm: UImm::<4>(off - 16), rd: VB, ..Default::default() }),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `fpext <2 x f32> → <2 x f64>`（源是短向量）：`fcvtl`
struct VFpExt {
    x: IselExp,
}

impl<'a> Rule<'a> for VFpExt {
    type Root = llvm::FPExtOp;

    fn rewrite(&self, r: &llvm::FPExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let from = rw.ty_of(r.arg);
        let ok = matches!(Class::of(from), Some(Class::V { lane: 32, float: true, bits: 64 })) && matches!(Class::of(rw.ssa().interners().legacy_type(r.res)), Some(Class::V { lane: 64, float: true, bits: 128 }));
        if !ok {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let Some(rn) = e.get(r.arg) else { return false };
        let v = e.v(&aarch64::FcvtlV2s { rn, rd: aarch64::V2d::default(), ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `fptrunc <2 x f64> → <2 x f32>`（结果是短向量）：`fcvtn`
struct VFpTrunc {
    x: IselExp,
}

impl<'a> Rule<'a> for VFpTrunc {
    type Root = llvm::FPTruncOp;

    fn rewrite(&self, r: &llvm::FPTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let from = rw.ty_of(r.arg);
        let ok = matches!(Class::of(from), Some(Class::V { lane: 64, float: true, bits: 128 })) && matches!(Class::of(rw.ssa().interners().legacy_type(r.res)), Some(Class::V { lane: 32, float: true, bits: 64 }));
        if !ok {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let Some(rn) = e.get(r.arg) else { return false };
        let v = e.v(&aarch64::FcvtnV2d { rn, rd: aarch64::V2s::default(), ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

pub(super) fn register(t: &mut RuleTable, x: IselExp) {
    t.add(VExtShort::<llvm::ZExtOp>::new(false, x)).add(VExtShort::<llvm::SExtOp>::new(true, x)).add(VTruncShort { x });
    t.add(VFpExt { x }).add(VFpTrunc { x }).add(VByteSwap { x }).add(VConcat { x }).add(VShuffleHalf { x });
    t.add(VReduce::<llvm::VectorReduceAddOp>::new(Red::Int(IBin::Add), x))
        .add(VReduce::<llvm::VectorReduceMulOp>::new(Red::Int(IBin::Mul), x))
        .add(VReduce::<llvm::VectorReduceAndOp>::new(Red::Int(IBin::And), x))
        .add(VReduce::<llvm::VectorReduceOrOp>::new(Red::Int(IBin::Or), x))
        .add(VReduce::<llvm::VectorReduceXorOp>::new(Red::Int(IBin::Xor), x))
        .add(VReduce::<llvm::VectorReduceSMaxOp>::new(Red::MinMax { unsigned: false, max: true }, x))
        .add(VReduce::<llvm::VectorReduceSMinOp>::new(Red::MinMax { unsigned: false, max: false }, x))
        .add(VReduce::<llvm::VectorReduceUMaxOp>::new(Red::MinMax { unsigned: true, max: true }, x))
        .add(VReduce::<llvm::VectorReduceUMinOp>::new(Red::MinMax { unsigned: true, max: false }, x));
    t.add(VShuffleSpecial { x }).add(VShuffleIns { x }).add(VWidenHalf::<llvm::ZExtOp>::new(false, x)).add(VWidenHalf::<llvm::SExtOp>::new(true, x)).add(VMulWiden { x }).add(VMulAddWiden { x });
    t.add(VInt::<llvm::AddOp>::new(IBin::Add, x));
    t.add(VInt::<llvm::SubOp>::new(IBin::Sub, x));
    t.add(VInt::<llvm::MulOp>::new(IBin::Mul, x));
    t.add(VInt::<llvm::AndOp>::new(IBin::And, x));
    t.add(VInt::<llvm::OrOp>::new(IBin::Or, x));
    t.add(VInt::<llvm::XOrOp>::new(IBin::Xor, x));
    t.add(VInt::<llvm::ShlOp>::new(IBin::Shl, x));
    t.add(VInt::<llvm::LShrOp>::new(IBin::LShr, x));
    t.add(VInt::<llvm::AShrOp>::new(IBin::AShr, x));
    t.add(VFloat::<llvm::FAddOp>::new(FBin::Add, x));
    t.add(VFloat::<llvm::FSubOp>::new(FBin::Sub, x));
    t.add(VFloat::<llvm::FMulOp>::new(FBin::Mul, x));
    t.add(VFloat::<llvm::FDivOp>::new(FBin::Div, x));
    t.add(VFNeg { x });
    t.add(VICmp { x });
    t.add(VFCmp { x });
    t.add(VSelect { x });
    t.add(VMinMax::<llvm::SMaxOp>::new(false, true, x));
    t.add(VMinMax::<llvm::SMinOp>::new(false, false, x));
    t.add(VMinMax::<llvm::UMaxOp>::new(true, true, x));
    t.add(VMinMax::<llvm::UMinOp>::new(true, false, x));
    t.add(VFMulAdd { x });
    t.add(VCvt::<llvm::SIToFPOp>::new(Cvt::SToF, x));
    t.add(VCvt::<llvm::UIToFPOp>::new(Cvt::UToF, x));
    t.add(VCvt::<llvm::FPToSIOp>::new(Cvt::FToS, x));
    t.add(VCvt::<llvm::FPToUIOp>::new(Cvt::FToU, x));
    t.add(VExtMask::<llvm::SExtOp>::new(false, x));
    t.add(VExtMask::<llvm::ZExtOp>::new(true, x));
    t.add(VBitcast { x }).add(VBitcastShort { x }).add(VBitcastWide { x });
    t.add(VConstant { x });
    t.add(VZero::<llvm::ZeroOp>::new(x));
    t.add(VZero::<llvm::PoisonOp>::new(x));
    t.add(VZero::<llvm::UndefOp>::new(x));
    t.add(VExtract { x });
    t.add(VInsert { x });
    t.add(VShuffle { x });
}
