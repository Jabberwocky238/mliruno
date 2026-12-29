//! 行为"折叠"：op 能不能直接算成常量、或已有的值。
//!
//! - [`Fold`]：按具体 op 实现；常量操作数的值作为参数传入。`ConstantLike` 的 op 也实现它，返回自己的值，
//!   常量操作数的值就是这样取到的。也可以原地改写（[`Fold::fold_in_place`]，MLIR 里 fold 返回自己的结果的情形）。
//! - [`Materialize`]：把折叠得到的值做成常量 op，按具体的常量 op 实现，按方言登记（MLIR 的 `materializeConstant`）。
//! - 按 trait 的通用规则（[`FoldTable::fold`] 里，op 自己的实现折不动时）：
//!   - `IsIdempotent`：`f(x, x) → x`，`f(f(x)) → f(x)`；
//!   - `IsCommutative`：常量操作数挪到最后（原地修改）。

mod affine;
mod arith;
mod builtin;
mod bufferization;
mod complex;
mod index;
mod linalg;
mod llvm;
mod math;
mod vector;
mod memref;
mod quant;

pub(crate) use memref::{cast_foldable_into_consumer, strides_and_offset};
mod tensor;
mod tosa;
#[cfg(test)]
mod test_arith;
#[cfg(test)]
mod test_builtin;
#[cfg(test)]
mod test_math;
mod ub;

pub(in crate::behaviors) use arith::{float_to_int, has_flags, int_to_float};
pub(in crate::behaviors) use vector::mask_format;
use ub::poison;

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Entry, Table, Typed};
use mlircontext::{Attr, AttrData, Context, Op, Operation, OpId, Traits, Ty, ValueId};
use mlirformat::{ApInt, Const};
use mlirformat::dialects;
use StaticSingleAssignment;

/// 一个结果折叠成什么
#[derive(Debug, Clone, PartialEq)]
pub enum Folded {
    /// 已有的值
    Value(ValueId),
    /// 常量
    Attr(Attr),
}

/// 折叠的结果
#[derive(Debug, Clone, PartialEq)]
pub enum FoldOutcome {
    /// 折不动
    None,
    /// op 被原地改写（如交换律挪了操作数），仍然保留
    InPlace,
    /// 每个结果折叠成什么；op 可以删掉
    Replace(Vec<Folded>),
}

/// 行为"折叠"：按具体 op 实现
pub trait Fold<'a>: Op {
    /// `consts[i]`：第 i 个操作数是常量时它的值（借自 IR，折出的常量要 `into_static`）。折不动返回 `None`
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>>;

    /// 便宜的预判，不转换出结构体：为假时 [`Self::fold`] 与 [`Self::fold_in_place`] 一定都折不动。默认为真
    fn may_fold(_ssa: &StaticSingleAssignment<'_>, _op: OpId) -> bool
    where
        Self: Sized,
    {
        true
    }

    /// 原地改写：返回改写后的 op（同名、结果与 region 分组不变），由调用方写回；`fold` 折不动时才问。没有改动返回 `None`
    fn fold_in_place(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, _consts: &[Option<Attr>]) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }
}

/// 行为"物化常量"：按具体的常量 op 实现
pub trait Materialize<'a>: Op + Sized {
    /// 值为 `value`、类型为 `ty` 的常量 op；做不出返回 `None`。`ssa` 用来取 `ty` 的结构
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self>;
}

/// 先折叠，折不动再原地改写：折出结果为 `Err`，否则为原地改写后的 op（没改动为 `None`）
fn fold_consts<'a, T: Fold<'a>>(t: &T, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Result<Option<T>, Vec<Folded>> {
    match t.fold(ssa, op, consts) {
        Some(r) => Err(r),
        None => Ok(t.fold_in_place(ssa, op, consts)),
    }
}

/// 操作数个数不超过它时，折叠用的常量表放在栈上
const SMALL: usize = 4;

pub trait FoldHandler: Send + Sync {
    /// 没有常量操作数时折叠（常量 op 取自己的值）
    fn fold_alone(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Folded>>;

    /// 先 [`Fold::fold`]，折不动再原地改写并写回（op 只转换成结构体一次）；常量操作数的值从 `table` 取，借自 IR
    fn fold_or_in_place(&self, table: &FoldTable, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome;

    /// 给定各操作数的常量值折叠，不改 IR（不做原地改写）
    fn fold_with<'a>(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>>;
}

pub trait MaterializeHandler: Send + Sync {
    /// (完整 op 名, 状态)
    fn state<'a>(&self, ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<(String, Operation)>;
}

impl<T: for<'a> Fold<'a>> FoldHandler for Typed<T> {
    fn fold_alone(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Folded>> {
        ssa.op(op).get::<T>()?.fold(ssa, op, &[])
    }

    fn fold_or_in_place(&self, table: &FoldTable, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome {
        let may = T::may_fold(ssa, op);
        // 测试里照旧折一遍，断言确实折不动
        if !may && !cfg!(debug_assertions) {
            return FoldOutcome::None;
        }
        let Some(t) = ssa.op(op).get::<T>() else { return FoldOutcome::None };
        let new = {
            let ssa = &*ssa;
            let operands = ssa.op(op).operands();
            let konst = |v: ValueId| ssa.value(v).defining_op().and_then(|d| table.constant_ref(ctx, ssa, d));
            // 操作数不多时放在栈上，不分配
            let r = if operands.len() <= SMALL {
                let held: [Option<Cow<'_, Attr>>; SMALL] = core::array::from_fn(|i| operands.get(i).and_then(|&v| konst(v)));
                let consts: [Option<Attr>; SMALL] = core::array::from_fn(|i| held[i].as_deref());
                fold_consts(&t, ssa, op, &consts[..operands.len()])
            } else {
                let held: Vec<Option<Cow<'_, Attr>>> = operands.iter().map(|&v| konst(v)).collect();
                let consts: Vec<Option<Attr>> = held.iter().map(|c| c.as_deref()).collect();
                fold_consts(&t, ssa, op, &consts)
            };
            debug_assert!(may || matches!(r, Ok(None)), "预判折不动，却折动了");
            match r {
                Err(r) => return FoldOutcome::Replace(r),
                Ok(new) => new,
            }
        };
        match new {
            Some(new) if ssa.op_mut(op).update(&new).is_ok() => FoldOutcome::InPlace,
            _ => FoldOutcome::None,
        }
    }

    fn fold_with<'a>(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        ssa.op(op).get::<T>()?.fold(ssa, op, consts)
    }
}

impl<T: for<'a> Materialize<'a>> MaterializeHandler for Typed<T> {
    fn state<'a>(&self, ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<(String, Operation)> {
        let t = T::materialize(ssa, value, ty)?;
        Some((Typed::<T>::name(), t.state(ssa.cfg().interners())))
    }
}

/// "折叠"的注册表：完整 op 名 → 折叠实现；方言名 → 物化常量的实现。由用到它的 pass 保存
impl<T: for<'a> Fold<'a> + 'static> Entry<T> for dyn FoldHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

#[derive(Default)]
pub struct FoldTable {
    folds: Table<dyn FoldHandler>,
    constants: Table<dyn MaterializeHandler>,
}

impl FoldTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// op `name` 登记了折叠
    pub(crate) fn covers(&self, name: &str) -> bool {
        self.folds.contains(name)
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        t.linalg();
        t.tosa();
        t.add::<dialects::bufferization::ToTensorOp>().add::<dialects::bufferization::ToBufferOp>().add::<dialects::bufferization::CloneOp>();
        t.add::<dialects::ub::PoisonOp>();
        t.materialize_with::<dialects::ub::PoisonOp>("ub");
        t.add::<dialects::affine::ApplyOp>().add::<dialects::affine::MinOp>().add::<dialects::affine::MaxOp>();
        t.add::<dialects::affine::LinearizeIndexOp>();
        t.add::<dialects::affine::DelinearizeIndexOp>();
        t.add::<dialects::quant::DequantizeCastOp>().add::<dialects::quant::QuantizeCastOp>().add::<dialects::quant::StorageCastOp>();
        t.materialize_with::<dialects::arith::Constant>("affine");
        t.add::<dialects::builtin::UnrealizedConversionCast>();
        t.add::<dialects::complex::ConstantOp>();
        t.add::<dialects::complex::BitcastOp>().add::<dialects::complex::CreateOp>().add::<dialects::complex::ReOp>().add::<dialects::complex::ImOp>();
        t.add::<dialects::complex::AddOp>().add::<dialects::complex::SubOp>().add::<dialects::complex::MulOp>().add::<dialects::complex::DivOp>();
        t.add::<dialects::complex::NegOp>().add::<dialects::complex::LogOp>().add::<dialects::complex::ExpOp>().add::<dialects::complex::ConjOp>();
        // `ComplexDialect::materializeConstant`：先 `complex.constant`，再 `arith.constant`
        t.materialize_with::<dialects::complex::ConstantOp>("complex");
        t.materialize_with::<dialects::arith::Constant>("complex");
        t.add::<dialects::arith::Constant>();
        t.add::<dialects::arith::AddI>().add::<dialects::arith::SubI>().add::<dialects::arith::MulI>();
        t.add::<dialects::arith::DivSI>()
            .add::<dialects::arith::DivUI>()
            .add::<dialects::arith::CeilDivSI>()
            .add::<dialects::arith::CeilDivUI>()
            .add::<dialects::arith::FloorDivSI>();
        t.add::<dialects::arith::RemSI>().add::<dialects::arith::RemUI>();
        t.add::<dialects::arith::AndI>().add::<dialects::arith::OrI>().add::<dialects::arith::XOrI>();
        t.add::<dialects::arith::ShLI>().add::<dialects::arith::ShRSI>().add::<dialects::arith::ShRUI>();
        t.add::<dialects::arith::MaxSI>().add::<dialects::arith::MaxUI>().add::<dialects::arith::MinSI>().add::<dialects::arith::MinUI>();
        t.add::<dialects::arith::CmpI>().add::<dialects::arith::Select>();
        t.add::<dialects::arith::ExtSI>()
            .add::<dialects::arith::ExtUI>()
            .add::<dialects::arith::TruncI>()
            .add::<dialects::arith::IndexCast>()
            .add::<dialects::arith::IndexCastUI>();
        t.add::<dialects::arith::AddF>()
            .add::<dialects::arith::SubF>()
            .add::<dialects::arith::MulF>()
            .add::<dialects::arith::DivF>()
            .add::<dialects::arith::RemF>()
            .add::<dialects::arith::NegF>();
        t.add::<dialects::arith::MaxNumF>().add::<dialects::arith::MinNumF>().add::<dialects::arith::MaximumF>().add::<dialects::arith::MinimumF>();
        t.add::<dialects::arith::CmpF>();
        t.add::<dialects::arith::SIToFP>()
            .add::<dialects::arith::UIToFP>()
            .add::<dialects::arith::FPToSI>()
            .add::<dialects::arith::FPToUI>()
            .add::<dialects::arith::ExtF>()
            .add::<dialects::arith::TruncF>();
        t.add::<dialects::arith::ConvertF>().add::<dialects::arith::FlushDenormals>();
        t.add::<dialects::arith::Bitcast>();
        // `ArithDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
        t.materialize_with::<dialects::ub::PoisonOp>("arith");
        t.materialize_with::<dialects::arith::Constant>("arith");
        t.add::<dialects::index::ConstantOp>()
            .add::<dialects::index::BoolConstantOp>()
            .add::<dialects::index::AddOp>()
            .add::<dialects::index::SubOp>()
            .add::<dialects::index::MulOp>()
            .add::<dialects::index::DivSOp>()
            .add::<dialects::index::DivUOp>()
            .add::<dialects::index::CeilDivSOp>()
            .add::<dialects::index::CeilDivUOp>()
            .add::<dialects::index::FloorDivSOp>()
            .add::<dialects::index::RemSOp>()
            .add::<dialects::index::RemUOp>()
            .add::<dialects::index::MaxSOp>()
            .add::<dialects::index::MaxUOp>()
            .add::<dialects::index::MinSOp>()
            .add::<dialects::index::MinUOp>()
            .add::<dialects::index::ShlOp>()
            .add::<dialects::index::ShrSOp>()
            .add::<dialects::index::ShrUOp>()
            .add::<dialects::index::AndOp>()
            .add::<dialects::index::OrOp>()
            .add::<dialects::index::XOrOp>()
            .add::<dialects::index::CastSOp>()
            .add::<dialects::index::CastUOp>()
            .add::<dialects::index::CmpOp>();
        t.materialize_with::<dialects::index::BoolConstantOp>("index");
        t.materialize_with::<dialects::index::ConstantOp>("index");
        t.add::<dialects::llvm::ConstantOp>();
        t.add::<dialects::llvm::ExtractValueOp>();
        t.add::<dialects::llvm::BitcastOp>();
        t.add::<dialects::llvm::PoisonOp>();
        t.add::<dialects::llvm::UndefOp>();
        t.add::<dialects::llvm::AddrSpaceCastOp>().add::<dialects::llvm::ICmpOp>().add::<dialects::llvm::GEPOp>().add::<dialects::llvm::ShuffleVectorOp>();
        t.add::<dialects::llvm::ZExtOp>().add::<dialects::llvm::ShlOp>().add::<dialects::llvm::OrOp>();
        t.add::<dialects::llvm::AddressOfOp>().add::<dialects::llvm::DSOLocalEquivalentOp>().add::<dialects::llvm::MetadataAsValueOp>().add::<dialects::llvm::ZeroOp>();
        t.materialize_with::<dialects::llvm::AddressOfOp>("llvm");
        t.materialize_with::<dialects::llvm::DSOLocalEquivalentOp>("llvm");
        t.materialize_with::<dialects::llvm::MetadataAsValueOp>("llvm");
        t.materialize_with::<dialects::llvm::ZeroOp>("llvm");
        t.materialize_with::<dialects::llvm::PoisonOp>("llvm");
        t.materialize_with::<dialects::llvm::UndefOp>("llvm");
        t.materialize_with::<dialects::llvm::ConstantOp>("llvm");
        t.add::<dialects::math::AbsF>().add::<dialects::math::AbsIOp>().add::<dialects::math::AcosOp>().add::<dialects::math::AcoshOp>();
        t.add::<dialects::math::AsinOp>().add::<dialects::math::AsinhOp>().add::<dialects::math::Atan2Op>().add::<dialects::math::AtanOp>();
        t.add::<dialects::math::AtanhOp>().add::<dialects::math::CbrtOp>().add::<dialects::math::CeilOp>().add::<dialects::math::CopySignOp>();
        t.add::<dialects::math::CosOp>().add::<dialects::math::CoshOp>().add::<dialects::math::CountLeadingZerosOp>().add::<dialects::math::CountTrailingZerosOp>();
        t.add::<dialects::math::CtPopOp>().add::<dialects::math::ErfOp>().add::<dialects::math::ErfcOp>().add::<dialects::math::Exp2Op>();
        t.add::<dialects::math::ExpM1Op>().add::<dialects::math::ExpOp>().add::<dialects::math::FPowIOp>().add::<dialects::math::FloorOp>();
        t.add::<dialects::math::IPowIOp>().add::<dialects::math::IsFiniteOp>().add::<dialects::math::IsInfOp>().add::<dialects::math::IsNaNOp>();
        t.add::<dialects::math::IsNormalOp>().add::<dialects::math::Log10Op>().add::<dialects::math::Log1pOp>().add::<dialects::math::Log2Op>();
        t.add::<dialects::math::LogOp>().add::<dialects::math::PowFOp>().add::<dialects::math::RoundEvenOp>().add::<dialects::math::RoundOp>();
        t.add::<dialects::math::RsqrtOp>().add::<dialects::math::SinOp>().add::<dialects::math::SincosOp>().add::<dialects::math::SinhOp>();
        t.add::<dialects::math::SqrtOp>().add::<dialects::math::TanOp>().add::<dialects::math::TanhOp>().add::<dialects::math::TruncOp>();
        // `MathDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
        t.materialize_with::<dialects::ub::PoisonOp>("math");
        t.materialize_with::<dialects::arith::Constant>("math");
        t.add::<dialects::vector::BroadcastOp>().add::<dialects::vector::ConstantMaskOp>().add::<dialects::vector::InsertOp>().add::<dialects::vector::ExtractOp>();
        t.add::<dialects::vector::TransposeOp>().add::<dialects::vector::ShapeCastOp>().add::<dialects::vector::ExtractStridedSliceOp>().add::<dialects::vector::InsertStridedSliceOp>().add::<dialects::vector::Shuffle>().add::<dialects::vector::FromElementsOp>().add::<dialects::vector::ToElementsOp>().add::<dialects::vector::MultiDimReductionOp>().add::<dialects::vector::BitCastOp>().add::<dialects::vector::TransferReadOp>().add::<dialects::vector::TransferWriteOp>();
        // `VectorDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
        t.materialize_with::<dialects::ub::PoisonOp>("vector");
        t.materialize_with::<dialects::arith::Constant>("vector");
        t.add::<dialects::memref::AssumeAlignmentOp>()
            .add::<dialects::memref::CastOp>()
            .add::<dialects::memref::CopyOp>()
            .add::<dialects::memref::DeallocOp>()
            .add::<dialects::memref::DimOp>()
            .add::<dialects::memref::ExpandShapeOp>()
            .add::<dialects::memref::CollapseShapeOp>()
            .add::<dialects::memref::SubViewOp>()
            .add::<dialects::memref::ExtractStridedMetadataOp>()
            .add::<dialects::memref::LoadOp>()
            .add::<dialects::memref::MemorySpaceCastOp>()
            .add::<dialects::memref::PrefetchOp>()
            .add::<dialects::memref::RankOp>()
            .add::<dialects::memref::ReinterpretCastOp>()
            .add::<dialects::memref::StoreOp>()
            .add::<dialects::memref::TransposeOp>()
            .add::<dialects::memref::ViewOp>()
            .add::<dialects::memref::AtomicRMWOp>();
        t.materialize_with::<dialects::arith::Constant>("memref");
        t.add::<dialects::tensor::DimOp>()
            .add::<dialects::tensor::BitcastOp>()
            .add::<dialects::tensor::CastOp>()
            .add::<dialects::tensor::CollapseShapeOp>()
            .add::<dialects::tensor::ConcatOp>()
            .add::<dialects::tensor::ExpandShapeOp>()
            .add::<dialects::tensor::ExtractOp>()
            .add::<dialects::tensor::ExtractSliceOp>()
            .add::<dialects::tensor::InsertSliceOp>()
            .add::<dialects::tensor::PadOp>()
            .add::<dialects::tensor::FromElementsOp>()
            .add::<dialects::tensor::GatherOp>()
            .add::<dialects::tensor::InsertOp>()
            .add::<dialects::tensor::RankOp>()
            .add::<dialects::tensor::ReshapeOp>()
            .add::<dialects::tensor::SplatOp>();
        // `TensorDialect::materializeConstant`：先 `arith.constant`，再 `complex.constant`
        t.materialize_with::<dialects::arith::Constant>("tensor");
        t.materialize_with::<dialects::complex::ConstantOp>("tensor");
        t
    }

    /// 登记 `T` 的折叠（同名的旧登记被替换）
    pub fn add<T: for<'a> Fold<'a> + 'static>(&mut self) -> &mut Self {
        self.folds.add::<T>();
        self
    }

    /// 方言 `dialect` 的 op 折叠出的常量可以用 `T` 物化；同一方言登记多个时按登记顺序尝试，第一个做得出的胜出
    pub fn materialize_with<T: for<'a> Materialize<'a> + 'static>(&mut self, dialect: &str) -> &mut Self {
        self.constants.push(String::from(dialect), Box::new(Typed::<T>::new()));
        self
    }

    /// `ConstantLike` 的 op `op` 的值
    pub fn constant_value(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Attr> {
        self.constant_ref(ctx, ssa, op).map(|c| c.into_owned().into_static())
    }

    /// 值 `v` 由常量 op（`ConstantLike`）定义时它的值（MLIR 的 `m_Constant`），复制出来
    pub fn constant_attr(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Attr> {
        self.constant_value(ctx, ssa, ssa.value(v).defining_op()?)
    }

    /// 值 `v` 由常量 op 定义时它的值（MLIR 的 `m_Constant`）；取整数、bool 等用 [`Const`] 的方法
    pub fn constant_of<'a>(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Const<'a>> {
        let a = self.constant_ref(ctx, ssa, ssa.value(v).defining_op()?)?;
        Const::try_from(&*a).ok()
    }

    /// 值 `v` 由常量 op 定义、是整数标量时它的值（同 `constant_of(..)` 再 `Const::scalar_int`）；整数字面量直接解析，不分配
    pub fn scalar_int_of(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ApInt> {
        let a = self.constant_ref(ctx, ssa, ssa.value(v).defining_op()?)?;
        match &*a {
            x @ AttrData::Int { ty: Some(ty), .. } => x.int_at(ty),
            a => Const::try_from(a).ok()?.scalar_int(),
        }
    }

    /// 同 [`Self::constant_value`]，尽量借用 IR 里的属性：常量 op 的值就是它的 `value` 属性时（arith / complex.constant、
    /// 写了值的 ub.poison）不复制、也不转换成结构体；否则用它的折叠算出来。要留到改 IR 之后的值自己 `into_owned().into_static()`
    pub fn constant_ref<'s, 'a>(&self, ctx: &Context, ssa: &'s StaticSingleAssignment<'_>, op: OpId) -> Option<Cow<'s, Attr>> {
        let o = ssa.op(op).data();
        if !ctx.has_trait(o, Traits::CONSTANT_LIKE) || !o.operands().is_empty() {
            return None;
        }
        let h = self.folds.get(o.name())?;
        if let Some(v) = o.prop_or_attr(ssa.cfg().interners(), "value") {
            return Some(Cow::Borrowed(v));
        }
        match h.fold_alone(ssa, op)?.as_mut_slice() {
            [Folded::Attr(a)] => Some(Cow::Owned(core::mem::replace(a, AttrData::Unit))),
            _ => None,
        }
    }

    /// 常量值 `value`、类型 `ty`、由方言 `dialect` 的 op 折叠而来：做成常量 op 的 (完整 op 名, 状态)
    pub fn materialize<'a>(&self, ssa: &StaticSingleAssignment<'_>, dialect: &str, value: Attr, ty: Ty) -> Option<(String, Operation)> {
        self.constants.all(dialect).iter().find_map(|h| h.state(ssa, value, ty))
    }

    /// 按给定的操作数常量值 `consts` 折叠 `op`，不改 IR（MLIR 的 `Operation::fold(operands, results)` 中不原地改写的部分，
    /// 供 sccp 这类用分析出的常量折叠的 pass）：先用 op 自己的实现，再用 `IsIdempotent`
    pub fn fold_with<'a>(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if let Some(r) = self.folds.handler(ssa, op).and_then(|h| h.fold_with(ssa, op, consts)) {
            return Some(r);
        }
        idempotent(ctx, ssa, op).map(|v| alloc::vec![Folded::Value(v)])
    }

    /// 折叠 `op`：先用 op 自己的实现，再用按 trait 的通用规则
    pub fn fold(&self, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome {
        if let Some(h) = self.folds.handler(ssa, op) {
            match h.fold_or_in_place(self, ctx, ssa, op) {
                FoldOutcome::None => {}
                r => return r,
            }
        }
        if let Some(v) = idempotent(ctx, ssa, op) {
            return FoldOutcome::Replace(alloc::vec![Folded::Value(v)]);
        }
        if commutative(self, ctx, ssa, op) {
            return FoldOutcome::InPlace;
        }
        FoldOutcome::None
    }
}

/// `IsIdempotent`：`f(x, x) → x`；`f(f(x)) → f(x)`（内层与外层同种、同属性）
fn idempotent(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
    let o = ssa.op(op).data();
    if !ctx.has_trait(o, Traits::IS_IDEMPOTENT) || ssa.op(op).results().len() != 1 {
        return None;
    }
    match *ssa.op(op).operands() {
        [a, b] if a == b => Some(a),
        [a] => {
            let inner = ssa.value(a).defining_op()?;
            let i = ssa.op(inner).data();
            (i.name() == o.name() && i.same_attrs(o)).then_some(a)
        }
        _ => None,
    }
}

/// `IsCommutative`：把常量操作数稳定地挪到最后；有改动返回 `true`
fn commutative(table: &FoldTable, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> bool {
    if !ctx.has_trait(ssa.op(op).data(), Traits::IS_COMMUTATIVE) {
        return false;
    }
    // 先只看定义 op 有没有 `ConstantLike`（不是的一定不是常量，只查位）：这样的操作数至多一个且在最后时，
    // 不管它算不算常量顺序都不用动（多数情况），不分配，直接返回
    let maybe = |v: ValueId| ssa.value(v).defining_op().is_some_and(|d| ctx.has_trait(ssa.op(d).data(), Traits::CONSTANT_LIKE));
    let (mut seen, mut count) = (false, 0usize);
    if ssa.op(op).operands().iter().all(|&v| {
        let c = maybe(v);
        seen |= c;
        count += usize::from(c);
        c || !seen
    }) && count <= 1
    {
        return false;
    }
    // 常量操作数已经都在最后：不分配，直接返回
    let konst = |v: ValueId| ssa.value(v).defining_op().is_some_and(|d| table.constant_ref(ctx, ssa, d).is_some());
    let mut seen = false;
    if ssa.op(op).operands().iter().all(|&v| {
        let c = konst(v);
        seen |= c;
        c || !seen
    }) {
        return false;
    }
    // 稳定地把常量挪到最后：非常量按原先后，再接常量；操作数不多时放在栈上，不分配
    let n = ssa.op(op).operands().len();
    if n <= SMALL {
        let mut vs = [ssa.op(op).operands()[0]; SMALL];
        vs[..n].copy_from_slice(ssa.op(op).operands());
        let mut is_const = [false; SMALL];
        for i in 0..n {
            is_const[i] = konst(vs[i]);
        }
        let mut order = vs;
        let mut k = 0;
        for c in [false, true] {
            for i in (0..n).filter(|&i| is_const[i] == c) {
                order[k] = vs[i];
                k += 1;
            }
        }
        if order[..n] == vs[..n] {
            return false;
        }
        for (i, &v) in order[..n].iter().enumerate() {
            ssa.op_mut(op).set_operand(i, v);
        }
        return true;
    }
    let vs = ssa.op(op).operands().to_vec();
    let is_const: Vec<bool> = vs.iter().map(|&v| konst(v)).collect();
    let mut order: Vec<usize> = (0..vs.len()).collect();
    order.sort_by_key(|&i| is_const[i]);
    if order.iter().enumerate().all(|(i, &j)| i == j) {
        return false;
    }
    for (i, j) in order.into_iter().enumerate() {
        ssa.op_mut(op).set_operand(i, vs[j]);
    }
    true
}
