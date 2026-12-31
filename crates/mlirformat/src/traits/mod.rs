//! `#[mlir::op(.., traits(..))]` 里写的东西（SPEC 6.4、12.13）：静态约束与访存声明，都只说 op 自己的字段。一类一个文件。
//!
//! - 类型约束 `约束名(字段, ..)`、`约束名<参数>(字段, ..)`：实现 [`TypeConstraint`] 的标记类型。标量在 `integer`、`float`、
//!   `complex`、`like`，容器在 `vector`、`tensor`、`memref`、`shaped`，方言的在 `llvm`、`transform`。
//! - 属性约束，写法同上：实现 [`AttrConstraint`]，在 `attr_*`。
//! - 无参的 trait 位（`SameOperandsAndResultShape` 等）：[`OpTypes`] 的方法，在 `op_types`。
//! - 字段之间的类型关系（`AllTypesMatch` 一族、`TypesMatchWith<X>`）：`type_match`。
//! - 访存声明（`Reads`、`Writes`、`Allocates` 等，SPEC 12.17.1）：不是检查，是别名分析用的事实，在 `mem_access`。
//! - 其余带参数的结构约束：实现 [`Constraint`]，在 `index_count`、`slice`。
//!
//! 静态约束只凭字段与类型判断，拿不到 `ssa`；名字同 ODS，报错文字照上游。要看上下文的在 [`verifys`](crate::verifys)；只一个方言用的也在这里，见 `dialects/`。

mod attr_array;
mod attr_constraint;
mod attr_predicate;
mod attr_scalar;
mod complex;
mod dialects;
mod float;
mod index_count;
mod integer;
mod like;
mod llvm;
mod mem_access;
mod memref;
mod op_types;
mod reshape;
mod shaped;
mod slice;
mod tensor;
mod transform;
mod type_constraint;
mod type_match;
mod vector;

pub(crate) use dialects::*;
pub(crate) use mem_access::DeadClass;
pub(crate) use reshape::reassociation;
pub(crate) use slice::{in_bounds_slice, rank_reduction_mask};
pub(crate) use type_constraint::type_constraint;

pub use attr_array::{
    ArrayAttr, IntArrayAttr, I32ArrayAttr, I64ArrayAttr, DenseIntArrayAttr, DenseBoolArrayAttr, DenseI8ArrayAttr, DenseI16ArrayAttr, DenseI32ArrayAttr, DenseI64ArrayAttr,
    TypedArrayAttr, StrArrayAttr, TypeArrayAttr, SymbolRefArrayAttr, FlatSymbolRefArrayAttr, BoolArrayAttr, AffineMapArrayAttr, DictArrayAttr, IndexListArrayAttr,
};
pub use attr_constraint::{AttrField, AttrConstraint, ConfinedAttr, AnyAttrOf, AnyOfAttrs, AnyAttr};
pub use attr_predicate::{
    IntMinValue, IntMaxValue, IntNEQValue, IntNonNegative, IntPositive, IntPowerOf2, IntPositivePowerOf2, IntIsOneOf, ArrayCount, DenseArrayCount, ArrayMinCount,
    DenseArrayMinCt, ArrayMaxCount, DenseArrayMaxCt, DenseArrayStrictlyPositive, DenseArrayNonNegative, DenseArraySorted, DenseArrayStrictlySorted,
};
pub use attr_scalar::{
    IntAttr, I1Attr, I8Attr, I16Attr, I32Attr, I64Attr, SIntAttr, SI32Attr, SI64Attr, UIntAttr, UI32Attr, UI64Attr, IndexAttr, FloatAttr, F16Attr, F32Attr, F64Attr,
    BoolAttr, UnitAttr, StrAttr, TypeAttr, TypeAttrOf, SymbolRefAttr, FlatSymbolRefAttr, DictionaryAttr, AffineMapAttr,
};
pub use complex::{AnyComplex, Complex};
pub use float::{AnyFloat, F, F16, F32, F64, F80, F128, BF16, TF32, F8E4M3FN, F8E5M2, F8E4M3FNUZ, F8E5M2FNUZ, F8E8M0FNU, F6E2M3FN, F6E3M2FN, F4E2M1FN};
pub use index_count::{DynamicMarkers, DynamicSizes, IndexedAccess};
pub use integer::{I, I1, I8, I16, I32, I64, I128, SI, UI, AnyI, AnyInteger, AnySignlessInteger, AnySignedInteger, AnyUnsignedInteger, Index, AnySignlessIntegerOrIndex};
pub use like::{BoolLike, FloatLike, SignlessIntegerOrIndexLike, NonZeroSignlessIntegerOrIndexLike, SignlessFixedWidthIntegerLike, IndexCastLike, BitcastLike};
pub use llvm::{LLVM_Type, LLVM_AnyFloat, LLVM_AnyPointer, LLVM_PointerInAddressSpace, LLVM_AnyStruct, LLVM_AnyAggregate, LLVM_AnyVector, LLVM_VectorOf, LLVM_ScalarOrVectorOf};
pub use mem_access::{Access, AccessKind, AccessResource, AccessSize, MemAccess, MemAccessFn, MemItem};
pub use memref::{
    MemRefOf, AnyMemRef, MemRefRankOf, AnyUnrankedMemRef, AnyRankedOrUnrankedMemRef, AnyNon0RankedMemRef, AnyNon0RankedOrUnrankedMemRef, StaticShapeMemRefOf,
    AnyStaticShapeMemRef, AnyStridedMemRef, AnyStridedMemRefOfRank,
};
pub use op_types::OpTypes;
pub use shaped::{TensorOrMemRef, AnyShaped};
pub use slice::{OffsetSizeStride, SingleOffsetSizeStride};
pub use tensor::{
    TensorOf, RankedTensorOf, AnyTensor, TensorRankOf, AnyRankedTensor, AnyUnrankedTensor, AnyNon0RankedTensor, AnyNon0RankedOrUnrankedTensor, StaticShapeTensorOf,
    AnyStaticShapeTensor, AnySparseTensor,
};
pub use transform::{TransformHandleTypeInterface, TransformParamTypeInterface, TransformValueHandleTypeInterface};
pub use type_constraint::{TypeConstraint, AnyTypeOf, AnyType};
pub use type_match::{TypeMatch, TypesMatchWith};
pub use vector::{
    VectorOfNonZeroRankOf, VectorOfAnyRankOf, FixedVectorOfAnyRank, VectorOfLengthAndType, FixedVectorOfLengthAndType, ScalableVectorOfAnyRank,
    ScalableVectorOfLengthAndType, VectorOfRankAndType, AnyVectorOfNonZeroRank, AnyVectorOfAnyRank,
};

use mlircontext::Context;

use crate::VerifyMsg;

/// `traits(..)` 里的结构约束 `名字(字段, ..)`（不是类型约束名、也不是 `AllTypesMatch` 的）：只凭结构体与操作数的类型就能判断，所以
/// 拿不到 `ssa`。宏生成 `<名字 as Constraint<_>>::check((..))`，操作数与结果字段换成它们的类型（`Ty`、`Option<Ty>`、
/// `&[Ty]`），其余传字段的引用；一个字段都没列（`名字()`）时传结构体自己。
/// 实现者是零大小的标记结构体：通用的放这里，只一个方言用的放该方言；`A` 是参数的元组，由编译器核对。
/// 报错的文字不带 op 名：返回 `Result<(), String>`（同 `emitOpError`）或 `Result<(), VerifyMsg>`（要 `emitError` 时），宏统一转成 [`VerifyMsg`]
pub trait Constraint<A> {
    fn check(ctx: &Context, args: A) -> Result<(), impl Into<VerifyMsg>>;
}
