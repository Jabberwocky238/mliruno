//! 访存与地址的选指令规则：`load`、`store`、`getelementptr`、`mlir.addressof`。不是 pass。
//!
//! - 取数按位宽：`i1` → `lbu`，`i8` / `i16` / `i32` → `lb` / `lh` / `lw`（符号扩展，正合值的约定），`i64` / `ptr` → `ld`（RV32 的 `ptr` → `lw`）；
//!   `f32` / `f64` → `flw` / `fld`。存数 `sb` / `sh` / `sw` / `sd` / `fsw` / `fsd`。原子的（带 `ordering`）照样读写，前后按 [`fences`] 加屏障。
//! - 聚合（结构体、数组）的读写逐个叶子做，见 `agg.rs`。
//! - 地址是"基址 + 12 位常量"（`getelementptr` 常量偏移得到的 `addi`）或 `lla` 的 `%pcrel_lo` 时，折进访存指令的偏移。
//! - `getelementptr` 按 [`LlvmTy`] 的布局算：常量部分合成一个偏移，动态下标按元素大小移位或乘。

use mlirformat::Reg;
use crate::passes::RvXlen;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, ValueId, Ty, Context};
use mlirformat::dialects::llvm::{self, AtomicOrdering};
use mlirformat::dialects::riscv::{self, Gpr, Lo12};

use crate::passes::conversions::Cast;
use super::abi::frame_depth;
use super::agg;
use super::emit::{Class, Emit, fits12};
use crate::behaviors::LlvmTy;
use crate::{RuleRewriter, Rule, RuleTable};

/// `addi` 的源 `rs1` 可以直接当访存基址：虚拟寄存器、`sp`（帧对象）、`x0`。别的物理寄存器是入口块里实参拷贝的源
/// （`addi v, a0, 0`）：折了访存就直接读实参寄存器，它的活跃区间越过调用，要另外溢出，拷贝也合并不掉（同 aarch64 `plus_imm`）
pub(super) fn foldable_base<X: RvXlen>(ctx: &Context, e: &Emit<'_, '_, '_, X>, rs1: ValueId) -> bool {
    Gpr::from_type(ctx, e.rw.ssa().value(rs1).ty()).is_ok_and(|g| matches!(g.num, None | Some(0 | 2)))
}

/// 地址拆成（基址，偏移）：基址是 `addi rs, imm` / `addi rs, %pcrel_lo(..)` 时折进去（见 [`foldable_base`]）
pub(super) fn address<X: RvXlen>(ctx: &Context, e: &Emit<'_, '_, '_, X>, v: ValueId) -> (ValueId, Lo12) {
    match e.rw.ssa().value(v).defining::<riscv::Addi>() {
        Some(a) if (matches!(a.imm, Lo12::Imm(_)) || a.pair == Some(a.rs1)) && a.rd.num.is_none() && foldable_base(ctx, e, a.rs1) => (a.rs1, a.imm),
        _ => (v, Lo12::Imm(0)),
    }
}

/// 原子读写前后的屏障（同 LLVM 的 RISC-V 映射，psABI 表 A.6）：读——acquire 后 `fence r,rw`，seq_cst 前
/// 再加 `fence rw,rw`；写——release / seq_cst 前 `fence rw,w`。（前，后）各为 `(pred, succ)`；单线程作用域不要屏障
pub(super) fn fences(ctx: &Context, o: Option<AtomicOrdering>, scope: Option<Attr>, load: bool) -> (Option<(u8, u8)>, Option<(u8, u8)>) {
    const R: u8 = 2;
    const W: u8 = 1;
    if matches!(scope.map(|x| ctx.attr_data(x)), Some(AttrData::Str { text: lit, .. }) if ctx.sym_str(*lit) == "singlethread") {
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
        e.op(&riscv::Fence { pred: mlirformat::UImm(pred.into()), succ: mlirformat::UImm(succ.into()), ..Default::default() });
    }
}

/// llvm.load
struct Load<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Load<X> {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // 聚合：逐个叶子取，拼回聚合值（见 `agg.rs`）
        if let Some(leaves) = agg::leaves_of::<X>(ctx, r.res) {
            if r.ordering.is_some_and(|o| o != AtomicOrdering::NotAtomic) {
                return false;
            }
            let mut e = Emit::<X>::new(rw, op);
            let Some(addr) = e.get(ctx, r.addr) else { return false };
            let mut parts = Vec::with_capacity(leaves.len());
            for (_, lt, off) in &leaves {
                let Some(xs) = load_scalar(ctx, &mut e, lt, addr, *off) else { return false };
                parts.push(xs);
            }
            let res = r.res;
            let Some(v) = agg::assemble(rw, op, res, &leaves, &parts) else { return false };
            rw.replace(op, &[v]);
            return true;
        }
        // 标量走公共读写（behaviors/select/mem.rs）
        false
    }
}

/// llvm.store
struct Store<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Store<X> {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // 聚合：逐个叶子存（没填过的不存，见 `agg.rs`）
        if let Some(leaves) = agg::leaves_of::<X>(ctx, rw.ssa().value(r.value).ty()) {
            if r.ordering.is_some_and(|o| o != AtomicOrdering::NotAtomic) {
                return false;
            }
            let Some(xs) = agg::split(rw.ssa(), r.value, &leaves) else { return false };
            let mut e = Emit::<X>::new(rw, op);
            let Some(addr) = e.get(ctx, r.addr) else { return false };
            for ((_, lt, off), x) in leaves.iter().zip(xs) {
                let Some(x) = x else { continue };
                let Some(parts) = e.parts(ctx, x) else { return false };
                if store_scalar(ctx, &mut e, lt, &parts, addr, *off).is_none() {
                    return false;
                }
            }
            e.rw.erase(op);
            return true;
        }
        // 标量走公共读写（behaviors/select/mem.rs）
        false
    }
}

/// 基址 `base` + 偏移 `off`：放得进 12 位的留作访存偏移，否则先加到基址上
fn based<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, base: ValueId, off: u64) -> (ValueId, Lo12) {
    let off = off as i64;
    if fits12(off) {
        return (base, Lo12::Imm(off));
    }
    let k = e.li(ctx, off);
    (e.add(base, k), Lo12::Imm(0))
}

/// 把标量 `t`（各部分 `xs`，见 [`Class::parts`]）存到 `base + off`
pub(super) fn store_scalar<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, t: &LlvmTy, xs: &[ValueId], base: ValueId, off: u64) -> Option<()> {
    let step = u64::from(e.xlen() / 8);
    for (i, &data) in xs.iter().enumerate() {
        let (rs1, offset) = based(ctx, e, base, off + i as u64 * step);
        match t {
            LlvmTy::F32 => e.op(&riscv::Fsw { data, rs1, offset, ..Default::default() }),
            LlvmTy::F64 => e.op(&riscv::Fsd { data, rs1, offset, ..Default::default() }),
            _ => match if xs.len() == 2 { step } else { t.size() } {
                1 => e.op(&riscv::Sb { data, rs1, offset, ..Default::default() }),
                2 => e.op(&riscv::Sh { data, rs1, offset, ..Default::default() }),
                4 => e.op(&riscv::Sw { data, rs1, offset, ..Default::default() }),
                8 => e.op(&riscv::Sd { data, rs1, offset, ..Default::default() }),
                _ => return None,
            },
        };
    }
    Some(())
}

/// 从 `base + off` 取标量 `t`，返回各部分（见 [`Class::parts`]）
pub(super) fn load_scalar<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, t: &LlvmTy, base: ValueId, off: u64) -> Option<Vec<ValueId>> {
    let step = u64::from(e.xlen() / 8);
    let n = if matches!(t, LlvmTy::Int(w) if *w > e.xlen()) { 2 } else { 1 };
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let (rs1, offset) = based(ctx, e, base, off + i as u64 * step);
        let rd = riscv::Gpr::default();
        out.push(match t {
            LlvmTy::F32 => e.v(&riscv::Flw { rs1, offset, ..Default::default() }),
            LlvmTy::F64 => e.v(&riscv::Fld { rs1, offset, ..Default::default() }),
            LlvmTy::Int(1) => e.v(&riscv::Lbu { rs1, offset, rd, ..Default::default() }),
            _ => match if n == 2 { step } else { t.size() } {
                1 => e.v(&riscv::Lb { rs1, offset, rd, ..Default::default() }),
                2 => e.v(&riscv::Lh { rs1, offset, rd, ..Default::default() }),
                4 => e.v(&riscv::Lw { rs1, offset, rd, ..Default::default() }),
                8 => e.v(&riscv::Ld { rs1, offset, rd, ..Default::default() }),
                _ => return None,
            },
        });
    }
    Some(out)
}

/// 登记本文件的规则
/// 读写的种类：寄存器类（1 / 8 / 16 / 32 / 64 位整数、半精度、单 / 双精度）；聚合留给 [`Load`] / [`Store`]
pub(super) fn mem_kind<X: RvXlen>(ctx: &Context, t: Ty) -> Option<Class> {
    if agg::leaves_of::<X>(ctx, t).is_some() {
        return None;
    }
    let c = Class::of_xlen::<X>(ctx, t)?;
    match c {
        Class::X(w) if ![1, 8, 16, 32, 64].contains(&w) => None,
        _ => Some(c),
    }
}

/// 读（窄整数按约定符号扩展，`i1` 零扩展）
pub(super) fn mem_load<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, c: Class, (rs1, offset): (ValueId, Lo12)) -> ValueId {
    let pair = offset.pair_of(rs1);
    match c {
        Class::X(1) => e.v(&riscv::Lbu { rs1, offset, pair, ..Default::default() }),
        Class::X(8) => e.v(&riscv::Lb { rs1, offset, pair, ..Default::default() }),
        Class::X(16) | Class::H => e.v(&riscv::Lh { rs1, offset, pair, ..Default::default() }),
        Class::X(32) => e.v(&riscv::Lw { rs1, offset, pair, ..Default::default() }),
        Class::X(_) => e.v(&riscv::Ld { rs1, offset, pair, ..Default::default() }),
        Class::F32 => e.v(&riscv::Flw { rs1, offset, pair, ..Default::default() }),
        Class::F64 => e.v(&riscv::Fld { rs1, offset, pair, ..Default::default() }),
    }
}

/// 写
pub(super) fn mem_store<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, c: Class, (rs1, offset): (ValueId, Lo12), data: ValueId) {
    let pair = offset.pair_of(rs1);
    match c {
        Class::X(1 | 8) => e.op(&riscv::Sb { data, rs1, offset, pair, ..Default::default() }),
        Class::X(16) | Class::H => e.op(&riscv::Sh { data, rs1, offset, pair, ..Default::default() }),
        Class::X(32) => e.op(&riscv::Sw { data, rs1, offset, pair, ..Default::default() }),
        Class::X(_) => e.op(&riscv::Sd { data, rs1, offset, pair, ..Default::default() }),
        Class::F32 => e.op(&riscv::Fsw { data, rs1, offset, pair, ..Default::default() }),
        Class::F64 => e.op(&riscv::Fsd { data, rs1, offset, pair, ..Default::default() }),
    };
}

/// 原子序的屏障（[`fences`]）：读前后都可能有，写只有之前的
pub(super) fn mem_fence<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, o: Option<AtomicOrdering>, scope: Option<Attr>, load: bool, after: bool) {
    let (before, behind) = fences(ctx, o, scope, load);
    match (load, after) {
        (_, false) => fence(e, before),
        (true, true) => fence(e, behind),
        (false, true) => {}
    }
}

pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(Load::<X> { _x: core::marker::PhantomData }).add(Store::<X> { _x: core::marker::PhantomData });
}

/// 帧对象：入口块里元素个数为常量的 `llvm.alloca`，依次放在"进入函数时的 sp"之下（`sp_in - 偏移`，
/// 按对齐向下排），结果是 `addi rd, sp_in, -偏移`。sp_in 是入口块的物理寄存器参数 `x2`（live-in）。
/// 进入函数时 sp 之下的空间归本函数所有；寄存器分配建栈帧时把这片区域算进帧里，并把 sp_in 换成新 sp 加帧大小。
/// 动态大小、不在入口块里的 alloca 不转（最后报"没能转换"）。
pub(super) fn frame_objects<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, f: OpId) {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).regions()[0]).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<llvm::AllocaOp>() else { continue };
        let AttrData::Type(elem) = ctx.attr_data(a.elem_type) else { continue };
        let Some((size, natural)) = LlvmTy::slot::<X::Ptr>(ctx, *elem) else { continue };
        let mut e = Emit::<X>::new(rw, op);
        let Some(count) = e.const_int(ctx, a.array_size) else { continue };
        let Ok(count) = u64::try_from(count) else { continue };
        let align = match a.alignment.map(|x| ctx.attr_data(x)) {
            Some(a @ AttrData::Int { .. }) => a.as_i64().and_then(|v| u64::try_from(v).ok()).unwrap_or(1).max(natural),
            _ => natural,
        }
        .max(1);
        let v = frame_object(ctx, &mut e, &mut off, size * count.max(1), align);
        Cast::replace(e.rw, op, &[v]);
    }
}

/// 在帧里再放一个 `size` 字节、按 `align` 对齐的对象（`off`：已占的字节数，更新），返回它的地址
/// `sp_in - 偏移`（寄存器分配按 `sp_in` 使用者里最深的负偏移算帧对象的大小）
pub(in crate::passes::conversions) fn frame_object<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, off: &mut u64, size: u64, align: u64) -> ValueId {
    let sp = e.live_in(ctx, riscv::Gpr::x(2));
    // 已有的帧对象（入口参数拼 `f64` 用的临时槽等）之下
    *off = (*off).max(frame_depth(e.rw.ssa(), sp));
    *off = (*off + size).div_ceil(align) * align;
    let neg = -(*off as i64);
    if fits12(neg) {
        e.addi(sp, neg)
    } else {
        let k = e.li(ctx, neg);
        e.add(sp, k)
    }
}
