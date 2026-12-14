//! 数据布局（SPEC 12.17.2）：标量的（字节数，ABI 对齐）由各布局给，聚合（`!llvm.array` / `!llvm.struct`）与
//! `getelementptr` 的字节偏移按同一套规则算（字段按对齐填充、packed 不填充、数组元素按含尾部填充的大小排）。
//!
//! - [`LlvmLayout`]：LLVM 的布局（`llvm-sroa`、别名层、选指令用），指针 `ptr_bits` 位；
//! - [`MlirDefaultLayout`]：MLIR 缺省数据布局（上游 mlir `sroa` 用）：整数 ⌈w/8⌉ 字节、w<64 时对齐取 2 的幂否则 4，
//!   `index` 8 字节对齐 4，向量按 2 的幂个元素。
//!
//! 偏移全部用 `checked_*`，溢出即"不知道"（`None`）。

use core::marker::PhantomData;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, ShapedKind, Type};
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

use crate::consts::ConstQuery;
use crate::passes::LlvmTy;

/// 标量的布局；聚合由 [`size_align`] 按通用规则算
pub(crate) trait DataLayout {
    /// 标量类型的（字节数，ABI 对齐）；不认识的为 `None`
    fn scalar(&self, t: &Type<'_>) -> Option<(u64, u64)>;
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
    fn scalar(&self, t: &Type<'_>) -> Option<(u64, u64)> {
        // 固定长度的一维向量：道数 × 元素字节，按大小向上取 2 的幂对齐（同 LLVM 的向量自然对齐）
        if let Some((n, elem)) = fixed_vector(t) {
            let (e, _) = self.scalar(elem)?;
            let size = e.checked_mul(n)?;
            return Some((size, size.next_power_of_two()));
        }
        match LlvmTy::of_xlen(t, P::BITS)? {
            LlvmTy::Array(..) | LlvmTy::Struct { .. } => None,
            ty => Some((ty.size(), ty.align())),
        }
    }
}

/// MLIR 缺省数据布局
#[derive(Debug, Clone, Copy)]
pub(crate) struct MlirDefaultLayout;

impl DataLayout for MlirDefaultLayout {
    fn scalar(&self, t: &Type<'_>) -> Option<(u64, u64)> {
        match t {
            Type::Integer { width, .. } => {
                let size = u64::from(*width).div_ceil(8);
                Some((size, if *width < 64 { size.next_power_of_two() } else { 4 }))
            }
            Type::Index => Some((8, 4)),
            Type::Float(k) => {
                let size = u64::from(k.bits()).div_ceil(8);
                Some((size, size.next_power_of_two()))
            }
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
                let (es, _) = self.scalar(&s.elem)?;
                let size = u64::try_from(*n).ok()?.next_power_of_two().checked_mul(es)?;
                Some((size, size.next_power_of_two()))
            }
            _ if is_llvm_ptr(t) => Some((8, 8)),
            _ => None,
        }
    }
}

/// 固定长度的一维向量 `vector<N x T>`：（道数，元素类型）
pub(crate) fn fixed_vector<'t>(t: &'t Type<'_>) -> Option<(u64, &'t Type<'t>)> {
    let Type::Shaped(s) = t else { return None };
    if s.kind != ShapedKind::Vector {
        return None;
    }
    let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
    Some((u64::try_from(*n).ok()?, &s.elem))
}

/// llvm 聚合类型
pub(crate) enum Agg {
    Struct { packed: bool, fields: Vec<Type<'static>> },
    Array { n: u64, elem: Type<'static> },
}

/// 按最外层逗号切开（不进括号与字符串），各段去掉首尾空白，末尾的空段不要
pub(crate) fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut in_str) = (0i32, 0, false);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'(' | b'<' | b'[' | b'{' if !in_str => depth += 1,
            b')' | b'>' | b']' | b'}' if !in_str => depth -= 1,
            b',' if !in_str && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if !s[start..].trim().is_empty() {
        out.push(s[start..].trim());
    }
    out
}

/// llvm 类型体里的元素类型原文（llvm 方言类型在里面省略 `!llvm.` 前缀）
fn nested_type(s: &str) -> Option<Type<'static>> {
    const LLVM_TYPES: [&str; 11] = ["array", "struct", "ptr", "vec", "func", "void", "label", "metadata", "token", "x86_amx", "target"];
    let head = s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
    // `array <500 x i32>` 这类类型名和 `<` 之间带空格的写法也收
    let t = if LLVM_TYPES.contains(&head) { mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.{head}{}", s[head.len()..].trim_start())) } else { mlirformat::Cursor::fixed_type(s) };
    (t != Type::NoneType).then_some(t)
}

/// `!llvm.ptr`（任意地址空间）
pub(crate) fn is_llvm_ptr(t: &Type<'_>) -> bool {
    ext(t).is_some_and(|(n, _)| n == "llvm.ptr")
}

/// 方言类型的名字与去掉尖括号的体
pub(crate) fn ext<'t>(t: &'t Type<'_>) -> Option<(&'t str, &'t str)> {
    let Type::Extended(e) = t else { return None };
    let body = e.body.as_deref().unwrap_or("").trim();
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body).trim();
    Some((&*e.name, body))
}

/// `!llvm.array` / `!llvm.struct` 拆成元素
pub(crate) fn agg(t: &Type<'_>) -> Option<Agg> {
    let (name, body) = ext(t)?;
    match name {
        "llvm.array" => {
            let (n, elem) = body.split_once(" x ")?;
            Some(Agg::Array { n: n.trim().parse().ok()?, elem: nested_type(elem.trim())? })
        }
        "llvm.struct" => {
            let rest = if body.starts_with('"') {
                let end = 1 + body[1..].find('"')?;
                body[end + 1..].trim_start().strip_prefix(',')?.trim_start()
            } else {
                body
            };
            let (packed, rest) = match rest.strip_prefix("packed") {
                Some(r) => (true, r.trim_start()),
                None => (false, rest),
            };
            let fields = rest.strip_prefix('(')?.strip_suffix(')')?;
            let fields = split_top(fields).into_iter().map(nested_type).collect::<Option<Vec<_>>>()?;
            Some(Agg::Struct { packed, fields })
        }
        _ => None,
    }
}

fn align_to(x: u64, a: u64) -> Option<u64> {
    x.checked_next_multiple_of(a.max(1))
}

/// （字节数，ABI 对齐）：标量问布局，聚合按通用规则
pub(crate) fn size_align(l: &dyn DataLayout, t: &Type<'_>) -> Option<(u64, u64)> {
    if let Some(s) = l.scalar(t) {
        return Some(s);
    }
    match agg(t)? {
        Agg::Array { n, elem } => {
            let (s, a) = size_align(l, &elem)?;
            Some((align_to(s, a)?.checked_mul(n)?, a))
        }
        Agg::Struct { packed, fields } => struct_layout(&fields, packed, |f| size_align(l, f)).map(|s| (s.size, s.align)),
    }
}

/// 字节数
pub(crate) fn size_of(l: &dyn DataLayout, t: &Type<'_>) -> Option<u64> {
    size_align(l, t).map(|x| x.0)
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
pub(crate) fn gep_offset(ssa: &SsaCfg<'_>, g: &llvm::GEPOp, l: &dyn DataLayout) -> Option<i64> {
    let Attribute::Type(t) = &g.elem_type else { return None };
    let Attribute::DenseArray { values, .. } = &g.raw_constant_indices else { return None };
    let mut dynamic = g.dynamic_indices.iter();
    let mut off: i64 = 0;
    let mut cur: Type<'static> = mlircontext::IntoStatic::into_static(t.clone());
    for (i, v) in values.iter().enumerate() {
        let mut k: i64 = v.trim().parse().ok()?;
        if k == DYNAMIC {
            k = ssa.const_int(*dynamic.next()?)?.as_i64()?;
        }
        let scaled = |ty: &Type<'_>| -> Option<i64> { k.checked_mul(i64::try_from(size_of(l, ty)?).ok()?) };
        if i == 0 {
            off = off.checked_add(scaled(&cur)?)?;
            continue;
        }
        match agg(&cur)? {
            Agg::Array { elem, .. } => {
                off = off.checked_add(scaled(&elem)?)?;
                cur = elem;
            }
            Agg::Struct { packed, fields } => {
                let i = usize::try_from(k).ok()?;
                let fo = *struct_layout(&fields, packed, |f| size_align(l, f))?.offsets.get(i)?;
                off = off.checked_add(i64::try_from(fo).ok()?)?;
                cur = fields.into_iter().nth(i)?;
            }
        }
    }
    Some(off)
}
