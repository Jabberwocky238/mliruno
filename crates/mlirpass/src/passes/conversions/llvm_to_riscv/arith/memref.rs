//! memref 的规则：读写、栈上分配、视图（`subview`、`reinterpret_cast`、`cast` …）、全局量的地址。不是 pass。
//!
//! 值的约定：步长都是静态的有秩 memref 放在一个整数寄存器里，是**元素 0 的地址**（布局的偏移已经算进去；
//! 见 `llvm_to_riscv/emit.rs` 的 [`Class`]）。大小、步长取自类型，不在寄存器里；所以动态步长的 memref、
//! 动态大小的 `memref.dim` 不做。好处是视图的偏移可以是动态的：`subview` 只是地址加上 `Σ offset_i × stride_i × 元素字节数`。
//!
//! - `load` / `store`：地址 = 元素 0 的地址 + `Σ index_i × stride_i × 元素字节数`；常量下标的部分放得下 12 位时折进
//!   访存的偏移。步长×字节数是 2 的幂时用 `slli`，否则 `li` + `mul`。按元素类型选 `lb` / `lbu`（`i1`）/ `lh` / `lw` /
//!   `ld` / `flw` / `fld` 与对应的存；每次读写都照写出一条访存指令，不合并、不删（MMIO 可以直接用）。
//! - `alloca`：入口块里静态大小的放进帧里（同 `llvm.alloca`，`sp_in - 偏移`，见 [`frame_object`]）；其余的不做。
//! - `reinterpret_cast`（静态偏移）、`extract_aligned_pointer_as_index`：源类型的偏移须是静态的，按偏移之差挪地址。
//! - `cast`、`memory_space_cast`、`assume_alignment`：同一个地址。
//! - `get_global`：`lla` 符号（`memref.global` 本身留着）。
//! - `alloc` / `dealloc`（堆）、`copy`、原子等不在这里（规则不匹配）。

use mlirformat::{Const, Shaped};
use crate::passes::RvXlen;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, FloatKind, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{memref, riscv};
use mlirformat::dialects::riscv::Lo12;

use crate::passes::conversions::Cast;
use crate::passes::conversions::llvm_to_riscv::{Class, Emit, fits12, frame_object, wide};
use mlirformat::dialects::riscv::Xlen;
use crate::behaviors::strides_and_offset;
use crate::{Rewriter, Rule, RuleTable};

/// 元素的字节数与寄存器类：`i1`、`i8` 为 1 字节；`index` 与 XLEN 等宽；放不进寄存器的为 `None`
fn element<X: Xlen>(ctx: &Context, t: Ty) -> Option<(u64, Class)> {
    let el = ctx.elem(t);
    // 两倍 XLEN 宽的整数（RV32 的 `i64`）：一对寄存器，低半在低地址
    if let Some(w) = wide::<X>(ctx, el) {
        return Some((u64::from(w / 8), Class::X(w)));
    }
    let c = Class::of_xlen::<X>(ctx, el)?;
    let bytes = match (el, c) {
        (Ty::F32, _) => 4,
        (Ty::F64, _) => 8,
        (_, Class::X(w)) => u64::from(w.div_ceil(8).next_power_of_two()),
        _ => return None,
    };
    Some((bytes, c))
}

/// 元素放在一对寄存器里（见 [`element`]）
const fn is_pair<X: Xlen>(c: Class) -> bool {
    matches!(c, Class::X(w) if w > X::BITS)
}

/// 一对寄存器的两半在 `rs1 + off` 与其后一个字：返回（基址，低半偏移，高半偏移），偏移放不进 12 位时先加到基址上
fn pair_offsets<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, rs1: ValueId, off: i64) -> (ValueId, Lo12, Lo12) {
    let step = i64::from(e.xlen() / 8);
    if fits12(off + step) {
        return (rs1, Lo12::Imm(off), Lo12::Imm(off + step));
    }
    let k = e.li(ctx, off);
    (e.add(rs1, k), Lo12::Imm(0), Lo12::Imm(step))
}

/// memref 类型 `t` 的静态步长与偏移（偏移可能是动态的）；步长有动态的为 `None`
fn layout(ctx: &Context, t: Ty) -> Option<(Vec<i64>, i64)> {
    let (strides, offset) = strides_and_offset(ctx, t)?;
    strides.iter().all(|&s| s != Shaped::DYNAMIC).then_some((strides, offset))
}

/// 一维上的位置：常量或寄存器里的值（还是源方言的值）
#[derive(Clone, Copy)]
enum Ix {
    Const(i64),
    Val(ValueId),
}

/// 混合的静态 / 动态列表：`statics` 里为 [`Dim::DYNAMIC`] 的依次取 `dynamics`
fn mixed(ctx: &Context, statics: Attr, dynamics: &[ValueId]) -> Option<Vec<Ix>> {
    let mut ds = dynamics.iter();
    Const::ints_of(ctx, statics)?.into_iter().map(|s| if s == Shaped::DYNAMIC { ds.next().map(|&v| Ix::Val(v)) } else { Some(Ix::Const(s)) }).collect()
}

/// `base`（元素 0 的地址）+ `Σ ix_i × strides_i × bytes`：返回 (地址寄存器, 访存偏移)。常量部分放得下 12 位时留作偏移，
/// 否则加进地址
fn address<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, base: ValueId, ix: &[Ix], strides: &[i64], bytes: u64) -> Option<(ValueId, i64)> {
    let bytes = i64::try_from(bytes).ok()?;
    let mut konst = 0i64;
    let mut addr = base;
    for (&i, &s) in ix.iter().zip(strides) {
        let factor = s.checked_mul(bytes)?;
        let i = match i {
            Ix::Val(v) => match e.const_int(ctx, v) {
                Some(c) => Ix::Const(c),
                None => Ix::Val(v),
            },
            c => c,
        };
        match i {
            Ix::Const(c) => konst = konst.checked_add(c.checked_mul(factor)?)?,
            Ix::Val(_) if factor == 0 => {}
            Ix::Val(v) => {
                let r = e.get(ctx, v)?;
                let scaled = if factor == 1 {
                    r
                } else if factor > 0 && factor.count_ones() == 1 {
                    e.slli(r, factor.trailing_zeros() as u8)
                } else {
                    let k = e.li(ctx, factor);
                    e.mul(r, k)
                };
                addr = e.add(addr, scaled);
            }
        }
    }
    if fits12(konst) {
        return Some((addr, konst));
    }
    let k = e.li(ctx, konst);
    Some((e.add(addr, k), 0))
}

/// 地址加上常量 `delta`（0 时不出指令）
fn offset_by<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, a: ValueId, delta: i64) -> ValueId {
    match delta {
        0 => a,
        d if fits12(d) => e.addi(a, d),
        d => {
            let k = e.li(ctx, d);
            e.add(a, k)
        }
    }
}

/// memref.load
struct Load<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Load<X> {
    type Root = memref::LoadOp;

    fn rewrite(&self, r: &memref::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.memref);
        let (Some((strides, _)), Some((bytes, c))) = (layout(ctx, ty), element::<X>(ctx, ty)) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let Some(base) = e.get(ctx, r.memref) else { return false };
        let ix: Vec<Ix> = r.indices.iter().map(|&v| Ix::Val(v)).collect();
        let Some((rs1, off)) = address(ctx, &mut e, base, &ix, &strides, bytes) else { return false };
        if is_pair::<X>(c) {
            let (rs1, lo, hi) = pair_offsets(ctx, &mut e, rs1, off);
            let a = e.v(&riscv::Lw { rs1, offset: lo, ..Default::default() });
            let b = e.v(&riscv::Lw { rs1, offset: hi, ..Default::default() });
            e.replace_pair(op, a, b);
            return true;
        }
        let offset = Lo12::Imm(off);
        let v = match (c, bytes) {
            (Class::F32, _) => e.v(&riscv::Flw { rs1, offset, ..Default::default() }),
            (Class::F64, _) => e.v(&riscv::Fld { rs1, offset, ..Default::default() }),
            (Class::X(1), _) => e.v(&riscv::Lbu { rs1, offset, ..Default::default() }),
            (_, 1) => e.v(&riscv::Lb { rs1, offset, ..Default::default() }),
            (_, 2) => e.v(&riscv::Lh { rs1, offset, ..Default::default() }),
            (_, 4) => e.v(&riscv::Lw { rs1, offset, ..Default::default() }),
            (_, 8) if 64 <= X::BITS => e.v(&riscv::Ld { rs1, offset, ..Default::default() }),
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// memref.store
struct Store<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Store<X> {
    type Root = memref::StoreOp;

    fn rewrite(&self, r: &memref::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.memref);
        let (Some((strides, _)), Some((bytes, c))) = (layout(ctx, ty), element::<X>(ctx, ty)) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        if is_pair::<X>(c) {
            let (Some(base), Some((a, b))) = (e.get(ctx, r.memref), e.pair(ctx, r.value)) else { return false };
            let ix: Vec<Ix> = r.indices.iter().map(|&v| Ix::Val(v)).collect();
            let Some((rs1, off)) = address(ctx, &mut e, base, &ix, &strides, bytes) else { return false };
            let (rs1, lo, hi) = pair_offsets(ctx, &mut e, rs1, off);
            e.op(&riscv::Sw { data: a, rs1, offset: lo, ..Default::default() });
            e.op(&riscv::Sw { data: b, rs1, offset: hi, ..Default::default() });
            e.rw.erase(op);
            return true;
        }
        let (Some(base), Some(data)) = (e.get(ctx, r.memref), e.get(ctx, r.value)) else { return false };
        let ix: Vec<Ix> = r.indices.iter().map(|&v| Ix::Val(v)).collect();
        let Some((rs1, off)) = address(ctx, &mut e, base, &ix, &strides, bytes) else { return false };
        let offset = Lo12::Imm(off);
        match (c, bytes) {
            (Class::F32, _) => e.op(&riscv::Fsw { data, rs1, offset, ..Default::default() }),
            (Class::F64, _) => e.op(&riscv::Fsd { data, rs1, offset, ..Default::default() }),
            (_, 1) => e.op(&riscv::Sb { data, rs1, offset, ..Default::default() }),
            (_, 2) => e.op(&riscv::Sh { data, rs1, offset, ..Default::default() }),
            (_, 4) => e.op(&riscv::Sw { data, rs1, offset, ..Default::default() }),
            _ => e.op(&riscv::Sd { data, rs1, offset, ..Default::default() }),
        };
        e.rw.erase(op);
        true
    }
}

/// 入口块里静态大小的 `memref.alloca` 依次放进帧里（见 [`frame_object`]）；在规则之前做
pub(super) fn frame_objects<X: RvXlen>(rw: &mut Rewriter<'_, '_>, f: OpId) {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let entry = ssa.region(ssa.op(f).regions()[0]).blocks()[0];
    let allocas: Vec<OpId> = ssa.block(entry).ops().filter(|&o| ssa.op(o).is::<memref::AllocaOp>()).collect();
    let mut off = 0u64;
    for op in allocas {
        let Some(a) = rw.ssa().op(op).get::<memref::AllocaOp>() else { continue };
        if !a.dynamic_sizes.is_empty() || !a.symbol_operands.is_empty() || layout(ctx, a.memref).is_none() {
            continue;
        }
        let Some((bytes, _)) = element::<X>(ctx, a.memref) else { continue };
        let Some(dims) = Shaped::dims_of(a.memref, ctx) else { continue };
        let Some(count) = dims.iter().try_fold(1u64, |n, &d| n.checked_mul(u64::try_from(d).ok()?)) else { continue };
        let align = match a.alignment.map(|x| ctx.attr_data(x)) {
            Some(a @ AttrData::Int { .. }) => a.as_i64().and_then(|v| u64::try_from(v).ok()).unwrap_or(1).max(bytes),
            _ => bytes,
        };
        let mut e = Emit::<X>::new(rw, op);
        let v = frame_object(ctx, &mut e, &mut off, bytes * count, align);
        Cast::replace(e.rw, op, &[v]);
    }
}

/// memref.subview：地址加上 `Σ offset_i × 源步长_i × 元素字节数`
struct SubView<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SubView<X> {
    type Root = memref::SubViewOp;

    fn rewrite(&self, r: &memref::SubViewOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.source);
        let (Some((strides, _)), Some((bytes, _))) = (layout(ctx, ty), element::<X>(ctx, ty)) else { return false };
        if layout(ctx, r.result).is_none() {
            return false;
        }
        let Some(ix) = mixed(ctx, r.static_offsets, &r.offsets) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let Some(base) = e.get(ctx, r.source) else { return false };
        let Some((a, off)) = address(ctx, &mut e, base, &ix, &strides, bytes) else { return false };
        let v = offset_by(ctx, &mut e, a, off);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 源与结果的偏移都是静态时，结果地址 = 源地址 + (结果偏移 - 源偏移) × 元素字节数
fn reoffset<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, source: ValueId, to_offset: i64) -> bool {
    let ctx = rw.ctx();
    let ty = rw.ty_of(source);
    let (Some((_, from)), Some((bytes, _))) = (layout(ctx, ty), element::<X>(ctx, ty)) else { return false };
    if from == Shaped::DYNAMIC || to_offset == Shaped::DYNAMIC {
        return false;
    }
    let Some(delta) = to_offset.checked_sub(from).and_then(|d| d.checked_mul(i64::try_from(bytes).ok()?)) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(ctx, source) else { return false };
    let v = offset_by(ctx, &mut e, a, delta);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// memref.reinterpret_cast（静态偏移）
struct ReinterpretCast<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ReinterpretCast<X> {
    type Root = memref::ReinterpretCastOp;

    fn rewrite(&self, r: &memref::ReinterpretCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if layout(ctx, r.result).is_none() {
            return false;
        }
        let Some([to]) = Const::ints_of(ctx, r.static_offsets).and_then(|v| <[i64; 1]>::try_from(v).ok()) else { return false };
        if to == Shaped::DYNAMIC {
            return false;
        }
        reoffset::<X>(rw, op, r.source, to)
    }
}

/// memref.extract_aligned_pointer_as_index：元素 0 的地址减去源偏移
struct ExtractAlignedPointer<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ExtractAlignedPointer<X> {
    type Root = memref::ExtractAlignedPointerAsIndexOp;

    fn rewrite(&self, r: &memref::ExtractAlignedPointerAsIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reoffset::<X>(rw, op, r.source, 0)
    }
}

/// 同一个地址：`cast`、`memory_space_cast`、`assume_alignment`
fn same<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, source: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    if Class::of_xlen::<X>(ctx, res).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(ctx, source) else { return false };
    Cast::replace(e.rw, op, &[a]);
    true
}

/// memref.cast
struct CastOp<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CastOp<X> {
    type Root = memref::CastOp;

    fn rewrite(&self, r: &memref::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h3 = r.dest.clone();
        same::<X>(rw, op, r.source, h3)
    }
}

/// memref.memory_space_cast
struct MemorySpaceCast<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for MemorySpaceCast<X> {
    type Root = memref::MemorySpaceCastOp;

    fn rewrite(&self, r: &memref::MemorySpaceCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = r.dest.clone();
        same::<X>(rw, op, r.source, h2)
    }
}

/// memref.assume_alignment
struct AssumeAlignment<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for AssumeAlignment<X> {
    type Root = memref::AssumeAlignmentOp;

    fn rewrite(&self, r: &memref::AssumeAlignmentOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = r.result.clone();
        same::<X>(rw, op, r.memref, h1)
    }
}

/// memref.get_global：`lla` 符号，再按全局量类型的偏移挪
struct GetGlobal<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for GetGlobal<X> {
    type Root = memref::GetGlobalOp;

    fn rewrite(&self, r: &memref::GetGlobalOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let AttrData::SymbolRef(path) = ctx.attr_data(r.name) else { return false };
        let Some(name) = path.last() else { return false };
        let (Some((_, off)), Some((bytes, _))) = (layout(ctx, r.result), element::<X>(ctx, r.result)) else { return false };
        if off == Shaped::DYNAMIC {
            return false;
        }
        let name = String::from(ctx.sym_str(*name));
        let mut e = Emit::<X>::new(rw, op);
        let a = e.lla(&name);
        let v = offset_by(ctx, &mut e, a, off * bytes as i64);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// memref.dim（静态大小）
struct DimOp<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for DimOp<X> {
    type Root = memref::DimOp;

    fn rewrite(&self, r: &memref::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut e = Emit::<X>::new(rw, op);
        let Some(i) = e.const_int(ctx, r.index) else { return false };
        let Some(dims) = Shaped::dims_of(e.rw.ssa().value(r.source).ty(), ctx) else { return false };
        let Some(&n) = usize::try_from(i).ok().and_then(|i| dims.get(i)) else { return false };
        if n == Shaped::DYNAMIC {
            return false;
        }
        let v = e.li(ctx, n);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(Load::<X> { _x: core::marker::PhantomData }).add(Store::<X> { _x: core::marker::PhantomData }).add(SubView::<X> { _x: core::marker::PhantomData }).add(ReinterpretCast::<X> { _x: core::marker::PhantomData }).add(ExtractAlignedPointer::<X> { _x: core::marker::PhantomData });
    t.add(CastOp::<X> { _x: core::marker::PhantomData }).add(MemorySpaceCast::<X> { _x: core::marker::PhantomData }).add(AssumeAlignment::<X> { _x: core::marker::PhantomData }).add(GetGlobal::<X> { _x: core::marker::PhantomData }).add(DimOp::<X> { _x: core::marker::PhantomData });
}
