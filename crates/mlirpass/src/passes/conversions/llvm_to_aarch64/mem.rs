//! 访存与地址的选指令规则：`load`、`store`、`getelementptr`、`mlir.addressof`。不是 pass。
//!
//! - 取数按位宽：`i1` / `i8` / `i16` / `i32` → `ldrsb` / `ldrsh` / `ldrsw`（符号扩展到 64 位，正合值的约定；`i1` 存的是
//!   0 / 1），`i64` / `ptr` → `ldr x`；`f32` / `f64` → `ldr s` / `ldr d`。存数 `strb` / `strh` / `str w` / `str x` /
//!   `str s` / `str d`。原子的（带 `ordering`）同 ARM 的 C++ 映射用屏障：acquire 取数之后、release 存数之前各一条
//!   `dmb ish`，seq_cst 另在取数之前、存数之后各一条。
//! - 地址是"基址 ± 常量"（`add` / `sub` 立即数）时折进访存指令的偏移：放得进按大小缩放的无符号 12 位偏移就用它，
//!   否则 -256..256 时用不缩放的编码（`ldur` / `stur`，op 按偏移自己挑）。
//! - 整数访存的地址是 `add xd, xn, xm` 或 `add xd, xn, xm, lsl #log2(大小)` 时改用寄存器偏移 `[xn, xm{, lsl #n}]`
//!   （`add` 没别的使用者时随后被删掉）。
//! - `getelementptr` 按 [`Ty`] 的布局算：常量部分合成一个偏移，动态下标按元素大小移位或乘。

use crate::behaviors::IselExp;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, FpSize, Fpr, Lo12};
use mlirformat::dialects::llvm::{self, AtomicOrdering};

use crate::behaviors::Isel as _;
use super::super::Cast;
use super::super::llvm_lower::{Ty, parse_int};
use super::emit::{Class, Emit, XV, is_mask};
use crate::{Rewriter, Rule, RuleTable};

/// 访问 `size` 字节时偏移 `off` 能直接编码：按大小缩放的无符号 12 位，或不缩放的 -256..256（编码由 op 自己挑）
fn encodable(off: i64, size: i64) -> bool {
    (off >= 0 && off % size == 0 && off / size < 4096) || (-256..256).contains(&off)
}

/// `v` 是 `add` / `sub` 立即数（虚拟寄存器）时的（源，有符号的加数）
fn plus_imm(e: &Emit<'_, '_, '_>, v: ValueId) -> Option<(ValueId, i64)> {
    if let Some(a) = e.rw.ssa().value(v).defining::<aarch64::AddImm>()
        && let Lo12::Imm(k) = a.imm
        && !a.lsl12
        && a.rd.num.is_none()
    {
        Some((a.rn, k))
    } else if let Some(a) = e.rw.ssa().value(v).defining::<aarch64::SubImm>()
        && !a.lsl12
        && a.rd.num.is_none()
    {
        Some((a.rn, -i64::from(a.imm12)))
    } else {
        None
    }
}

/// 地址拆成（基址，偏移）：基址是 `add` / `sub` 立即数且偏移放得进时折进去。试验开关 `MLIRUNO_EXP_FRAMEOFF`（验证中，
/// 默认关）：再往里折一层（帧对象 `sub v, sp_in, #off` 上的字段 `add v, #k`：合起来 `[sp_in, #k - off]`，同 LLVM 的
/// frame index + 常量偏移；按 SSA 值推，不按分配后的寄存器）。合起来放不下就只折外层。只折到 `sp`（帧对象）：别的基址上
/// 折两层会让外层地址与里层基址同时活着（regex PikeVM::search 的 `self + 0x18` 还要当实参传，读却改成以 `self` 为基址，
/// 寄存器不够就溢出到栈上，+16 ldr / +8 str）
fn address(e: &Emit<'_, '_, '_>, v: ValueId, size: i64) -> (ValueId, Lo12) {
    let Some((b, k)) = plus_imm(e, v) else { return (v, Lo12::Imm(0)) };
    if e.x.frameoff
        && let Some((b2, k2)) = plus_imm(e, b)
        && aarch64::Gpr::try_from(e.rw.ssa().value(b2).ty()).is_ok_and(|g| g.num == Some(31))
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
/// 整数访存改用寄存器偏移的编码 `[xn, xm{, lsl #n}]`（同 LLVM 的 `ro_Xindexed`）
/// 下标是 32 位扩展来的（`add x, x, w, sxtw|uxtw{ #n}`）时 option 为 6 / 2，即 `[xn, wm, sxtw{ #n}]`；否则 3（lsl）
fn reg_offset(e: &Emit<'_, '_, '_>, v: ValueId, size: i64) -> Option<(ValueId, ValueId, bool, u8)> {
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
    if !rd.wide || rd.num.is_some() || aarch64::Gpr::try_from(e.rw.ssa().value(rn).ty()).is_ok_and(|g| g.num == Some(31)) {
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
                    !(o.get::<mlirformat::dialects::builtin::UnrealizedConversionCast>().is_some() && o.results().iter().all(|&r| !ssa.value(r).has_uses()))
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
            if aarch64::Gpr::try_from(yv.ty()).is_ok_and(|g| !g.wide) {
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
fn only_sext(rw: &Rewriter<'_, '_>, op: OpId, ldrs: bool) -> bool {
    use llvm::ICmpPredicate as P;
    let ssa = rw.ssa();
    let uses = ssa.value(ssa.op(op).result(0)).uses();
    // 试验开关（验证中，默认关）：相等 / 有符号比较也要符号扩展过的两边（窄整数比较先 `sxth`，见 `cmp_int`）：取数直接符号
    // 扩展，比较就不用再扩展（deflate compress_inner 的 `ldrh; sxth; cmp`）
    let res = ssa.op(op).result(0);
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
                    o.get::<aarch64::Ldrb>().is_some()
                        || o.get::<aarch64::Ldrh>().is_some()
                        || o.get::<aarch64::LdrbReg>().is_some()
                        || o.get::<aarch64::LdrhReg>().is_some()
                        || o.get::<aarch64::Ldr>().is_some_and(|l| matches!(l.rt, aarch64::DataReg::Gpr(g) if !g.wide))
                        || o.get::<aarch64::Ubfm>().is_some_and(|s| s.immr == 0)
                        || o.is::<aarch64::AndImm>()
                })
            })
    };
    let signed_use = |o: OpId| {
        ssa.op(o).get::<llvm::SExtOp>().is_some()
            || ldrs
                && ssa.op(o).get::<llvm::ICmpOp>().is_some_and(|c| match c.predicate {
                    P::Slt | P::Sle | P::Sgt | P::Sge => true,
                    P::Eq | P::Ne => !other_zero(&c),
                    _ => false,
                })
    };
    !uses.is_empty() && uses.iter().all(|u| signed_use(u.op))
}

/// llvm.load
struct Load {
    x: IselExp,
}

impl<'a> Rule<'a> for Load {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(&r.res) else { return false };
        let Some(size) = bytes(c) else { return false };
        if is_mask(&r.res) {
            return false;
        }
        // 高位不定义（SPEC 12.20.1）：窄整数零扩展取数，只被 `sext` 用到时取符号扩展的（同 LLVM 把 sext 折进 ldrs*）
        let narrow = matches!(c, Class::X(1 | 8 | 16 | 32));
        let zero = narrow && !only_sext(rw, op, self.x.ldrs);
        let mut e = Emit::new(rw, op, self.x);
        let Some(addr) = e.get(r.addr) else { return false };
        if at_least(r.ordering, AtomicOrdering::SeqCst) {
            dmb(&mut e);
        }
        if let Some((rn, rm, shift, option)) = reg_offset(&e, addr, size)
            && let Class::X(_) = c
        {
            let (x, w) = (XV, aarch64::Gpr { wide: false, num: None });
            let v = match c {
                Class::X(1 | 8) if zero => e.v(&aarch64::LdrbReg { rn, rm, rt: w, option, shift }),
                Class::X(16) if zero => e.v(&aarch64::LdrhReg { rn, rm, rt: w, option, shift }),
                Class::X(32) if zero => e.v(&aarch64::LdrReg { rn, rm, rt: w, option, shift }),
                Class::X(1 | 8) => e.v(&aarch64::LdrsbReg { rn, rm, rt: x, option, shift }),
                Class::X(16) => e.v(&aarch64::LdrshReg { rn, rm, rt: x, option, shift }),
                Class::X(32) => e.v(&aarch64::LdrswReg { rn, rm, rt: x, option, shift }),
                _ => e.v(&aarch64::LdrReg { rn, rm, rt: x, option, shift }),
            };
            if at_least(r.ordering, AtomicOrdering::Acquire) {
                dmb(&mut e);
            }
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let (rn, offset) = address(&e, addr, size);
        let unscaled = false;
        let rt = DataReg::Gpr(XV);
        let w32 = DataReg::Gpr(aarch64::Gpr { wide: false, num: None });
        let v = match c {
            Class::X(1 | 8) if zero => e.v(&aarch64::Ldrb { rt: w32, rn, offset, unscaled }),
            Class::X(16) if zero => e.v(&aarch64::Ldrh { rt: w32, rn, offset, unscaled }),
            Class::X(32) if zero => e.v(&aarch64::Ldr { rt: w32, rn, offset, unscaled }),
            Class::X(1 | 8) => e.v(&aarch64::Ldrsb { rt, rn, offset, unscaled }),
            Class::X(16) => e.v(&aarch64::Ldrsh { rt, rn, offset, unscaled }),
            Class::X(32) => e.v(&aarch64::Ldrsw { rt, rn, offset, unscaled }),
            Class::X(_) => e.v(&aarch64::Ldr { rt, rn, offset, unscaled }),
            Class::F32 => e.v(&aarch64::Ldr { rt: DataReg::Fpr(Fpr { size: FpSize::S, num: None }), rn, offset, unscaled }),
            Class::F64 => e.v(&aarch64::Ldr { rt: DataReg::Fpr(Fpr { size: FpSize::D, num: None }), rn, offset, unscaled }),
            Class::V { .. } => e.v(&aarch64::Ldr { rt: DataReg::Fpr(Fpr { size: c.fp_reg().expect("向量"), num: None }), rn, offset, unscaled }),
        };
        if at_least(r.ordering, AtomicOrdering::Acquire) {
            dmb(&mut e);
        }
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.store
struct Store {
    x: IselExp,
}

impl<'a> Rule<'a> for Store {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(rw.ssa().value(r.value).ty()) else { return false };
        let Some(size) = bytes(c) else { return false };
        if is_mask(rw.ssa().value(r.value).ty()) {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let (Some(data), Some(addr)) = (e.get(r.value), e.get(r.addr)) else { return false };
        if at_least(r.ordering, AtomicOrdering::Release) {
            dmb(&mut e);
        }
        if let Some((rn, rm, shift, option)) = reg_offset(&e, addr, size)
            && let Class::X(_) = c
        {
            match c {
                Class::X(1 | 8) => e.op(&aarch64::StrbReg { rt: data, rn, rm, option, shift }),
                Class::X(16) => e.op(&aarch64::StrhReg { rt: data, rn, rm, option, shift }),
                Class::X(32) => e.op(&aarch64::StrReg { rt: data, wide: false, rn, rm, option, shift }),
                _ => e.op(&aarch64::StrReg { rt: data, wide: true, rn, rm, option, shift }),
            };
            if at_least(r.ordering, AtomicOrdering::SeqCst) {
                dmb(&mut e);
            }
            e.rw.erase(op);
            return true;
        }
        let (rn, offset) = address(&e, addr, size);
        let unscaled = false;
        match c {
            Class::X(1 | 8) => e.op(&aarch64::Strb { data, kind: DataKind::W, rn, offset, unscaled }),
            Class::X(16) => e.op(&aarch64::Strh { data, kind: DataKind::W, rn, offset, unscaled }),
            Class::X(32) => e.op(&aarch64::Str { data, kind: DataKind::W, rn, offset, unscaled }),
            Class::X(_) => e.op(&aarch64::Str { data, kind: DataKind::X, rn, offset, unscaled }),
            Class::F32 => e.op(&aarch64::Str { data, kind: DataKind::Fp(FpSize::S), rn, offset, unscaled }),
            Class::F64 => e.op(&aarch64::Str { data, kind: DataKind::Fp(FpSize::D), rn, offset, unscaled }),
            Class::V { .. } => e.op(&aarch64::Str { data, kind: DataKind::Fp(c.fp_reg().expect("向量")), rn, offset, unscaled }),
        };
        if at_least(r.ordering, AtomicOrdering::SeqCst) {
            dmb(&mut e);
        }
        e.rw.erase(op);
        true
    }
}

/// `raw_constant_indices` 里表示"这一位用动态下标"的值（同 MLIR `GEPOp::kDynamicIndex`）
const DYNAMIC: i64 = i32::MIN as i64;

/// llvm.getelementptr
struct Gep {
    x: IselExp,
}

impl<'a> Rule<'a> for Gep {
    type Root = llvm::GEPOp;

    fn rewrite(&self, r: &llvm::GEPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::Type(t) = &r.elem_type else { return false };
        let Some(elem) = Ty::of(t) else { return false };
        let Attribute::DenseArray { values, .. } = &r.raw_constant_indices else { return false };
        let Some(raw) = values.iter().map(|v| parse_int(v)).collect::<Option<Vec<i64>>>() else { return false };

        let mut e = Emit::new(rw, op, self.x);
        // 常量偏移，以及（动态下标，元素大小）
        let mut off: i64 = 0;
        let mut terms: Vec<(ValueId, i64)> = Vec::new();
        let mut dynamic = r.dynamic_indices.iter();
        let mut cur = &elem;
        for (i, &k) in raw.iter().enumerate() {
            let idx = if k == DYNAMIC {
                let Some(&v) = dynamic.next() else { return false };
                e.const_int(v).map_or(Err(v), Ok)
            } else {
                Ok(k)
            };
            let (scale, next) = if i == 0 {
                (cur.size() as i64, cur)
            } else if let Ty::Struct { .. } = cur {
                // 结构体字段的下标必须是常量
                let Ok(k) = idx else { return false };
                let Some(fo) = cur.field_offset(k as usize) else { return false };
                off += fo as i64;
                cur = cur.element(Some(k as usize)).expect("field_offset 已检查");
                continue;
            } else {
                let Some(next) = cur.element(None) else { return false };
                (next.size() as i64, next)
            };
            match idx {
                Ok(k) => off = off.wrapping_add(k.wrapping_mul(scale)),
                Err(v) => terms.push((v, scale)),
            }
            cur = next;
        }

        let Some(mut acc) = e.get(r.base) else { return false };
        for (v, scale) in terms {
            let Some(x) = e.get(v) else { return false };
            acc = match scale {
                0 => continue,
                s if s > 0 && (s as u64).is_power_of_two() && s < 1 << 6 => e.add_lsl(acc, x, s.trailing_zeros() as u8),
                s => {
                    let k = e.li(s);
                    let z = e.mul(x, k);
                    e.add(acc, z)
                }
            };
        }
        if off != 0 {
            acc = e.add_imm(acc, off);
        }
        Cast::replace(e.rw, op, &[acc]);
        true
    }
}

/// llvm.mlir.addressof：`adrp` + `add :lo12:`
struct AddressOf {
    x: IselExp,
}

impl<'a> Rule<'a> for AddressOf {
    type Root = llvm::AddressOfOp;

    fn rewrite(&self, r: &llvm::AddressOfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::SymbolRef(path) = &r.global_name else { return false };
        let Some(name) = path.last() else { return false };
        let name = alloc::string::String::from(&**name);
        // 线程局部量的地址由 `threadlocal.address` 那条规则生成（TLS 序列），这里不动
        let res = rw.ssa().op(op).result(0);
        let uses = rw.ssa().value(res).uses();
        if !uses.is_empty() && uses.iter().all(|u| rw.ssa().op(u.op).is::<llvm::ThreadlocalAddressOp>()) {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let v = e.addr_of(&name);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `llvm.intr.threadlocal.address(addressof @x)`：TLS 的 Local Exec 模型（可执行文件里定义的线程局部量）：
/// `mrs xd, TPIDR_EL0; add xd, xd, :tprel_hi12:x, lsl #12; add xd, xd, :tprel_lo12_nc:x`
struct ThreadlocalAddress {
    x: IselExp,
}

/// `TPIDR_EL0` 的系统寄存器编号（op0:op1:CRn:CRm:op2 = 3:3:13:0:2）
const TPIDR_EL0: u16 = 0xDE82;

impl<'a> Rule<'a> for ThreadlocalAddress {
    type Root = llvm::ThreadlocalAddressOp;

    fn rewrite(&self, r: &llvm::ThreadlocalAddressOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(def) = rw.ssa().value(r.global).defining_op() else { return false };
        let Some(a) = rw.ssa().op(def).get::<llvm::AddressOfOp>() else { return false };
        let Attribute::SymbolRef(path) = &a.global_name else { return false };
        let Some(name) = path.last() else { return false };
        let sym = aarch64::Symbol { name: alloc::string::String::from(&**name), addend: 0 };
        let mut e = Emit::new(rw, op, self.x);
        let tp = e.v(&aarch64::Mrs { rd: XV, sysreg: TPIDR_EL0, ..Default::default() });
        let hi = e.v(&aarch64::AddTprel { rn: tp, rd: XV, sym: sym.clone(), hi: true });
        let v = e.v(&aarch64::AddTprel { rn: hi, rd: XV, sym, hi: false });
        Cast::replace(e.rw, op, &[v]);
        if !rw.ssa().value(rw.ssa().op(def).result(0)).has_uses() {
            rw.erase(def);
        }
        true
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable, x: IselExp) {
    t.add(Load { x }).add(Store { x }).add(Gep { x }).add(AddressOf { x }).add(ThreadlocalAddress { x });
}

/// 帧对象：入口块里元素个数为常量的 `llvm.alloca`，依次放在"进入函数时的 sp"之下（`sp_in - 偏移`，
/// 按对齐向下排），结果是 `sub rd, sp_in, #偏移`（大偏移先减多再加回，第一条的偏移即最深处）。
/// 进入函数时 sp 之下的空间归本函数所有；寄存器分配建栈帧时把这片区域算进帧里，并把 sp_in 换成帧指针。
/// 动态大小、不在入口块里的 alloca 不转（最后报"没能转换"）。
pub(super) fn frame_objects(rw: &mut Rewriter<'_, '_>, f: OpId, x: IselExp) {
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).region(0)).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<llvm::AllocaOp>() else { continue };
        let Attribute::Type(elem) = &a.elem_type else { continue };
        let Some(t) = Ty::of(elem) else { continue };
        let mut e = Emit::new(rw, op, x);
        let Some(count) = e.const_int(a.array_size) else { continue };
        let Ok(count) = u64::try_from(count) else { continue };
        let align = match &a.alignment {
            Some(Attribute::Int { lit, .. }) => lit.parse::<u64>().unwrap_or(1).max(t.align()),
            _ => t.align(),
        }
        .max(1);
        off = (off + t.size() * count.max(1)).div_ceil(align) * align;
        let sp = e.sp();
        let v = e.add_imm(sp, -(off as i64));
        Cast::replace(e.rw, op, &[v]);
    }
}
