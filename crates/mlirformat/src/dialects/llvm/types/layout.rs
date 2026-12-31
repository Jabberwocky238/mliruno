//! 数据布局：标量的（字节数，ABI 对齐）由各布局（[`DataLayout`]）给，聚合（[`LlvmArray`] / [`LlvmStruct`]）按同一套规则算：
//! 字段按对齐填充、packed 不填充、数组元素按含尾部填充的大小排。
//!
//! 大小与偏移全部用 `checked_*`，溢出即"不知道"（`None`）。

use alloc::vec::Vec;

use mlircontext::{Context, FloatKind, Ty, TypeData, TypeTrait};

use super::{LlvmArray, LlvmPtr, LlvmStruct};
use crate::Shaped;

/// 数据布局：各布局只给标量的规则，聚合按通用规则算
pub trait DataLayout {
    /// 标量（含定长向量）的（字节数，ABI 对齐）；聚合与不认识的为 `None`
    fn scalar(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)>;

    /// （字节数，ABI 对齐）；不认识的、可伸缩的、不透明的结构体为 `None`
    fn size_align(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        if let Some(s) = self.scalar(ctx, t) {
            return Some(s);
        }
        if let Some(a) = LlvmArray::of(t, ctx) {
            return Some((self.stride(ctx, a.elem)?.checked_mul(a.len)?, self.size_align(ctx, a.elem)?.1));
        }
        LlvmStruct::of(t, ctx)?.layout(ctx, self).map(|s| (s.size, s.align))
    }

    /// 同类型的元素挨着排时相隔的字节数（含尾部填充）：数组元素、`getelementptr` 的下标、`alloca` 的个数都按它走
    fn stride(&self, ctx: &Context, t: Ty) -> Option<u64> {
        let (size, align) = self.size_align(ctx, t)?;
        size.checked_next_multiple_of(align.max(1))
    }

    /// 字节数（不含尾部填充：一次读写碰到的）
    fn size_of(&self, ctx: &Context, t: Ty) -> Option<u64> {
        self.size_align(ctx, t).map(|x| x.0)
    }
}

/// LLVM 的布局：自然对齐，指针与 `index` 同宽（64 位同 `e-m:e-p:64:64-i64:64-i128:128-n32:64-S128`，32 位同
/// `e-m:e-p:32:32-i64:64-n32-S128`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmLayout {
    ptr_bits: u32,
}

impl LlvmLayout {
    /// 指针 `ptr_bits` 位
    pub const fn new(ptr_bits: u32) -> Self {
        Self { ptr_bits }
    }
}

impl DataLayout for LlvmLayout {
    fn scalar(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        // 定长的一维向量：道数 × 元素字节，按大小向上取 2 的幂对齐（同 LLVM 的向量自然对齐）
        if let Some((n, elem)) = Shaped::fixed_vector(t, ctx) {
            let size = self.scalar(ctx, elem)?.0.checked_mul(n)?;
            return Some((size, size.checked_next_power_of_two()?));
        }
        let bits = match ctx.ty_data(t) {
            TypeData::Integer { width, .. } => *width,
            TypeData::Float(FloatKind::F16 | FloatKind::BF16) => 16,
            TypeData::Float(FloatKind::F32) => 32,
            TypeData::Float(FloatKind::F64) => 64,
            TypeData::Index => self.ptr_bits,
            _ if LlvmPtr::of(t, ctx).is_some() => self.ptr_bits,
            _ => return None,
        };
        let size = u64::from(bits.div_ceil(8)).next_power_of_two();
        Some((size, size.min(16)))
    }
}

/// MLIR 缺省数据布局（上游 mlir `sroa` 用）：整数 ⌈w/8⌉ 字节、w<64 时对齐取 2 的幂否则 4，`index` 8 字节对齐 4，
/// 向量按 2 的幂个元素
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MlirDefaultLayout;

impl DataLayout for MlirDefaultLayout {
    fn scalar(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        if let Some((n, elem)) = Shaped::fixed_vector(t, ctx) {
            let size = n.checked_next_power_of_two()?.checked_mul(self.scalar(ctx, elem)?.0)?;
            return Some((size, size.checked_next_power_of_two()?));
        }
        match ctx.ty_data(t) {
            TypeData::Integer { width, .. } => {
                let size = u64::from(*width).div_ceil(8);
                Some((size, if *width < 64 { size.next_power_of_two() } else { 4 }))
            }
            TypeData::Index => Some((8, 4)),
            TypeData::Float(k) => {
                let size = u64::from(k.bits()).div_ceil(8);
                Some((size, size.next_power_of_two()))
            }
            _ => LlvmPtr::of(t, ctx).map(|_| (8, 8)),
        }
    }
}

impl LlvmStruct {
    /// 字段的排布；没有字段表（`opaque`、只写名字的引用）为 `None`
    pub fn layout<L: DataLayout + ?Sized>(&self, ctx: &Context, l: &L) -> Option<StructLayout> {
        StructLayout::of(self.packed, self.fields.as_ref()?.iter().map(|&f| l.size_align(ctx, f)))
    }
}

/// 结构体的排布：各字段的偏移、总字节数（含尾部填充）、对齐
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructLayout {
    pub offsets: Vec<u64>,
    pub size: u64,
    pub align: u64,
}

impl StructLayout {
    /// 由各字段的（字节数，对齐）排；packed 时字段不按对齐排、对齐为 1。有字段算不出（`None`）时为 `None`
    pub fn of(packed: bool, fields: impl ExactSizeIterator<Item = Option<(u64, u64)>>) -> Option<Self> {
        let (mut off, mut align, mut offsets) = (0u64, 1u64, Vec::with_capacity(fields.len()));
        for f in fields {
            let (s, a) = f?;
            let a = if packed { 1 } else { a.max(1) };
            off = off.checked_next_multiple_of(a)?;
            offsets.push(off);
            off = off.checked_add(s)?;
            align = align.max(a);
        }
        Some(Self { offsets, size: off.checked_next_multiple_of(align)?, align })
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Op, StaticSingleAssignment};

    use super::*;
    use crate::dialects::llvm::{GEPOp, LlvmDialect};
    use crate::{Cursor, Dialects};

    const P32: LlvmLayout = LlvmLayout::new(32);
    const P64: LlvmLayout = LlvmLayout::new(64);

    fn dialects() -> (Context, Dialects) {
        let (mut ctx, mut ds) = (Context::new(), Dialects::new());
        ds.add(LlvmDialect::all());
        ds.declare(&mut ctx);
        (ctx, ds)
    }

    fn size_align(s: &str, l: &dyn DataLayout) -> Option<(u64, u64)> {
        let (ctx, _) = dialects();
        l.size_align(&ctx, Cursor::fixed_type(&ctx, s))
    }

    fn fields(s: &str, l: &dyn DataLayout) -> Option<StructLayout> {
        let (ctx, _) = dialects();
        LlvmStruct::of(Cursor::fixed_type(&ctx, s), &ctx).expect("结构体").layout(&ctx, l)
    }

    /// `%p[indices]`、元素类型 `elem` 的字节偏移；可用的动态下标 `%c`（常量 3）、`%n`（常量 -1，i32）、`%x`（参数）
    fn gep(indices: &str, dynamic: &str, elem: &str, l: &dyn DataLayout) -> Option<i64> {
        let (ctx, ds) = dialects();
        let src = alloc::format!(
            "llvm.func @f(%p: !llvm.ptr, %x: i64) {{\n  %c = llvm.mlir.constant(3 : i64) : i64\n  %n = llvm.mlir.constant(-1 : i32) : i32\n  %g = llvm.getelementptr %p[{indices}] : (!llvm.ptr{dynamic}) -> !llvm.ptr, {elem}\n  llvm.return\n}}"
        );
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), &src).unwrap_or_else(|e| panic!("parse: {e}"));
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let top: Vec<_> = ssa.block(ssa.cfg().top()).ops().collect();
        let op = top.into_iter().flat_map(|t| ssa.op(t).preorder()).find(|&o| ssa.op(o).is::<GEPOp>()).expect(<GEPOp as Op>::NAME);
        let off = ssa.op(op).get::<GEPOp>().expect("是 gep").byte_offset(&ssa, l);
        assert_eq!(GEPOp::byte_offset_of(&ssa, op, l), off, "两个入口相同");
        off
    }

    #[test]
    fn llvm_scalars() {
        for (t, want) in [("i1", 1), ("i8", 1), ("i24", 4), ("i64", 8), ("f16", 2), ("bf16", 2), ("f32", 4), ("f64", 8)] {
            assert_eq!(size_align(t, &P64), Some((want, want)), "{t}");
            assert_eq!(size_align(t, &P32), Some((want, want)), "{t}");
        }
        assert_eq!(size_align("i128", &P64), Some((16, 16)));
        assert_eq!(size_align("i256", &P64), Some((32, 16)));
        for t in ["index", "!llvm.ptr", "!llvm.ptr<3>"] {
            assert_eq!((size_align(t, &P64), size_align(t, &P32)), (Some((8, 8)), Some((4, 4))), "{t}");
        }
        for t in ["f80", "f128", "none", "!llvm.void", "tensor<4xi32>"] {
            assert_eq!(size_align(t, &P64), None, "{t}");
        }
    }

    #[test]
    fn mlir_default_scalars() {
        for (t, want) in [("i1", (1, 1)), ("i24", (3, 4)), ("i32", (4, 4)), ("i64", (8, 4)), ("i128", (16, 4)), ("index", (8, 4)), ("f64", (8, 8)), ("f80", (10, 16)), ("!llvm.ptr", (8, 8))] {
            assert_eq!(size_align(t, &MlirDefaultLayout), Some(want), "{t}");
        }
        assert_eq!(size_align("!llvm.void", &MlirDefaultLayout), None);
    }

    #[test]
    fn vectors() {
        assert_eq!(size_align("vector<4xf32>", &P64), Some((16, 16)));
        assert_eq!(size_align("vector<3xi32>", &P64), Some((12, 16)));
        assert_eq!(size_align("vector<3xi32>", &MlirDefaultLayout), Some((16, 16)));
        assert_eq!(size_align("vector<2x!llvm.ptr>", &P32), Some((8, 8)));
        for l in [&P64 as &dyn DataLayout, &MlirDefaultLayout] {
            for t in ["vector<[4]xi32>", "vector<2x2xi32>", "vector<9223372036854775807xi64>"] {
                assert_eq!(size_align(t, l), None, "{t}");
            }
        }
        let (ctx, _) = dialects();
        let lanes = |s| Shaped::fixed_vector(Cursor::fixed_type(&ctx, s), &ctx);
        assert_eq!(lanes("vector<4xi32>"), Some((4, Ty::I32)));
        assert_eq!([lanes("vector<[4]xi32>"), lanes("vector<2x2xi32>"), lanes("tensor<4xi32>"), lanes("i32")], [None; 4]);
    }

    #[test]
    fn aggregates() {
        let s = "!llvm.struct<(i8, i32, ptr, i16)>";
        assert_eq!(fields(s, &P64), Some(StructLayout { offsets: [0, 4, 8, 16].into(), size: 24, align: 8 }));
        assert_eq!(fields(s, &P32), Some(StructLayout { offsets: [0, 4, 8, 12].into(), size: 16, align: 4 }));
        assert_eq!(fields("!llvm.struct<packed (i8, i32)>", &P64), Some(StructLayout { offsets: [0, 1].into(), size: 5, align: 1 }));
        assert_eq!(fields("!llvm.struct<(i8, struct<(i16, i64)>, i8)>", &P64), Some(StructLayout { offsets: [0, 8, 24].into(), size: 32, align: 8 }));
        assert_eq!(fields("!llvm.struct<(i32, i64)>", &MlirDefaultLayout), Some(StructLayout { offsets: [0, 4].into(), size: 12, align: 4 }));
        assert_eq!(fields("!llvm.struct<()>", &P64), Some(StructLayout { offsets: Vec::new(), size: 0, align: 1 }));
        assert_eq!(size_align("!llvm.array<3 x struct<(i32, f64)>>", &P64), Some((48, 8)));
        assert_eq!(size_align("!llvm.array<4 x ptr>", &P64), Some((32, 8)));
        assert_eq!(size_align("!llvm.array<4 x ptr>", &P32), Some((16, 4)));
        // 元素按含尾部填充的大小排
        assert_eq!(size_align("!llvm.array<4 x i24>", &MlirDefaultLayout), Some((16, 4)));
        assert_eq!(size_align("!llvm.array<4 x vector<3xi32>>", &P64), Some((64, 16)));
    }

    #[test]
    fn unknown_aggregates() {
        for t in ["!llvm.struct<\"a\", opaque>", "!llvm.struct<(i8, struct<\"a\", opaque>)>", "!llvm.array<2 x struct<\"a\", opaque>>", "!llvm.struct<(i8, vector<[4]xi32>)>"] {
            assert_eq!(size_align(t, &P64), None, "{t}");
        }
        // 溢出
        let big = "array<4611686018427387904 x i64>";
        assert_eq!(size_align(&alloc::format!("!llvm.{big}"), &P64), None);
        let half = "array<9223372036854775807 x i8>";
        assert_eq!(size_align(&alloc::format!("!llvm.{half}"), &P64), Some((i64::MAX as u64, 1)));
        assert_eq!(size_align(&alloc::format!("!llvm.struct<({half}, {half}, {half})>"), &P64), None);
    }

    #[test]
    fn gep_offsets() {
        assert_eq!(gep("5", "", "i32", &P64), Some(20));
        assert_eq!(gep("-2", "", "i64", &P64), Some(-16));
        let s = "!llvm.struct<(i8, ptr, array<4 x i16>)>";
        assert_eq!(gep("1, 2, 3", "", s, &P64), Some(24 + 16 + 6));
        assert_eq!(gep("1, 2, 3", "", s, &P32), Some(16 + 8 + 6));
        assert_eq!(gep("0, 1", "", "!llvm.struct<(i32, i64)>", &MlirDefaultLayout), Some(4));
        // 下标按含尾部填充的大小走，同数组的总大小
        assert_eq!(gep("0, 3", "", "!llvm.array<4 x i24>", &MlirDefaultLayout), Some(12));
        assert_eq!(gep("3", "", "i24", &MlirDefaultLayout), Some(12));
        assert_eq!(gep("0, 3", "", "!llvm.array<4 x vector<3xi32>>", &P64), Some(48));
        // 动态下标是常量
        assert_eq!(gep("%c", ", i64", "i32", &P64), Some(12));
        assert_eq!(gep("%c, 2, %n", ", i64, i32", s, &P64), Some(3 * 24 + 16 - 2));
    }

    #[test]
    fn unknown_gep_offsets() {
        let s = "!llvm.struct<(i8, i32)>";
        // 不是常量的动态下标
        assert_eq!(gep("%x", ", i64", "i32", &P64), None);
        // 字段下标越界、为负
        assert_eq!(gep("0, 2", "", s, &P64), None);
        assert_eq!(gep("0, -1", "", s, &P64), None);
        // 标量里没有元素；大小不知道
        assert_eq!(gep("0, 0", "", "i32", &P64), None);
        assert_eq!(gep("0", "", "!llvm.struct<\"a\", opaque>", &P64), None);
        assert_eq!(gep("1", "", "vector<[4]xi32>", &P64), None);
        // 溢出
        assert_eq!(gep("2", "", "!llvm.array<9223372036854775807 x i8>", &P64), None);
        assert_eq!(gep("1, 1", "", "!llvm.array<9223372036854775807 x i8>", &P64), None);
    }
}
