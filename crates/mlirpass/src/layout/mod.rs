//! 数据布局（SPEC 12.17.2）：标量的（字节数，ABI 对齐）由各布局给，聚合（`!llvm.array` / `!llvm.struct`）与
//! `getelementptr` 的字节偏移按同一套规则算（字段按对齐填充、packed 不填充、数组元素按含尾部填充的大小排）。
//!
//! - [`LlvmLayout`]：LLVM 的布局（`llvm-sroa`、别名层、选指令用），指针 `ptr_bits` 位；
//! - [`MlirDefaultLayout`]：MLIR 缺省数据布局（上游 mlir `sroa` 用）：整数 ⌈w/8⌉ 字节、w<64 时对齐取 2 的幂否则 4，
//!   `index` 8 字节对齐 4，向量按 2 的幂个元素。
//!
//! 偏移全部用 `checked_*`，溢出即"不知道"（`None`）。

use mlirformat::Shaped;
use mlirformat::dialects::llvm::{LlvmArray, LlvmStruct};
use core::marker::PhantomData;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, ShapedKind, Ty, TypeData, Context, TypeTrait};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;

use crate::consts::ConstQuery;

mod llvm_ty;

pub(crate) use llvm_ty::LlvmTy;

/// 标量的布局；聚合由 [`size_align`] 按通用规则算
pub(crate) trait DataLayout {
    /// 标量类型的（字节数，ABI 对齐）；不认识的为 `None`
    fn scalar(&self, t: Ty) -> Option<(u64, u64)>;
}

/// 指针宽度（目标差异，SPEC e0329abf6：做成类型参数，公共部分写在 `impl<P: PtrWidth>` 里）
pub trait PtrWidth: 'static {
    /// 指针（与 `index`）的位数
    const BITS: u32;
}

/// 32 位指针（RV32 等）
#[derive(Debug, Clone, Copy, Default)]
pub struct P32;

impl PtrWidth for P32 {
    const BITS: u32 = 32;
}

/// 64 位指针
#[derive(Debug, Clone, Copy, Default)]
pub struct P64;

impl PtrWidth for P64 {
    const BITS: u32 = 64;
}

/// LLVM 的数据布局，指针 `P::BITS` 位（32 时 `index` 也是 32 位）
#[derive(Debug, Clone, Copy)]
pub(crate) struct LlvmLayout<P = P64>(PhantomData<fn() -> P>);

impl<P> LlvmLayout<P> {
    pub(crate) const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<P: PtrWidth> DataLayout for LlvmLayout<P> {
    fn scalar(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        // 固定长度的一维向量：道数 × 元素字节，按大小向上取 2 的幂对齐（同 LLVM 的向量自然对齐）
        if let Some((n, elem)) = fixed_vector(ctx, t) {
            let (e, _) = self.scalar(elem)?;
            let size = e.checked_mul(n)?;
            return Some((size, size.next_power_of_two()));
        }
        match LlvmTy::of_xlen::<P>(ctx, t)? {
            LlvmTy::Array(..) | LlvmTy::Struct { .. } => None,
            ty => Some((ty.size(), ty.align())),
        }
    }
}

/// MLIR 缺省数据布局
#[derive(Debug, Clone, Copy)]
pub(crate) struct MlirDefaultLayout;

impl DataLayout for MlirDefaultLayout {
    fn scalar(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        match ctx.ty_data(t) {
            TypeData::Integer { width, .. } => {
                let size = u64::from(width).div_ceil(8);
                Some((size, if width < &64 { size.next_power_of_two() } else { 4 }))
            }
            &TypeData::Index => Some((8, 4)),
            TypeData::Float(k) => {
                let size = u64::from(k.bits()).div_ceil(8);
                Some((size, size.next_power_of_two()))
            }
            _ if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::Vector => {
                let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
                let (es, _) = self.scalar(s.elem)?;
                let size = u64::try_from(n).ok()?.next_power_of_two().checked_mul(es)?;
                Some((size, size.next_power_of_two()))
            }
            _ if is_llvm_ptr(t) => Some((8, 8)),
            _ => None,
        }
    }
}

/// 固定长度的一维向量 `vector<N x T>`：（道数，元素类型）
pub(crate) fn fixed_vector<'t>(ctx: &Context, t: Ty) -> Option<(u64, Ty)> {
    let Some(s) = Shaped::of(t, ctx) else { return None };
    if s.kind != ShapedKind::Vector {
        return None;
    }
    let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
    Some((u64::try_from(n).ok()?, s.elem))
}

/// llvm 聚合类型
pub(crate) enum Agg {
    Struct { packed: bool, fields: Vec<Ty> },
    Array { n: u64, elem: Ty },
}

/// `!llvm.ptr`（任意地址空间）
pub(crate) fn is_llvm_ptr(t: Ty) -> bool {
    ext(t).is_some_and(|(n, _)| n == "llvm.ptr")
}

/// 方言类型的名字与去掉尖括号的体
pub(crate) fn ext<'t>(t: Ty) -> Option<(&'t str, &'t str)> {
    let TypeData::Extended(e) = t else { return None };
    let body = e.body.as_deref().unwrap_or("").trim();
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body).trim();
    Some((&*e.name, body))
}

/// `!llvm.array` / `!llvm.struct` 拆成元素
pub(crate) fn agg(ctx: &Context, t: Ty) -> Option<Agg> {
    if let Some(n) = LlvmArray::of(t, ctx).map(|a| a.len) {
        return Some(Agg::Array { n, elem: LlvmArray::of(t, ctx).map(|a| a.elem)? });
    }
    let s = LlvmStruct::of(t, ctx)?;
    Some(Agg::Struct { packed: s.packed, fields: s.fields? })
}

fn align_to(x: u64, a: u64) -> Option<u64> {
    x.checked_next_multiple_of(a.max(1))
}

/// （字节数，ABI 对齐）：标量问布局，聚合按通用规则
pub(crate) fn size_align(ctx: &Context, l: &dyn DataLayout, t: Ty) -> Option<(u64, u64)> {
    if let Some(s) = l.scalar(t) {
        return Some(s);
    }
    match agg(ctx, t)? {
        Agg::Array { n, elem } => {
            let (s, a) = size_align(ctx, l, elem)?;
            Some((align_to(s, a)?.checked_mul(n)?, a))
        }
        Agg::Struct { packed, fields } => struct_layout(&fields, packed, |f| size_align(ctx, l, *f)).map(|s| (s.size, s.align)),
    }
}

/// 字节数
pub(crate) fn size_of(ctx: &Context, l: &dyn DataLayout, t: Ty) -> Option<u64> {
    size_align(ctx, l, t).map(|x| x.0)
}

/// 结构体的布局：各字段的偏移、总字节数（含尾部填充）、对齐；packed 时字段不按对齐排、对齐为 1
pub(crate) struct StructLayout {
    pub(crate) offsets: Vec<u64>,
    pub(crate) size: u64,
    pub(crate) align: u64,
}

/// 字段的（字节数，对齐）由 `sa` 给（[`LlvmTy`] 与 [`size_align`] 共用这一份排布规则）
pub(crate) fn struct_layout<T>(fields: &[T], packed: bool, mut sa: impl FnMut(&T) -> Option<(u64, u64)>) -> Option<StructLayout> {
    let (mut off, mut align, mut offsets) = (0u64, 1u64, Vec::with_capacity(fields.len()));
    for f in fields {
        let (s, a) = sa(f)?;
        let a = if packed { 1 } else { a.max(1) };
        off = align_to(off, a)?;
        offsets.push(off);
        off = off.checked_add(s)?;
        align = align.max(a);
    }
    Some(StructLayout { offsets, size: align_to(off, align)?, align })
}

/// `raw_constant_indices` 里表示"这一位用动态下标"的值
const DYNAMIC: i64 = i32::MIN as i64;

/// `getelementptr` 相对基址的字节偏移（上游 `gepToByteOffset`）：下标是常量（动态下标是常量也算，按它自己的位宽取值）
/// 时算得出；负下标照算；溢出或类型不认识为 `None`
pub(crate) fn gep_offset(ssa: &StaticSingleAssignment<'_>, g: &llvm::GEPOp, l: &dyn DataLayout) -> Option<i64> {
    offset_of(ssa, &g.elem_type, &g.raw_constant_indices, &g.dynamic_indices, l)
}

/// 同 [`gep_offset`]，`getelementptr` 由 op 给出：按字段直接读元素类型、常量下标、动态下标，不转整个结构体
/// （别名层的热路径）；不是 `getelementptr` 为 `None`
pub(crate) fn gep_offset_of(ssa: &StaticSingleAssignment<'_>, gep: mlircontext::OpId, l: &dyn DataLayout) -> Option<i64> {
    use llvm::GEPOp as G;
    offset_of(ssa, G::elem_type_of(ssa, gep)?, G::raw_constant_indices_of(ssa, gep)?, G::dynamic_indices_of(ssa, gep)?, l)
}

/// [`gep_offset`] 的计算：元素类型 `elem`、常量下标 `raw`（动态的位置为 `DYNAMIC`）、动态下标 `dynamic`
fn offset_of(ssa: &StaticSingleAssignment<'_>, elem: Attr, raw: Attr, dynamic: &[mlircontext::ValueId], l: &dyn DataLayout) -> Option<i64> {
    let ctx = ssa.ctx();
    let AttrData::Type(t) = ctx.attr_data(elem) else { return None };
    let AttrData::DenseArray { values, .. } = ctx.attr_data(raw) else { return None };
    let mut dynamic = dynamic.iter();
    let mut off: i64 = 0;
    let mut cur: Ty = t.clone();
    for (i, v) in values.iter().enumerate() {
        let mut k: i64 = *v;
        if k == DYNAMIC {
            k = ssa.const_int(*dynamic.next()?)?.as_i64()?;
        }
        let scaled = |ty: Ty| -> Option<i64> { k.checked_mul(i64::try_from(size_of(ctx, l, ty)?).ok()?) };
        if i == 0 {
            off = off.checked_add(scaled(cur)?)?;
            continue;
        }
        match agg(ctx, cur)? {
            Agg::Array { elem, .. } => {
                off = off.checked_add(scaled(elem)?)?;
                cur = elem;
            }
            Agg::Struct { packed, fields } => {
                let i = usize::try_from(k).ok()?;
                let fo = *struct_layout(&fields, packed, |f| size_align(ctx, l, *f))?.offsets.get(i)?;
                off = off.checked_add(i64::try_from(fo).ok()?)?;
                cur = fields.into_iter().nth(i)?;
            }
        }
    }
    Some(off)
}
