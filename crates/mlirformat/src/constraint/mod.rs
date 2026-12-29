//! op 自己的约束（SPEC 12.13）：写在 `#[mlir::op(.., traits(..))]` 里，宏生成检查，运行时用这里的类型。
//!
//! - 类型约束项 `约束名(字段, ..)`、`约束名<参数>(字段, ..)`：实现 [`TypeConstraint`] 的标记类型，名字同 ODS（`types.rs`、
//!   `shaped_types.rs`、`llvm_types.rs`、`transform_types.rs`）；只一个方言用的放该方言的 `constraints.rs`。
//! - 无参的 trait 位（`SameOperandsAndResultShape` 等）：[`OpTypes`] 的方法；`AttrSizedOperandSegments` 等：`segments.rs`。
//! - `AllTypesMatch` / `AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch`、`TypesMatchWith<X>`：`type_matches.rs`。
//! - 带参数的结构约束：[`Constraint`]。

mod attrs;
mod branch;
mod llvm_types;
mod segments;
mod shaped_types;
mod transform_types;
mod type_matches;
mod types;

pub(crate) use types::type_constraint;

pub use attrs::{
    AnyAttr, SymbolRefAttr, FlatSymbolRefAttr, DictionaryAttr, AffineMapAttr, TypedArrayAttr, StrArrayAttr, TypeArrayAttr, SymbolRefArrayAttr, FlatSymbolRefArrayAttr, BoolArrayAttr, AffineMapArrayAttr, DictArrayAttr, IndexListArrayAttr,
    AnyAttrOf, AnyOfAttrs, ArrayAttr, ArrayCount, ArrayMaxCount, ArrayMinCount, AttrConstraint, AttrField, BoolAttr, ConfinedAttr, DenseArrayCount, DenseArrayMaxCt, DenseArrayMinCt, DenseArrayNonNegative,
    DenseArraySorted, DenseArrayStrictlyPositive, DenseArrayStrictlySorted, DenseBoolArrayAttr, DenseI8ArrayAttr, DenseI16ArrayAttr, DenseI32ArrayAttr, DenseI64ArrayAttr, DenseIntArrayAttr, F16Attr,
    F32Attr, F64Attr, FloatAttr, I1Attr, I8Attr, I16Attr, I32ArrayAttr, I32Attr, I64ArrayAttr, I64Attr, IndexAttr, IntArrayAttr, IntAttr, IntIsOneOf, IntMaxValue, IntMinValue, IntNEQValue, IntNonNegative,
    IntPositive, IntPositivePowerOf2, IntPowerOf2, SI32Attr, SI64Attr, SIntAttr, StrAttr, TypeAttr, TypeAttrOf, UI32Attr, UI64Attr, UIntAttr, UnitAttr,
};
pub use branch::{BranchWeights, SuccessorOperands};
pub use llvm_types::{LLVM_AnyAggregate, LLVM_AnyFloat, LLVM_AnyPointer, LLVM_AnyStruct, LLVM_AnyVector, LLVM_PointerInAddressSpace, LLVM_ScalarOrVectorOf, LLVM_Type, LLVM_VectorOf};
pub use segments::{AttrSizedOperandSegments, AttrSizedResultSegments};
pub use shaped_types::{
    MemRefRankOf,
    ScalableVectorOfAnyRank, ScalableVectorOfLengthAndType,
    TensorOrMemRef,
    TensorRankOf,
    AnyShaped,
    AnyUnrankedMemRef, AnyRankedOrUnrankedMemRef, AnyNon0RankedMemRef, AnyNon0RankedOrUnrankedMemRef, StaticShapeMemRefOf, AnyStaticShapeMemRef, AnyStridedMemRef, AnyStridedMemRefOfRank,
    AnyNon0RankedOrUnrankedTensor, AnyNon0RankedTensor, AnyStaticShapeTensor, AnyUnrankedTensor, StaticShapeTensorOf,
    AnyMemRef, AnyRankedTensor, AnySparseTensor, AnyTensor, AnyVectorOfAnyRank, AnyVectorOfNonZeroRank, FixedVectorOfAnyRank, FixedVectorOfLengthAndType, MemRefOf, RankedTensorOf, TensorOf,
    VectorOfAnyRankOf, VectorOfLengthAndType, VectorOfNonZeroRankOf, VectorOfRankAndType,
};
pub use transform_types::{TransformHandleTypeInterface, TransformParamTypeInterface, TransformValueHandleTypeInterface};
pub use type_matches::{TypeMatch, TypesMatchWith};
pub use types::{
    AnyComplex, AnyFloat, AnyI, AnyInteger, AnySignedInteger, AnySignlessInteger, AnySignlessIntegerOrIndex, AnyType, AnyTypeOf, AnyUnsignedInteger, BF16, BitcastLike, BoolLike, Complex, F, F16, F32, F64, F80, F128, F4E2M1FN, F6E2M3FN, F6E3M2FN, F8E4M3FN, F8E4M3FNUZ, F8E5M2, F8E5M2FNUZ, F8E8M0FNU, FloatLike, I, I1, I8, I16, I32, I64,
    I128, Index, IndexCastLike, NonZeroSignlessIntegerOrIndexLike, SI, SignlessFixedWidthIntegerLike, SignlessIntegerOrIndexLike, TF32, TypeConstraint, UI,
};

use alloc::{format, string::String, vec::Vec};

use mlircontext::{Attribute, Context, Dim, Interners, OpId, ShapedType as _, Ty, Type};

use crate::SsaCfg;
use crate::shaped::Shaped;

/// 校验报错：同上游 `emitOpError`（[`Op`](Self::Op)，报出时加 "'<op 名>' op " 前缀）或 `emitError`（[`Plain`](Self::Plain)，不加）。
/// `From<String>` 是 `Op`：约束直接返回文字即可；移植上游手写 verify 时，上游是 `emitError()` 的写 [`plain`](Self::plain)。
/// 报出的一行由 [`line`](Self::line) 拼出；`Display` 只是文字本身（不带前缀）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyMsg {
    /// 上游 `emitOpError`
    Op(String),
    /// 上游 `emitError()`
    Plain(String),
}

impl VerifyMsg {
    /// 同上游 `emitError()`：报出的一行不带 "'<op 名>' op "
    pub fn plain(msg: impl Into<String>) -> Self {
        Self::Plain(msg.into())
    }

    /// 文字本身（不带前缀）
    pub fn text(&self) -> &str {
        match self {
            Self::Op(m) | Self::Plain(m) => m,
        }
    }

    /// 报给 op `name` 的完整一行：`Op` 加 "'<op 名>' op " 前缀，`Plain` 原样
    pub fn line(&self, name: &str) -> String {
        match self {
            Self::Op(m) => format!("'{name}' op {m}"),
            Self::Plain(m) => m.clone(),
        }
    }
}

impl From<String> for VerifyMsg {
    fn from(m: String) -> Self {
        Self::Op(m)
    }
}

impl From<&str> for VerifyMsg {
    fn from(m: &str) -> Self {
        Self::Op(String::from(m))
    }
}

impl core::fmt::Display for VerifyMsg {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.text())
    }
}

/// `traits(..)` 里的结构约束 `名字(字段, ..)`（不是类型约束名、也不是 `AllTypesMatch` 的）：只凭结构体与操作数的类型就能判断，所以
/// 拿不到 `ssa`。宏生成 `<名字 as Constraint<_>>::check((..))`，操作数与结果字段换成它们的类型（`&Type`、`Option<&Type>`、
/// `&[&Type]`），其余传字段的引用；一个字段都没列（`名字()`）时传结构体自己。
/// 实现者是零大小的标记结构体：通用的放这里，只一个方言用的放该方言；`A` 是参数的元组，由编译器核对。
/// 报错的文字不带 op 名：返回 `Result<(), String>`（同 `emitOpError`）或 `Result<(), VerifyMsg>`（要 `emitError` 时），宏统一转成 [`VerifyMsg`]
pub trait Constraint<A> {
    fn check(itn: &Interners, args: A) -> Result<(), impl Into<VerifyMsg>>;
}

/// `verify(..)` 里的结构约束：要上下文才能判断（父 op、region 里的块、操作数由谁定义）。`op` 是被校验的 op 自己，`A` 是字段引用的
/// 元组；其余同 [`Constraint`]
pub trait ContextConstraint<A> {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, args: A) -> Result<(), impl Into<VerifyMsg>>;
}

// 按 trait 位的通用检查（MLIR `OpDefinition.cpp` 的 `OpTrait::impl::verify*`），文字同上游。
// `#[mlir::op]` 按 `traits(..)` 里有的位生成对这些方法的调用（SPEC 12.13）。

/// 一个 op 的操作数类型与结果类型（按位置平铺）
pub struct OpTypes<'t> {
    pub itn: &'t Interners,
    pub operands: Vec<Ty>,
    pub results: Vec<Ty>,
}

impl OpTypes<'_> {
    fn all(&self) -> impl Iterator<Item = Ty> + '_ {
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
        if !Self::compatible_shapes(self.itn, self.operands.iter().copied()) {
            return Err(String::from("requires the same shape for all operands"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultShape`
    pub fn same_operands_and_result_shape(&self) -> Result<(), String> {
        if !Self::compatible_shapes(self.itn, self.all()) {
            return Err(String::from("requires the same shape for all operands and results"));
        }
        Ok(())
    }

    /// `SameOperandsElementType`
    pub fn same_operands_element_type(&self) -> Result<(), String> {
        if !Self::same_elements(self.itn, self.operands.iter().copied()) {
            return Err(String::from("requires the same element type for all operands"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultElementType`
    pub fn same_operands_and_result_element_type(&self) -> Result<(), String> {
        if !Self::same_elements(self.itn, self.all()) {
            return Err(String::from("requires the same element type for all operands and results"));
        }
        Ok(())
    }

    /// `SameOperandsAndResultType`：元素类型相同、形状相容
    pub fn same_operands_and_result_type(&self) -> Result<(), String> {
        if !(Self::same_elements(self.itn, self.all()) && Self::compatible_shapes(self.itn, self.all())) {
            return Err(String::from("requires the same type for all operands and results"));
        }
        Ok(())
    }

    /// 上游 `verifyCompatibleShapes`：都不是带形状的类型；或都带形状、秩相同（无秩的不比），每一维上静态的大小都相同
    pub fn compatible_shapes(itn: &Interners, types: impl Iterator<Item = Ty>) -> bool {
        let shapes: Vec<Option<Option<&[Dim]>>> = types.map(|t| Shaped::of(t, itn).map(|s| s.shape)).collect();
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

    fn same_elements(itn: &Interners, types: impl Iterator<Item = Ty>) -> bool {
        let elems: Vec<Ty> = types.map(|t| Shaped::elem_of(t, itn)).collect();
        elems.windows(2).all(|w| w[0] == w[1])
    }

    /// 上游 `verifyElementwise`：有非标量操作数就要有非标量结果（反之亦然），非标量的都要同形状
    pub fn elementwise(&self) -> Result<(), String> {
        let (operands, results) = (&self.operands[..], &self.results[..]);
        let vector_or_tensor = |t: &Ty| Shaped::of(*t, self.itn).is_some_and(|s| s.kind != mlircontext::ShapedKind::MemRef);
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
        let mapped: Vec<Ty> = operands.iter().chain(results).filter(|t| vector_or_tensor(t)).copied().collect();
        let kind = |t: Ty| Shaped::of(t, self.itn).map(|s| s.kind);
        if !mapped.iter().all(|t| kind(*t) == kind(mapped[0])) || !Self::compatible_shapes(self.itn, mapped.iter().copied()) {
            return Err(String::from("all non-scalar operands/results must have the same shape and base type"));
        }
        Ok(())
    }
}

// 多个方言共用的有形状类型的结构约束（上游 `Dialect/Utils/VerificationUtils.cpp`、memref 的 `IndexedAccessOpInterface`）。

/// 有秩类型的动态维个数
fn dynamic_dims(ty: &Type<'_>) -> Option<usize> {
    Some(ty.shaped()?.shape.as_ref()?.iter().filter(|d| matches!(d, Dim::Dynamic)).count())
}

/// `DynamicSizes(sizes, result)`：动态大小操作数的个数等于结果类型的动态维数（`verifyDynamicDimensionCount`）
pub struct DynamicSizes;

impl Constraint<(&[Ty], Ty)> for DynamicSizes {
    fn check(itn: &Interners, (sizes, ty): (&[Ty], Ty)) -> Result<(), String> {
        let sizes = &sizes.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let ty = itn.legacy_type(ty);
        match dynamic_dims(ty) {
            Some(n) if n != sizes.len() => Err(format!("incorrect number of dynamic sizes, has {}, expected {n}", sizes.len())),
            _ => Ok(()),
        }
    }
}

/// `IndexedAccess(memref, indices)`：下标个数等于 memref 的秩（memref 的 `IndexedAccessOpInterface`）
pub struct IndexedAccess;

impl Constraint<(Ty, &[Ty])> for IndexedAccess {
    fn check(itn: &Interners, (memref, indices): (Ty, &[Ty])) -> Result<(), String> {
        let memref = itn.legacy_type(memref);
        let indices = &indices.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let Ok(m) = mlircontext::MemRefType::try_from(memref) else { return Ok(()) };
        match m.rank() {
            Some(r) if r != indices.len() => Err(format!("invalid number of indices for accessed memref, expected {r} but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}

/// `static_*` 稠密数组属性的值（不是时为空）
fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

/// 上游 `verifyOffsetSizeAndStrideOp`：`max` 是 offsets / sizes / strides 各自的个数（`getArrayAttrMaxRanks`）
fn offset_size_stride(max: [usize; 3], dynamic: [&[&Type<'_>]; 3], statics: [&Attribute<'_>; 3]) -> Result<(), String> {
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
type Oss<'f, R> = (R, &'f [Ty], &'f [Ty], &'f [Ty], &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>);

/// `OffsetSizeStride(源, offsets, sizes, strides, static_offsets, static_sizes, static_strides)`：`OffsetSizeAndStrideOpInterface`，
/// 三者的个数都是“源”（操作数或结果）的秩
pub struct OffsetSizeStride;

impl Constraint<Oss<'_, Ty>> for OffsetSizeStride {
    fn check(itn: &Interners, (src, o, s, t, so, ss, st): Oss<'_, Ty>) -> Result<(), String> {
        let src = itn.legacy_type(src);
        let o = &o.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let s = &s.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let t = &t.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let r = src.dims().map_or(0, |d| d.len());
        offset_size_stride([r; 3], [o, s, t], [so, ss, st])
    }
}

/// `memref.reinterpret_cast` 的 `OffsetSizeAndStrideOpInterface`：一个偏移，大小与步长各结果的秩个
pub struct SingleOffsetSizeStride;

impl Constraint<Oss<'_, Ty>> for SingleOffsetSizeStride {
    fn check(itn: &Interners, (ty, o, s, t, so, ss, st): Oss<'_, Ty>) -> Result<(), String> {
        let ty = itn.legacy_type(ty);
        let o = &o.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let s = &s.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
        let t = &t.iter().map(|&t| itn.legacy_type(t)).collect::<Vec<_>>()[..];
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
            Attribute::Array(xs) => xs.iter().filter_map(|x| x.as_i64()).collect(),
            _ => Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::VerifyMsg;

    #[test]
    fn verify_msg_prefix() {
        assert_eq!(VerifyMsg::from("has 0 operands").line("func.return"), "'func.return' op has 0 operands");
        assert_eq!(VerifyMsg::plain("type of return operand 0").line("func.return"), "type of return operand 0");
    }
}
