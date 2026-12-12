//! op 自己的约束（SPEC 12.13）：写在 `#[mlir::op(.., traits(..))]` 里，宏生成检查，运行时用这里的类型。
//!
//! - 类型约束项 `约束名(字段, ..)`：[`TypeConstraint`]。
//! - 无参的 trait 位（`SameOperandsAndResultShape` 等）：[`OpTypes`] 的方法。
//! - 带参数的结构约束：[`Constraint`]。

use alloc::{format, string::String, vec::Vec};

use mlircontext::{Attribute, Context, Dim, OpId, ShapedKind, ShapedType as _, Signedness, Type, ValueId};

use crate::SsaCfg;

/// 带参数的结构约束：`traits(..)` 里的 `名字(字段, ..)`（不是类型约束名、也不是 `AllTypesMatch` 的），宏生成
/// `<名字 as Constraint<_>>::check(ctx, ssa, op, (&self.字段, ..))`（`op` 是被校验的 op 自己，查父 op、相邻 op 时用）。
/// 实现者是零大小的标记结构体：通用的放这里，只一个方言用的放该方言；`A` 是字段引用的元组，由编译器核对字段类型。
/// 报错的文字不带 op 名
pub trait Constraint<A> {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, args: A) -> Result<(), String>;
}

// 按 trait 位的通用检查（MLIR `OpDefinition.cpp` 的 `OpTrait::impl::verify*`），文字同上游。
// `#[mlir::op]` 按 `traits(..)` 里有的位生成对这些方法的调用（SPEC 12.13）。

/// 一个 op 的操作数类型与结果类型（按位置平铺）
pub struct OpTypes<'t, 'a> {
    pub operands: Vec<&'t Type<'a>>,
    pub results: Vec<&'t Type<'a>>,
}

impl<'t, 'a> OpTypes<'t, 'a> {
    fn all(&self) -> impl Iterator<Item = &'t Type<'a>> + '_ {
        self.operands.iter().chain(self.results.iter()).copied()
    }

    /// `SameTypeOperands`
    pub fn same_type_operands(&self) -> Result<(), String> {
        if self.operands.windows(2).any(|w| w[0] != w[1]) {
            return Err(String::from("requires all operands to have the same type"));
        }
        Ok(())
    }

    /// `SameOperandsShape`
    pub fn same_operands_shape(&self) -> Result<(), String> {
        if !Self::compatible_shapes(self.operands.iter().copied()) {
            return Err(String::from("requires the same shape for all operands"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultShape`
    pub fn same_operands_and_result_shape(&self) -> Result<(), String> {
        if !Self::compatible_shapes(self.all()) {
            return Err(String::from("requires the same shape for all operands and results"));
        }
        Ok(())
    }

    /// `SameOperandsElementType`
    pub fn same_operands_element_type(&self) -> Result<(), String> {
        if !Self::same_elements(self.operands.iter().copied()) {
            return Err(String::from("requires the same element type for all operands"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultElementType`
    pub fn same_operands_and_result_element_type(&self) -> Result<(), String> {
        if !Self::same_elements(self.all()) {
            return Err(String::from("requires the same element type for all operands and results"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultType`：元素类型相同、形状相容
    pub fn same_operands_and_result_type(&self) -> Result<(), String> {
        if !(Self::same_elements(self.all()) && Self::compatible_shapes(self.all())) {
            return Err(String::from("requires the same type for all operands and results"));
        }
        Ok(())
    }

    /// 上游 `verifyCompatibleShapes`：都不是带形状的类型；或都带形状、秩相同（无秩的不比），每一维上静态的大小都相同
    pub fn compatible_shapes<'u, 'b: 'u>(types: impl Iterator<Item = &'u Type<'b>>) -> bool {
        let shapes: Vec<Option<Option<&[Dim]>>> = types.map(|t| t.shaped().map(|s| s.shape.as_deref())).collect();
        if shapes.iter().all(Option::is_none) {
            return true;
        }
        if shapes.iter().any(Option::is_none) {
            return false;
        }
        let ranked: Vec<&[Dim]> = shapes.iter().filter_map(|s| s.flatten()).collect();
        let Some(first) = ranked.first() else { return true };
        if ranked.iter().any(|r| r.len() != first.len()) {
            return false;
        }
        (0..first.len()).all(|i| {
            let mut fixed = ranked.iter().map(|r| &r[i]).filter(|d| **d != Dim::Dynamic);
            fixed.next().is_none_or(|d| fixed.all(|x| x == d))
        })
    }

    fn same_elements<'u, 'b: 'u>(types: impl Iterator<Item = &'u Type<'b>>) -> bool {
        let elems: Vec<&Type<'_>> = types.map(Type::element_type).collect();
        elems.windows(2).all(|w| w[0] == w[1])
    }

    /// 上游 `verifyElementwise`：有非标量操作数就要有非标量结果（反之亦然），非标量的都要同形状
    pub fn elementwise(&self) -> Result<(), String> {
        let (operands, results) = (&self.operands[..], &self.results[..]);
        let vector_or_tensor = |t: &&Type<'_>| t.shaped().is_some_and(|s| s.kind != mlircontext::ShapedKind::MemRef);
        let any_operand = operands.iter().any(vector_or_tensor);
        let any_result = results.iter().any(vector_or_tensor);
        if any_result && !any_operand {
            return Err(String::from("if a result is non-scalar, then at least one operand must be non-scalar"));
        }
        if any_operand && !any_result {
            return Err(String::from("if an operand is non-scalar, then there must be at least one non-scalar result"));
        }
        if !any_result {
            return Ok(());
        }
        if !results.iter().all(vector_or_tensor) {
            return Err(String::from("if an operand is non-scalar, then all results must be non-scalar"));
        }
        let mapped: Vec<&Type<'_>> = operands.iter().chain(results).filter(|t| vector_or_tensor(t)).copied().collect();
        let kind = mapped[0].shaped().map(|s| s.kind);
        if !mapped.iter().all(|t| t.shaped().map(|s| s.kind) == kind) || !Self::compatible_shapes(mapped.iter().copied()) {
            return Err(String::from("all non-scalar operands/results must have the same shape and base type"));
        }
        Ok(())
    }
}

// 操作数 / 结果的类型约束（上游 ODS 的 `TypeConstraint`，如 `FloatLike`）：判定与报错里的名字。
// `#[mlir::op(.., traits(FloatLike(lhs, rhs, result)))]` 的约束项由宏生成对这里的调用（SPEC 12.13）。

/// 一种类型约束。名字带 `Like` 的同上游：标量本身，或以它为元素的 vector / tensor（值语义容器）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeConstraint {
    /// `I1`：标量 `i1`
    I1,
    /// `BoolLike`：`i1`
    BoolLike,
    /// `FloatLike`：任意浮点
    FloatLike,
    /// `SignlessIntegerOrIndexLike`：无符号性的整数或 `index`
    SignlessIntegerOrIndexLike,
    /// `AnySignlessIntegerOrIndex`：标量的无符号性整数或 `index`
    SignlessIntegerOrIndex,
    /// arith 的 `Arith_SignlessIntegerOrIndexLike`：同上，但不要 `i0`
    NonZeroSignlessIntegerOrIndexLike,
    /// `SignlessFixedWidthIntegerLike`：不含 `index`、不含 `i0` 的无符号性整数
    SignlessFixedWidthIntegerLike,
    /// arith 的 `IndexCastTypeConstraint`：`NonZeroSignlessIntegerOrIndexLike`，或元素为它的 memref
    IndexCastLike,
    /// arith 的 `BitcastTypeConstraint`：`SignlessFixedWidthIntegerLike`、`FloatLike`，或元素为二者的 memref
    BitcastLike,
}

impl TypeConstraint {
    /// 报错里的名字（上游约束的 `summary`）
    pub fn summary(self) -> &'static str {
        match self {
            Self::I1 => "1-bit signless integer",
            Self::BoolLike => "bool-like",
            Self::FloatLike => "floating-point-like",
            Self::SignlessIntegerOrIndexLike => "signless-integer-like",
            Self::SignlessIntegerOrIndex => "signless integer or index",
            Self::NonZeroSignlessIntegerOrIndexLike => "signless-non-zero-bitwidth-integer-like",
            Self::SignlessFixedWidthIntegerLike => "signless-fixed-width-integer-like",
            Self::IndexCastLike => "signless-non-zero-bitwidth-integer-like or memref of signless-integer",
            Self::BitcastLike => "non-zero-bitwidth-signless-integer-or-float-like or memref of non-zero-bitwidth signless integer or float",
        }
    }

    /// `ty` 满足约束
    pub fn holds(self, ty: &Type<'_>) -> bool {
        match self {
            Self::I1 => *ty == Type::I1,
            Self::BoolLike => Self::like(ty, |t| *t == Type::I1),
            Self::FloatLike => Self::like(ty, Self::float),
            Self::SignlessIntegerOrIndexLike => Self::like(ty, |t| Self::signless(t, true) || *t == Type::Index),
            Self::SignlessIntegerOrIndex => Self::signless(ty, true) || *ty == Type::Index,
            Self::NonZeroSignlessIntegerOrIndexLike => Self::like(ty, Self::non_zero_or_index),
            Self::SignlessFixedWidthIntegerLike => Self::like(ty, |t| Self::signless(t, false)),
            Self::IndexCastLike => Self::like(ty, Self::non_zero_or_index) || Self::memref_of(ty, Self::non_zero_or_index),
            Self::BitcastLike => {
                let scalar = |t: &Type<'_>| Self::signless(t, false) || Self::float(t);
                Self::like(ty, scalar) || Self::memref_of(ty, scalar)
            }
        }
    }

    /// 第 `index` 个操作数（`what` 为 `operand`）或结果（`result`）的类型 `ty` 须满足约束；不满足时的报错同上游
    pub fn check(self, what: &str, index: usize, ty: &Type<'_>) -> Result<(), String> {
        if self.holds(ty) {
            return Ok(());
        }
        Err(format!("{what} #{index} must be {}, but got '{ty}'", self.summary()))
    }

    /// 标量本身满足 `scalar`，或是元素满足 `scalar` 的 vector / tensor
    fn like(ty: &Type<'_>, scalar: impl Fn(&Type<'_>) -> bool) -> bool {
        match ty.shaped() {
            Some(s) if s.kind != ShapedKind::MemRef => scalar(&s.elem),
            Some(_) => false,
            None => scalar(ty),
        }
    }

    /// 元素满足 `scalar` 的 memref
    fn memref_of(ty: &Type<'_>, scalar: impl Fn(&Type<'_>) -> bool) -> bool {
        ty.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef && scalar(&s.elem))
    }

    fn float(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(_))
    }

    /// 无符号性的整数；`zero` 时也要 `i0`
    fn signless(t: &Type<'_>, zero: bool) -> bool {
        matches!(t, Type::Integer { signedness: Signedness::Signless, width } if zero || *width != 0)
    }

    fn non_zero_or_index(t: &Type<'_>) -> bool {
        Self::signless(t, false) || *t == Type::Index
    }
}

// 多个方言共用的有形状类型的结构约束（上游 `Dialect/Utils/VerificationUtils.cpp`、memref 的 `IndexedAccessOpInterface`）。

/// 有秩类型的动态维个数
fn dynamic_dims(ty: &Type<'_>) -> Option<usize> {
    Some(ty.shaped()?.shape.as_ref()?.iter().filter(|d| matches!(d, Dim::Dynamic)).count())
}

/// `DynamicSizes(sizes, result)`：动态大小操作数的个数等于结果类型的动态维数（`verifyDynamicDimensionCount`）
pub struct DynamicSizes;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for DynamicSizes {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (sizes, ty): (&Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        match dynamic_dims(ty) {
            Some(n) if n != sizes.len() => Err(format!("incorrect number of dynamic sizes, has {}, expected {n}", sizes.len())),
            _ => Ok(()),
        }
    }
}

/// `IndexedAccess(memref, indices)`：下标个数等于 memref 的秩（memref 的 `IndexedAccessOpInterface`）
pub struct IndexedAccess;

impl Constraint<(&ValueId, &Vec<ValueId>)> for IndexedAccess {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (memref, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        let Ok(m) = mlircontext::MemRefType::try_from(ssa.value(*memref).ty()) else { return Ok(()) };
        match m.rank() {
            Some(r) if r != indices.len() => Err(format!("invalid number of indices for accessed memref, expected {r} but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}

/// `static_*` 稠密数组属性的值（不是时为空）
fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().unwrap_or_default()
}

/// 上游 `verifyOffsetSizeAndStrideOp`：`max` 是 offsets / sizes / strides 各自的个数（`getArrayAttrMaxRanks`）
fn offset_size_stride(max: [usize; 3], dynamic: [&[ValueId]; 3], statics: [&Attribute<'_>; 3]) -> Result<(), String> {
    let [so, ss, st] = statics.map(self::statics);
    let [o, s, t] = dynamic;
    let count = |v: &[i64]| v.iter().filter(|n| **n == Dim::DYNAMIC).count();
    for (name, vals, st_vals) in [("sizes", s, &ss), ("strides", t, &st), ("offsets", o, &so)] {
        if vals.len() != count(st_vals) {
            return Err(format!("expected the number of '{name}' to match the number of dynamic entries in 'static_{name}' ({} vs {})", vals.len(), count(st_vals)));
        }
    }
    if !(so.len() == 1 && max[0] == 1) && so.len() != ss.len() {
        return Err(format!("expected mixed offsets rank to match mixed sizes rank ({} vs {}) so the rank of the result type is well-formed.", so.len(), ss.len()));
    }
    if ss.len() != st.len() {
        return Err(format!("expected mixed sizes rank to match mixed strides rank ({} vs {}) so the rank of the result type is well-formed.", ss.len(), st.len()));
    }
    for ((name, n), (vals, st_vals)) in [("offset", max[0]), ("size", max[1]), ("stride", max[2])].into_iter().zip([(o, &so), (s, &ss), (t, &st)]) {
        if st_vals.len() != n {
            return Err(format!("expected {n} {name} values, got {}", st_vals.len()));
        }
        if vals.len() != count(st_vals) {
            return Err(format!("expected {} dynamic {name} values", count(st_vals)));
        }
    }
    if let Some(n) = so.iter().find(|n| **n < 0 && **n != Dim::DYNAMIC) {
        return Err(format!("expected offsets to be non-negative, but got {n}"));
    }
    if let Some(n) = ss.iter().find(|n| **n < 0 && **n != Dim::DYNAMIC) {
        return Err(format!("expected sizes to be non-negative, but got {n}"));
    }
    Ok(())
}

/// 字段引用的元组：带秩的值或类型，再是 offsets / sizes / strides 的动态值与静态属性
type Oss<'f, R> = (R, &'f Vec<ValueId>, &'f Vec<ValueId>, &'f Vec<ValueId>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>);

/// `OffsetSizeStride(源, offsets, sizes, strides, static_offsets, static_sizes, static_strides)`：`OffsetSizeAndStrideOpInterface`，
/// 三者的个数都是“源”的秩（源是值时取其类型，是结果字段时取字段）
pub struct OffsetSizeStride;

impl Constraint<Oss<'_, &ValueId>> for OffsetSizeStride {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, o, s, t, so, ss, st): Oss<'_, &ValueId>) -> Result<(), String> {
        let r = ssa.value(*src).ty().dims().map_or(0, |d| d.len());
        offset_size_stride([r; 3], [o, s, t], [so, ss, st])
    }
}

impl Constraint<Oss<'_, &Type<'static>>> for OffsetSizeStride {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty, o, s, t, so, ss, st): Oss<'_, &Type<'static>>) -> Result<(), String> {
        let r = ty.dims().map_or(0, |d| d.len());
        offset_size_stride([r; 3], [o, s, t], [so, ss, st])
    }
}

/// `memref.reinterpret_cast` 的 `OffsetSizeAndStrideOpInterface`：一个偏移，大小与步长各结果的秩个
pub struct SingleOffsetSizeStride;

impl Constraint<Oss<'_, &Type<'static>>> for SingleOffsetSizeStride {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty, o, s, t, so, ss, st): Oss<'_, &Type<'static>>) -> Result<(), String> {
        let r = ty.dims().map_or(0, |d| d.len());
        offset_size_stride([1, r, r], [o, s, t], [so, ss, st])
    }
}

/// 上游 `computeRankReductionMask`（不把动态当匹配）：`original` 去掉哪些 1 维得到 `reduced`
pub(crate) fn rank_reduction_mask(original: &[i64], reduced: &[i64]) -> Option<Vec<bool>> {
    let mut unused = alloc::vec![false; original.len()];
    let mut k = 0;
    for (i, &o) in original.iter().enumerate() {
        if k < reduced.len() && o == reduced[k] {
            k += 1;
            continue;
        }
        unused[i] = true;
        if o != 1 {
            return None;
        }
    }
    (k == reduced.len()).then_some(unused)
}

/// 上游 `verifyInBoundsSlice`：静态的偏移、大小、步长不越出 `shape`
pub(crate) fn in_bounds_slice(shape: &[i64], offsets: &[i64], sizes: &[i64], strides: &[i64]) -> Result<(), String> {
    for (i, (((&n, &o), &s), &t)) in shape.iter().zip(offsets).zip(sizes).zip(strides).enumerate() {
        if n == Dim::DYNAMIC || o == Dim::DYNAMIC {
            continue;
        }
        if o >= n {
            return Err(format!("offset {i} is out-of-bounds: {o} >= {n}"));
        }
        if s == Dim::DYNAMIC || t == Dim::DYNAMIC || s == 0 {
            continue;
        }
        let last = o + (s - 1) * t;
        if last >= n {
            return Err(format!("slice along dimension {i} runs out-of-bounds: {last} >= {n}"));
        }
    }
    Ok(())
}

/// `[[0, 1], [2]]` 形式的 reassociation 属性
pub(crate) fn reassociation(a: &Attribute<'_>) -> Vec<Vec<i64>> {
    let Attribute::Array(groups) = a else { return Vec::new() };
    groups
        .iter()
        .map(|g| match g {
            Attribute::Array(xs) => xs.iter().filter_map(|x| x.int().ok().and_then(|v| i64::try_from(v).ok())).collect(),
            _ => Vec::new(),
        })
        .collect()
}
