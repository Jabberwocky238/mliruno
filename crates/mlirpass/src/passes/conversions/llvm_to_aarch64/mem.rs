//! 访存与地址的选指令规则：`load`、`store`、`getelementptr`、`mlir.addressof`。不是 pass。
//!
//! - 取数按位宽：`i1` / `i8` / `i16` / `i32` → `ldrsb` / `ldrsh` / `ldrsw`（符号扩展到 64 位，正合值的约定；`i1` 存的是
//!   0 / 1），`i64` / `ptr` → `ldr x`；`f32` / `f64` → `ldr s` / `ldr d`。存数 `strb` / `strh` / `str w` / `str x` /
//!   `str s` / `str d`。原子的（带 `ordering`）整数读写：acquire / seq_cst 读用 `ldar` 一族，release / seq_cst 写用
//!   `stlr` 一族（同 LLVM）；浮点的用屏障：acquire 取数之后、release 存数之前各一条 `dmb ish`，seq_cst 另在取数之前、存数之后各一条。
//! - 地址是"基址 ± 常量"（`add` / `sub` 立即数）时折进访存指令的偏移：放得进按大小缩放的无符号 12 位偏移就用它，
//!   否则 -256..256 时用不缩放的编码（`ldur` / `stur`，op 按偏移自己挑）。
//! - 整数访存的地址是 `add xd, xn, xm` 或 `add xd, xn, xm, lsl #log2(大小)` 时改用寄存器偏移 `[xn, xm{, lsl #n}]`
//!   （`add` 没别的使用者时随后被删掉）。
//! - `getelementptr` 按 [`LlvmTy`] 的布局算：常量部分合成一个偏移，动态下标按元素大小移位或乘。

use mlirformat::Reg;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId, ValueId, Ty, Context};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, FpSize, Fpr, GprW, GprX, Lo12};
use mlirformat::dialects::llvm::{self, AtomicOrdering};

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use crate::layout::LlvmTy;
use super::emit::{Class, Emit, XV, is_mask};
use crate::{Rewriter, Rule, RuleTable};

/// 访问 `size` 字节时偏移 `off` 能直接编码：按大小缩放的无符号 12 位，或不缩放的 -256..256（编码由 op 自己挑）
fn encodable(off: i64, size: i64) -> bool {
    (off >= 0 && off % size == 0 && off / size < 4096) || (-256..256).contains(&off)
}

/// `v` 是 `add` / `sub` 立即数（虚拟寄存器）时的（源，有符号的加数）
fn plus_imm(ctx: &Context, e: &Emit<'_, '_, '_>, v: ValueId) -> Option<(ValueId, i64)> {
    // 基址是 sp 以外的物理寄存器（入口块把实参拷进虚拟寄存器的 `add x, x0..x8, #0`）时不折：折了访存就直接读实参寄存器，
    // 它的活跃区间越过调用，分配器只好把它本身另外溢出、拷贝也合并不掉（json BTreeMap insert 的 sret 指针一个值三个家）
    let phys = |x: ValueId| aarch64::Gpr::from_type(ctx, e.rw.ssa().value(x).ty()).is_ok_and(|g| g.num.is_some_and(|n| n != 31));
    if let Some(a) = e.rw.ssa().value(v).defining::<aarch64::AddImm>()
        && let Lo12::Imm(k) = a.imm
        && !a.lsl12
        && a.rd.num.is_none()
        && !phys(a.rn)
    {
        Some((a.rn, k))
    } else if let Some(a) = e.rw.ssa().value(v).defining::<aarch64::SubImm>()
        && !a.lsl12
        && a.rd.num.is_none()
        && !phys(a.rn)
    {
        Some((a.rn, -i64::from(a.imm12)))
    } else {
        None
    }
}

/// 地址拆成（基址，偏移）：基址是 `add` / `sub` 立即数且偏移放得进时折进去。
/// 再往里折一层（帧对象 `sub v, sp_in, #off` 上的字段 `add v, #k`：合起来 `[sp_in, #k - off]`，同 LLVM 的
/// frame index + 常量偏移；按 SSA 值推，不按分配后的寄存器）。合起来放不下就只折外层。只折到 `sp`（帧对象）：别的基址上
/// 折两层会让外层地址与里层基址同时活着（regex PikeVM::search 的 `self + 0x18` 还要当实参传，读却改成以 `self` 为基址，
/// 寄存器不够就溢出到栈上，+16 ldr / +8 str）
fn address(ctx: &Context, e: &Emit<'_, '_, '_>, v: ValueId, size: i64) -> (ValueId, Lo12) {
    let Some((b, k)) = plus_imm(ctx, e, v) else { return (v, Lo12::Imm(0)) };
    if let Some((b2, k2)) = plus_imm(ctx, e, b)
        && aarch64::Gpr::from_type(ctx, e.rw.ssa().value(b2).ty()).is_ok_and(|g| g.num == Some(31))
        && let Some(t) = k.checked_add(k2)
        && encodable(t, size)
    {
        return (b2, Lo12::Imm(t));
    }
    if encodable(k, size) { (b, Lo12::Imm(k)) } else { (v, Lo12::Imm(0)) }
}

/// 排序 `o` 至少有 `min` 的语义（acq_rel 兼有 acquire 与 release，seq_cst 兼有一切）
fn at_least(o: Option<AtomicOrdering>, min: AtomicOrdering) -> bool {
    use AtomicOrdering::{AcqRel, Acquire, Release, SeqCst};
    match (o, min) {
        (Some(SeqCst), _) => true,
        (Some(AcqRel), Acquire | Release) => true,
        (Some(o), m) => o == m,
        (None, _) => false,
    }
}

/// `dmb ish`
pub(super) fn dmb(e: &mut Emit<'_, '_, '_>) {
    e.op(&aarch64::Dmb { imm: 11, ..Default::default() });
}

/// 访问的字节数
/// 地址是 `add xd, xn, xm{, lsl #log2(size)}`（虚拟结果、基址不是零寄存器）时的（基址，下标，是否移位）：
/// 访存改用寄存器偏移的编码 `[xn, xm{, lsl #n}]`（同 LLVM 的 `ro_Xindexed`）
/// 下标是 32 位扩展来的（`add x, x, w, sxtw|uxtw{ #n}`）时 option 为 6 / 2，即 `[xn, wm, sxtw{ #n}]`；否则 3（lsl）
fn reg_offset(ctx: &Context, e: &Emit<'_, '_, '_>, v: ValueId, size: i64) -> Option<(ValueId, ValueId, bool, u8)> {
    let val = e.rw.ssa().value(v);
    let (rn, rm, rd, amount, option) = if let Some(a) = val.defining::<aarch64::AddShift>() {
        if a.shift != 0 {
            return None;
        }
        (a.rn, a.rm, a.rd, a.amount, 3)
    } else {
        let a = val.defining::<aarch64::AddExt>()?;
        // uxtb / uxth 的源是窄读（`ldrb` / `ldrh`，W 写入时高位已清零）：同 uxtw（`ldrb w, [x, w, uxtw]`，同 LLVM 的
        // `ldrb w, [x9, x12]`）
        // 源已知不超过 0xff / 0xffff（窄读，或 `and` 掩码等，见 `known_max`）：高位本来就是 0
        let narrow_load = |o: u8| {
            let s = e.rw.ssa().value(a.rm);
            let b = s.defining::<aarch64::Ldrb>().is_some() || s.defining::<aarch64::LdrbReg>().is_some() || s.defining::<aarch64::LdrbPost>().is_some();
            let h = s.defining::<aarch64::Ldrh>().is_some() || s.defining::<aarch64::LdrhReg>().is_some() || s.defining::<aarch64::LdrhPost>().is_some();
            let limit = if o == 0 { 0xff } else { 0xffff };
            b || (o == 1 && h) || e.known_max(a.rm).is_some_and(|m| m <= limit)
        };
        let option = match a.option {
            2 | 6 => a.option,
            0 | 1 if narrow_load(a.option) => 2,
            _ => return None,
        };
        (a.rn, a.rm, a.rd, a.amount, option)
    };
    if !rd.wide || rd.num.is_some() || aarch64::Gpr::from_type(ctx, e.rw.ssa().value(rn).ty()).is_ok_and(|g| g.num == Some(31)) {
        return None;
    }
    // 下标是按访问宽度左移出来的（`lsl x, y, #log2 size`，只给这里用）：移位折进寻址；`y` 是 32 位零 / 符号扩展来的
    // （`ubfm / sbfm x, #0, #31`）或本身是 W 寄存器时再折进 uxtw / sxtw（同 LLVM 的 `ldrh w, [x, w, uxtw #1]`）
    if amount == 0 && option == 3 && size > 1 {
        let ssa = e.rw.ssa();
        if let Some(u) = ssa.value(rm).defining::<aarch64::Ubfm>()
            && u.rd.wide
            && u.imms < 63
            && u32::from(u.immr) == (64 - (63 - u32::from(u.imms))) % 64
            && 1i64 << (63 - u.imms) == size
            // 只给这里用：原来 llvm 值留下的类型转换（结果已没人用，收尾才删）不算
            && ssa
                .value(rm)
                .uses()
                .iter()
                .filter(|w| {
                    let o = ssa.op(w.op);
                    !(o.is::<mlirformat::dialects::builtin::UnrealizedConversionCast>() && o.results().iter().all(|&r| !ssa.value(r).has_uses()))
                })
                .count()
                == 1
        {
            let y = u.rn;
            let yv = ssa.value(y);
            if let Some(z) = yv.defining::<aarch64::Ubfm>().filter(|z| z.immr == 0 && z.imms == 31 && z.rd.wide) {
                return Some((rn, z.rn, true, 2));
            }
            if let Some(z) = yv.defining::<aarch64::Sbfm>().filter(|z| z.immr == 0 && z.imms == 31 && z.rd.wide) {
                return Some((rn, z.rn, true, 6));
            }
            if aarch64::Gpr::from_type(ctx, yv.ty()).is_ok_and(|g| !g.wide) {
                return Some((rn, y, true, 2));
            }
            return Some((rn, y, true, 3));
        }
    }
    match u32::from(amount) {
        0 => Some((rn, rm, false, option)),
        n if size > 1 && 1i64 << n == size => Some((rn, rm, true, option)),
        _ => None,
    }
}

const fn bytes(c: Class) -> Option<i64> {
    match c {
        Class::X(1 | 8) => Some(1),
        Class::X(16) => Some(2),
        Class::X(32) | Class::F32 => Some(4),
        Class::X(64) | Class::F64 => Some(8),
        Class::V { bits, .. } => Some((bits / 8) as i64),
        Class::X(_) => None,
    }
}

/// `op` 的结果有使用者、且都是 `sext`
pub(super) fn only_sext(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    use llvm::ICmpPredicate as P;
    let ssa = rw.ssa();
    let uses = ssa.value(ssa.op(op).results()[0]).uses();
    // 相等 / 有符号比较也要符号扩展过的两边（窄整数比较先 `sxth`，见 `cmp_int`）：取数直接符号
    // 扩展，比较就不用再扩展（deflate compress_inner 的 `ldrh; sxth; cmp`）
    let res = ssa.op(op).results()[0];
    // 相等比较的另一边已知零扩展（窄整数取数、`zext`，或已转换成 `ldrb` / `ldrh` / `ldr w` / `ubfm` / `and #mask` 的值）时
    // 两边都零扩展直接比更好，取数不改（memchr 搜索循环 `ldrb; cmp w, w17`）；否则两边要符号扩展，取数就直接 `ldrs*`
    let other_zero = |c: &llvm::ICmpOp| {
        let other = if c.lhs == res { c.rhs } else { c.lhs };
        let v = ssa.value(other);
        v.defining::<llvm::ZExtOp>().is_some()
            || v.defining::<llvm::LoadOp>().is_some()
            || v.defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>().is_some_and(|k| {
                k.inputs.first().and_then(|&x| ssa.value(x).defining_op()).is_some_and(|d| {
                    let o = ssa.op(d);
                    o.is::<aarch64::Ldrb>()
                        || o.is::<aarch64::Ldrh>()
                        || o.is::<aarch64::LdrbReg>()
                        || o.is::<aarch64::LdrhReg>()
                        || o.get::<aarch64::Ldr>().is_some_and(|l| matches!(l.rt, aarch64::DataReg::Gpr(g) if !g.wide))
                        || o.get::<aarch64::Ubfm>().is_some_and(|s| s.immr == 0)
                        || o.is::<aarch64::AndImm>()
                })
            })
    };
    let signed_use = |o: OpId| {
        ssa.op(o).is::<llvm::SExtOp>()
            || ssa.op(o).get::<llvm::ICmpOp>().is_some_and(|c| match c.predicate {
                    P::Slt | P::Sle | P::Sgt | P::Sge => true,
                    P::Eq | P::Ne => !other_zero(&c),
                    _ => false,
                })
    };
    !uses.is_empty() && uses.iter().all(|u| signed_use(u.op))
}

/// `llvm.intr.threadlocal.address(addressof @x)`：TLS 的 Local Exec 模型（可执行文件里定义的线程局部量）：
/// `mrs xd, TPIDR_EL0; add xd, xd, :tprel_hi12:x, lsl #12; add xd, xd, :tprel_lo12_nc:x`
struct ThreadlocalAddress;

/// `TPIDR_EL0` 的系统寄存器编号（op0:op1:CRn:CRm:op2 = 3:3:13:0:2）
const TPIDR_EL0: u16 = 0xDE82;

impl<'a> Rule<'a> for ThreadlocalAddress {
    type Root = llvm::ThreadlocalAddressOp;

    fn rewrite(&self, r: &llvm::ThreadlocalAddressOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(def) = rw.ssa().value(r.global).defining_op() else { return false };
        let Some(a) = rw.ssa().op(def).get::<llvm::AddressOfOp>() else { return false };
        let AttrData::SymbolRef(path) = ctx.attr_data(a.global_name) else { return false };
        let Some(name) = path.last() else { return false };
        let sym = aarch64::Symbol { name: alloc::string::String::from(ctx.sym_str(*name)), addend: 0 };
        let mut e = Emit::new(rw, op);
        let tp = e.v(&aarch64::Mrs { rd: XV, sysreg: TPIDR_EL0, ..Default::default() });
        let hi = e.v(&aarch64::AddTprel { rn: tp, rd: XV, sym: sym.clone(), hi: true, ..Default::default() });
        let v = e.v(&aarch64::AddTprel { rn: hi, rd: XV, sym, hi: false, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        if !rw.ssa().value(rw.ssa().op(def).results()[0]).has_uses() {
            rw.erase(def);
        }
        true
    }
}

/// 登记本文件的规则
/// 读写地址（[`ISel::addr`]）：寄存器偏移 `[rn, rm{, ext #s}]` 或基址 + 立即数
#[derive(Clone)]
pub(crate) enum MemAddr {
    Reg(ValueId, ValueId, bool, u8),
    Imm(ValueId, Lo12),
}

/// 读写的种类：寄存器类，掩码向量与放不进寄存器的不做
pub(super) fn mem_kind(ctx: &Context, t: Ty) -> Option<Class> {
    let c = Class::of(ctx, t)?;
    bytes(c)?;
    (!is_mask(ctx, t)).then_some(c)
}

/// 地址：能用寄存器偏移时用，否则基址 + 立即数（[`address`]）
pub(super) fn mem_addr(ctx: &Context, e: &Emit<'_, '_, '_>, p: ValueId, c: Class) -> MemAddr {
    let size = bytes(c).unwrap_or(1);
    if let Some((rn, rm, shift, option)) = reg_offset(ctx, e, p, size) {
        return MemAddr::Reg(rn, rm, shift, option);
    }
    let (rn, offset) = address(ctx, e, p, size);
    MemAddr::Imm(rn, offset)
}

/// 读：高位不定义（SPEC 12.20.1）：窄整数零扩展取数，只被 `sext` 用到时（`sext`）取符号扩展的（同 LLVM 把 sext 折进 ldrs*）
pub(super) fn mem_load(e: &mut Emit<'_, '_, '_>, c: Class, a: MemAddr, sext: bool) -> ValueId {
    let narrow = matches!(c, Class::X(1 | 8 | 16 | 32));
    let zero = narrow && !sext;
    match a {
        MemAddr::Reg(rn, rm, shift, option) => {
            let (x, w) = (DataReg::Gpr(XV), DataReg::Gpr(aarch64::Gpr { wide: false, num: None }));
            match c {
                Class::X(1 | 8) if zero => e.v(&aarch64::LdrbReg { rn, rm, rt: w, option, shift, ..Default::default() }),
                Class::X(16) if zero => e.v(&aarch64::LdrhReg { rn, rm, rt: w, option, shift, ..Default::default() }),
                Class::X(32) if zero => e.v(&aarch64::LdrReg { rn, rm, rt: w, option, shift, ..Default::default() }),
                Class::X(1 | 8) => e.v(&aarch64::LdrsbReg { rn, rm, rt: x, option, shift, ..Default::default() }),
                Class::X(16) => e.v(&aarch64::LdrshReg { rn, rm, rt: x, option, shift, ..Default::default() }),
                Class::X(32) => e.v(&aarch64::LdrswReg { rn, rm, rt: x, option, shift, ..Default::default() }),
                _ => {
                    let rt = c.fp_reg().map_or(x, |size| DataReg::Fpr(Fpr { size, num: None }));
                    e.v(&aarch64::LdrReg { rn, rm, rt, option, shift, ..Default::default() })
                }
            }
        }
        MemAddr::Imm(rn, offset) => {
            let unscaled = false;
            let rt = DataReg::Gpr(XV);
            let w32 = DataReg::Gpr(aarch64::Gpr { wide: false, num: None });
            match c {
                Class::X(1 | 8) if zero => e.v(&aarch64::Ldrb { rt: w32, rn, offset, unscaled, ..Default::default() }),
                Class::X(16) if zero => e.v(&aarch64::Ldrh { rt: w32, rn, offset, unscaled, ..Default::default() }),
                Class::X(32) if zero => e.v(&aarch64::Ldr { rt: w32, rn, offset, unscaled, ..Default::default() }),
                Class::X(1 | 8) => e.v(&aarch64::Ldrsb { rt, rn, offset, unscaled, ..Default::default() }),
                Class::X(16) => e.v(&aarch64::Ldrsh { rt, rn, offset, unscaled, ..Default::default() }),
                Class::X(32) => e.v(&aarch64::Ldrsw { rt, rn, offset, unscaled, ..Default::default() }),
                Class::X(_) => e.v(&aarch64::Ldr { rt, rn, offset, unscaled, ..Default::default() }),
                Class::F32 => e.v(&aarch64::Ldr { rt: DataReg::Fpr(Fpr { size: FpSize::S, num: None }), rn, offset, unscaled, ..Default::default() }),
                Class::F64 => e.v(&aarch64::Ldr { rt: DataReg::Fpr(Fpr { size: FpSize::D, num: None }), rn, offset, unscaled, ..Default::default() }),
                Class::V { .. } => e.v(&aarch64::Ldr { rt: DataReg::Fpr(Fpr { size: c.fp_reg().expect("向量"), num: None }), rn, offset, unscaled, ..Default::default() }),
            }
        }
    }
}

/// 写
pub(super) fn mem_store(e: &mut Emit<'_, '_, '_>, c: Class, a: MemAddr, data: ValueId) {
    match a {
        MemAddr::Reg(rn, rm, shift, option) => {
            match c {
                Class::X(1 | 8) => e.op(&aarch64::StrbReg { rt: data, rn, rm, option, shift, ..Default::default() }),
                Class::X(16) => e.op(&aarch64::StrhReg { rt: data, rn, rm, option, shift, ..Default::default() }),
                Class::X(32) => e.op(&aarch64::StrReg { rt: data, kind: DataKind::W, rn, rm, option, shift, ..Default::default() }),
                _ => e.op(&aarch64::StrReg { rt: data, kind: c.fp_reg().map_or(DataKind::X, DataKind::Fp), rn, rm, option, shift, ..Default::default() }),
            };
        }
        MemAddr::Imm(rn, offset) => {
            let unscaled = false;
            match c {
                Class::X(1 | 8) => e.op(&aarch64::Strb { data, rn, offset, unscaled, ..Default::default() }),
                Class::X(16) => e.op(&aarch64::Strh { data, rn, offset, unscaled, ..Default::default() }),
                Class::X(32) => e.op(&aarch64::Str { data, kind: DataKind::W, rn, offset, unscaled, ..Default::default() }),
                Class::X(_) => e.op(&aarch64::Str { data, kind: DataKind::X, rn, offset, unscaled, ..Default::default() }),
                Class::F32 => e.op(&aarch64::Str { data, kind: DataKind::Fp(FpSize::S), rn, offset, unscaled, ..Default::default() }),
                Class::F64 => e.op(&aarch64::Str { data, kind: DataKind::Fp(FpSize::D), rn, offset, unscaled, ..Default::default() }),
                Class::V { .. } => e.op(&aarch64::Str { data, kind: DataKind::Fp(c.fp_reg().expect("向量")), rn, offset, unscaled, ..Default::default() }),
            };
        }
    }
}

/// acquire / seq_cst 的整数读：`ldar` 一族（零扩展；只有 `[xn]` 一种寻址），要符号扩展的另补一条
pub(super) fn load_acquire(e: &mut Emit<'_, '_, '_>, c: Class, rn: ValueId, o: Option<AtomicOrdering>, sext: bool) -> Option<ValueId> {
    if !at_least(o, AtomicOrdering::Acquire) {
        return None;
    }
    let (v, w) = match c {
        Class::X(1 | 8) => (e.v(&aarch64::LdarB { rn, rt: GprW::default(), ..Default::default() }), 8),
        Class::X(16) => (e.v(&aarch64::LdarH { rn, rt: GprW::default(), ..Default::default() }), 16),
        Class::X(32) => (e.v(&aarch64::LdarW { rn, rt: GprW::default(), ..Default::default() }), 32),
        Class::X(64) => (e.v(&aarch64::Ldar { rn, rt: GprX::default(), ..Default::default() }), 64),
        _ => return None,
    };
    Some(if sext && w < 64 { e.sext(v, w) } else { v })
}

/// release / seq_cst 的整数写：`stlr` 一族；做不了（浮点）时为假
pub(super) fn store_release(e: &mut Emit<'_, '_, '_>, c: Class, rn: ValueId, o: Option<AtomicOrdering>, rt: ValueId) -> bool {
    if !at_least(o, AtomicOrdering::Release) {
        return false;
    }
    match c {
        Class::X(1 | 8) => e.op(&aarch64::StlrB { rt, rn, ..Default::default() }),
        Class::X(16) => e.op(&aarch64::StlrH { rt, rn, ..Default::default() }),
        Class::X(32) => e.op(&aarch64::StlrW { rt, rn, ..Default::default() }),
        Class::X(64) => e.op(&aarch64::Stlr { rt, rn, ..Default::default() }),
        _ => return false,
    };
    true
}

/// 原子序的屏障（浮点的读写用，整数的是 [`load_acquire`] / [`store_release`]）：读——seq_cst 前、acquire 后 `dmb ish`；写——release 前、seq_cst 后
pub(super) fn mem_fence(e: &mut Emit<'_, '_, '_>, o: Option<AtomicOrdering>, load: bool, after: bool) {
    let need = match (load, after) {
        (true, false) => at_least(o, AtomicOrdering::SeqCst),
        (true, true) => at_least(o, AtomicOrdering::Acquire),
        (false, false) => at_least(o, AtomicOrdering::Release),
        (false, true) => at_least(o, AtomicOrdering::SeqCst),
    };
    if need {
        dmb(e);
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(ThreadlocalAddress);
}

/// 帧对象：入口块里元素个数为常量的 `llvm.alloca`，依次放在"进入函数时的 sp"之下（`sp_in - 偏移`，
/// 按对齐向下排），结果是 `sub rd, sp_in, #偏移`（大偏移先减多再加回，第一条的偏移即最深处）。
/// 进入函数时 sp 之下的空间归本函数所有；寄存器分配建栈帧时把这片区域算进帧里，并把 sp_in 换成帧指针。
/// 动态大小、不在入口块里的 alloca 不转（最后报"没能转换"）。
pub(super) fn frame_objects(rw: &mut Rewriter<'_, '_>, f: OpId) {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).regions()[0]).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<llvm::AllocaOp>() else { continue };
        let AttrData::Type(elem) = ctx.attr_data(a.elem_type) else { continue };
        let Some((size, natural)) = LlvmTy::slot::<crate::P64>(ctx, *elem) else { continue };
        let mut e = Emit::new(rw, op);
        let Some(count) = e.const_int(ctx, a.array_size) else { continue };
        let Ok(count) = u64::try_from(count) else { continue };
        let align = match a.alignment.map(|x| ctx.attr_data(x)) {
            Some(a @ AttrData::Int { .. }) => a.as_i64().and_then(|v| u64::try_from(v).ok()).unwrap_or(1).max(natural),
            _ => natural,
        }
        .max(1);
        off = (off + size * count.max(1)).div_ceil(align) * align;
        let sp = e.sp(ctx);
        let v = e.add_imm(sp, -(off as i64));
        Cast::replace(e.rw, op, &[v]);
    }
}
