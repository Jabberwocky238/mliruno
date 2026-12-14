//! 访存与地址的选指令规则：`load`、`store`、`getelementptr`、`mlir.addressof`。不是 pass。
//!
//! - 取数按位宽：`i1` → `lbu`，`i8` / `i16` / `i32` → `lb` / `lh` / `lw`（符号扩展，正合值的约定），`i64` / `ptr` → `ld`（RV32 的 `ptr` → `lw`）；
//!   `f32` / `f64` → `flw` / `fld`。存数 `sb` / `sh` / `sw` / `sd` / `fsw` / `fsd`。原子的（带 `ordering`）照样读写，前后按 [`fences`] 加屏障。
//! - 聚合（结构体、数组）的读写逐个叶子做，见 `agg.rs`。
//! - 地址是"基址 + 12 位常量"（`getelementptr` 常量偏移得到的 `addi`）或 `lla` 的 `%pcrel_lo` 时，折进访存指令的偏移。
//! - `getelementptr` 按 [`Ty`] 的布局算：常量部分合成一个偏移，动态下标按元素大小移位或乘。

use crate::passes::RvXlen;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm::{self, AtomicOrdering};
use mlirformat::dialects::riscv::{self, Lo12};

use super::super::Cast;
use super::abi::frame_depth;
use super::agg;
use super::emit::{Class, Emit, fits12, symbol_name};
use super::super::llvm_lower::{Ty, parse_int};
use crate::{Rewriter, Rule, RuleTable};

/// 地址拆成（基址，偏移）：基址是 `addi rs, imm` / `addi rs, %pcrel_lo(..)` 时折进去
fn address<X: RvXlen>(e: &Emit<'_, '_, '_, X>, v: ValueId) -> (ValueId, Lo12) {
    match e.rw.ssa().value(v).defining::<riscv::Addi>() {
        Some(a) if matches!(a.imm, Lo12::Imm(_) | Lo12::PcrelLo(_)) && a.rd.num.is_none() => (a.rs1, a.imm),
        _ => (v, Lo12::Imm(0)),
    }
}

/// 原子读写前后的屏障（同 LLVM 的 RISC-V 映射，psABI 表 A.6）：读——acquire 后 `fence r,rw`，seq_cst 前
/// 再加 `fence rw,rw`；写——release / seq_cst 前 `fence rw,w`。（前，后）各为 `(pred, succ)`；单线程作用域不要屏障
pub(super) fn fences(o: Option<AtomicOrdering>, scope: Option<&Attribute<'_>>, load: bool) -> (Option<(u8, u8)>, Option<(u8, u8)>) {
    const R: u8 = 2;
    const W: u8 = 1;
    if matches!(scope, Some(Attribute::Str { lit, .. }) if &**lit == "singlethread") {
        return (None, None);
    }
    match (o, load) {
        (None | Some(AtomicOrdering::NotAtomic | AtomicOrdering::Unordered | AtomicOrdering::Monotonic), _) => (None, None),
        (Some(AtomicOrdering::Acquire), true) => (None, Some((R, R | W))),
        (Some(_), true) => (Some((R | W, R | W)), Some((R, R | W))),
        (Some(_), false) => (Some((R | W, W)), None),
    }
}

/// 一条 `fence pred, succ`
pub(super) fn fence<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, f: Option<(u8, u8)>) {
    if let Some((pred, succ)) = f {
        e.op(&riscv::Fence { pred, succ });
    }
}

/// llvm.load
struct Load<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Load<X> {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 聚合：逐个叶子取，拼回聚合值（见 `agg.rs`）
        if let Some(leaves) = agg::leaves_of(&r.res, X::BITS) {
            if r.ordering.is_some_and(|o| o != AtomicOrdering::NotAtomic) {
                return false;
            }
            let mut e = Emit::<X>::new(rw, op);
            let Some(addr) = e.get(r.addr) else { return false };
            let mut parts = Vec::with_capacity(leaves.len());
            for (_, lt, off) in &leaves {
                let Some(xs) = load_scalar(&mut e, lt, addr, *off) else { return false };
                parts.push(xs);
            }
            let Some(v) = agg::assemble(rw, op, &r.res, &leaves, &parts) else { return false };
            rw.replace(op, &[v]);
            return true;
        }
        let Some(c) = Class::of_xlen(&r.res, X::BITS) else { return false };
        let (before, after) = fences(r.ordering, r.syncscope.as_ref(), true);
        let mut e = Emit::<X>::new(rw, op);
        let Some(addr) = e.get(r.addr) else { return false };
        fence(&mut e, before);
        let (rs1, offset) = address(&e, addr);
        let v = match c {
            Class::X(1) => e.v(&riscv::Lbu { rs1, offset, ..Default::default() }),
            Class::X(8) => e.v(&riscv::Lb { rs1, offset, ..Default::default() }),
            Class::X(16) | Class::H => e.v(&riscv::Lh { rs1, offset, ..Default::default() }),
            Class::X(32) => e.v(&riscv::Lw { rs1, offset, ..Default::default() }),
            Class::X(64) => e.v(&riscv::Ld { rs1, offset, ..Default::default() }),
            Class::F32 => e.v(&riscv::Flw { rs1, offset, ..Default::default() }),
            Class::F64 => e.v(&riscv::Fld { rs1, offset, ..Default::default() }),
            Class::X(_) => return false,
        };
        fence(&mut e, after);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.store
struct Store<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Store<X> {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 聚合：逐个叶子存（没填过的不存，见 `agg.rs`）
        if let Some(leaves) = agg::leaves_of(rw.ssa().value(r.value).ty(), X::BITS) {
            if r.ordering.is_some_and(|o| o != AtomicOrdering::NotAtomic) {
                return false;
            }
            let Some(xs) = agg::split(rw.ssa(), r.value, &leaves) else { return false };
            let mut e = Emit::<X>::new(rw, op);
            let Some(addr) = e.get(r.addr) else { return false };
            for ((_, lt, off), x) in leaves.iter().zip(xs) {
                let Some(x) = x else { continue };
                let Some(parts) = e.parts(x) else { return false };
                if store_scalar(&mut e, lt, &parts, addr, *off).is_none() {
                    return false;
                }
            }
            e.rw.erase(op);
            return true;
        }
        let Some(c) = Class::of_xlen(rw.ssa().value(r.value).ty(), X::BITS) else { return false };
        if matches!(c, Class::X(w) if ![1, 8, 16, 32, 64].contains(&w)) {
            return false;
        }
        let (before, _) = fences(r.ordering, r.syncscope.as_ref(), false);
        let mut e = Emit::<X>::new(rw, op);
        let (Some(data), Some(addr)) = (e.get(r.value), e.get(r.addr)) else { return false };
        let (rs1, offset) = address(&e, addr);
        fence(&mut e, before);
        match c {
            Class::X(1 | 8) => e.op(&riscv::Sb { data, rs1, offset, ..Default::default() }),
            Class::X(16) | Class::H => e.op(&riscv::Sh { data, rs1, offset, ..Default::default() }),
            Class::X(32) => e.op(&riscv::Sw { data, rs1, offset, ..Default::default() }),
            Class::X(_) => e.op(&riscv::Sd { data, rs1, offset, ..Default::default() }),
            Class::F32 => e.op(&riscv::Fsw { data, rs1, offset, ..Default::default() }),
            Class::F64 => e.op(&riscv::Fsd { data, rs1, offset, ..Default::default() }),
        };
        e.rw.erase(op);
        true
    }
}

/// `raw_constant_indices` 里表示"这一位用动态下标"的值（同 MLIR `GEPOp::kDynamicIndex`）
const DYNAMIC: i64 = i32::MIN as i64;

/// llvm.getelementptr
struct Gep<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Gep<X> {
    type Root = llvm::GEPOp;

    fn rewrite(&self, r: &llvm::GEPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::Type(t) = &r.elem_type else { return false };
        let Some(elem) = Ty::of_xlen(t, X::BITS) else { return false };
        let Attribute::DenseArray { values, .. } = &r.raw_constant_indices else { return false };
        let Some(raw) = values.iter().map(|v| parse_int(v)).collect::<Option<Vec<i64>>>() else { return false };

        let mut e = Emit::<X>::new(rw, op);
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
            // 两倍 XLEN 宽的下标（RV32 上的 `i64`）：地址只有 XLEN 位，取低半
            let x = if super::emit::wide(e.rw.ssa().value(v).ty(), X::BITS).is_some() { e.pair(v).map(|p| p.0) } else { e.get(v) };
            let Some(x) = x else { return false };
            let scaled = match scale {
                0 => continue,
                1 => x,
                s if s > 0 && (s as u64).is_power_of_two() => e.slli(x, s.trailing_zeros() as u8),
                s => {
                    let k = e.li(s);
                    e.mul(x, k)
                }
            };
            acc = e.add(acc, scaled);
        }
        if off != 0 {
            acc = if fits12(off) {
                e.addi(acc, off)
            } else {
                let k = e.li(off);
                e.add(acc, k)
            };
        }
        Cast::replace(e.rw, op, &[acc]);
        true
    }
}

/// 基址 `base` + 偏移 `off`：放得进 12 位的留作访存偏移，否则先加到基址上
fn based<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, base: ValueId, off: u64) -> (ValueId, Lo12) {
    let off = off as i64;
    if fits12(off) {
        return (base, Lo12::Imm(off));
    }
    let k = e.li(off);
    (e.add(base, k), Lo12::Imm(0))
}

/// 把标量 `t`（各部分 `xs`，见 [`Class::parts`]）存到 `base + off`
pub(super) fn store_scalar<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, t: &Ty, xs: &[ValueId], base: ValueId, off: u64) -> Option<()> {
    let step = u64::from(e.xlen() / 8);
    for (i, &data) in xs.iter().enumerate() {
        let (rs1, offset) = based(e, base, off + i as u64 * step);
        match t {
            Ty::F32 => e.op(&riscv::Fsw { data, rs1, offset }),
            Ty::F64 => e.op(&riscv::Fsd { data, rs1, offset }),
            _ => match if xs.len() == 2 { step } else { t.size() } {
                1 => e.op(&riscv::Sb { data, rs1, offset }),
                2 => e.op(&riscv::Sh { data, rs1, offset }),
                4 => e.op(&riscv::Sw { data, rs1, offset }),
                8 => e.op(&riscv::Sd { data, rs1, offset }),
                _ => return None,
            },
        };
    }
    Some(())
}

/// 从 `base + off` 取标量 `t`，返回各部分（见 [`Class::parts`]）
pub(super) fn load_scalar<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, t: &Ty, base: ValueId, off: u64) -> Option<Vec<ValueId>> {
    let step = u64::from(e.xlen() / 8);
    let n = if matches!(t, Ty::Int(w) if *w > e.xlen()) { 2 } else { 1 };
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let (rs1, offset) = based(e, base, off + i as u64 * step);
        let rd = riscv::Gpr::default();
        out.push(match t {
            Ty::F32 => e.v(&riscv::Flw { rs1, offset, ..Default::default() }),
            Ty::F64 => e.v(&riscv::Fld { rs1, offset, ..Default::default() }),
            Ty::Int(1) => e.v(&riscv::Lbu { rs1, offset, rd }),
            _ => match if n == 2 { step } else { t.size() } {
                1 => e.v(&riscv::Lb { rs1, offset, rd }),
                2 => e.v(&riscv::Lh { rs1, offset, rd }),
                4 => e.v(&riscv::Lw { rs1, offset, rd }),
                8 => e.v(&riscv::Ld { rs1, offset, rd }),
                _ => return None,
            },
        });
    }
    Some(out)
}

/// llvm.mlir.addressof：`lla`
struct AddressOf<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for AddressOf<X> {
    type Root = llvm::AddressOfOp;

    fn rewrite(&self, r: &llvm::AddressOfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::SymbolRef(path) = &r.global_name else { return false };
        let Some(name) = path.last() else { return false };
        let name = symbol_name(name);
        let mut e = Emit::<X>::new(rw, op);
        let v = e.lla(&name);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(Load::<X> { _x: core::marker::PhantomData }).add(Store::<X> { _x: core::marker::PhantomData }).add(Gep::<X> { _x: core::marker::PhantomData }).add(AddressOf::<X> { _x: core::marker::PhantomData });
}

/// 帧对象：入口块里元素个数为常量的 `llvm.alloca`，依次放在"进入函数时的 sp"之下（`sp_in - 偏移`，
/// 按对齐向下排），结果是 `addi rd, sp_in, -偏移`。sp_in 是入口块的物理寄存器参数 `x2`（live-in）。
/// 进入函数时 sp 之下的空间归本函数所有；寄存器分配建栈帧时把这片区域算进帧里，并把 sp_in 换成新 sp 加帧大小。
/// 动态大小、不在入口块里的 alloca 不转（最后报"没能转换"）。
pub(super) fn frame_objects<X: RvXlen>(rw: &mut Rewriter<'_, '_>, f: OpId) {
    let xlen = X::BITS;
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).region(0)).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<llvm::AllocaOp>() else { continue };
        let Attribute::Type(elem) = &a.elem_type else { continue };
        let Some(t) = Ty::of_xlen(elem, xlen) else { continue };
        let mut e = Emit::<X>::new(rw, op);
        let Some(count) = e.const_int(a.array_size) else { continue };
        let Ok(count) = u64::try_from(count) else { continue };
        let align = match &a.alignment {
            Some(Attribute::Int { lit, .. }) => lit.parse::<u64>().unwrap_or(1).max(t.align()),
            _ => t.align(),
        }
        .max(1);
        let v = frame_object(&mut e, &mut off, t.size() * count.max(1), align);
        Cast::replace(e.rw, op, &[v]);
    }
}

/// 在帧里再放一个 `size` 字节、按 `align` 对齐的对象（`off`：已占的字节数，更新），返回它的地址
/// `sp_in - 偏移`（寄存器分配按 `sp_in` 使用者里最深的负偏移算帧对象的大小）
pub(in super::super) fn frame_object<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, off: &mut u64, size: u64, align: u64) -> ValueId {
    let sp = e.live_in(riscv::Gpr::x(2));
    // 已有的帧对象（入口参数拼 `f64` 用的临时槽等）之下
    *off = (*off).max(frame_depth(e.rw.ssa(), sp));
    *off = (*off + size).div_ceil(align) * align;
    let neg = -(*off as i64);
    if fits12(neg) {
        e.addi(sp, neg)
    } else {
        let k = e.li(neg);
        e.add(sp, k)
    }
}
