//! 行为"可缓冲化"：张量语义的 op 怎样改写成缓冲区（memref）上的 op（MLIR 的 `BufferizableOpInterface`）。
//!
//! - [`Bufferize`]：按具体 op 结构体实现；回答第几个张量操作数会被读 / 写、与哪些值别名，以及怎样改写。
//! - 登记在行为表的一列里（[`OpRow::bufferize`]），经 [`Bufferizes`] 查；外部扩展往同一份 [`Behaviors`] 登记更多 op。
//! - 查询经 [`BufferAnalysis`]（上游 `AnalysisState`，借着 IR、选项与行为表），改写经 [`Bufferizer`]（包着 [`RuleRewriter`](crate::RuleRewriter)）。

mod analysis;
mod arg_attrs;
mod arith;
mod bufferization;
mod buffer_cast;
mod bufferizer;
mod copies;
mod error;
mod func;
mod func_state;
mod linalg;
mod memref_cast;
mod ml_program;
mod one_shot;
mod options;
mod scf;
mod slice;
mod slice_extraction;
mod tensor;
mod tensor_fill;
mod tensor_view;
mod traversal;
mod unstructured;
mod value_sets;
mod vector;
mod view_types;

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Op, OpId, StaticSingleAssignment, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects;

use super::{Behaviors, OpRow, Typed};

pub use analysis::BufferAnalysis;
pub(crate) use arg_attrs::ArgAttrs;
use copies::TensorCopies;
pub use bufferizer::Bufferizer;
pub use error::BufferizeError;
pub use func_state::FuncState;
pub use one_shot::OneShotState;
pub use options::{BufferizeOptions, Heuristic, LayoutMap, MemorySpace};
pub use slice::{Slice, SliceDim};
pub use traversal::Traversal;
pub(crate) use buffer_cast::BufferCast;
pub(crate) use memref_cast::MemRefCast;
pub(crate) use view_types::ViewTypes;

/// 两个值缓冲化后的关系（上游 `BufferRelation`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    /// 不知道（可能别名）
    Unknown,
    /// 同一块缓冲区
    Equivalent,
}

/// 一个张量操作数缓冲化后与之别名的值（上游 `AliasingValue`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alias {
    pub value: ValueId,
    pub relation: Relation,
    /// 一定别名（否则只是可能）
    pub definite: bool,
}

/// 与一个值别名的操作数（上游 `AliasingOpOperand`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AliasingOperand {
    pub op: OpId,
    pub index: usize,
    pub relation: Relation,
    pub definite: bool,
}

impl Alias {
    /// 一定等价
    pub fn equivalent(value: ValueId) -> Self {
        Self { value, relation: Relation::Equivalent, definite: true }
    }

    /// 只与 `op` 的第一个结果别名，一定等价
    fn result(a: &BufferAnalysis<'_, '_>, op: OpId) -> Vec<Self> {
        alloc::vec![Self::equivalent(a.ssa().op(op).results()[0])]
    }
}

/// 行为"可缓冲化"：按具体 op 实现。`i` 是张量操作数在 op 全部操作数里的下标
pub trait Bufferize<'a>: Op {
    /// 缓冲化后第 `i` 个操作数的缓冲区会被读（上游 `bufferizesToMemoryRead`）
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool;

    /// 缓冲化后第 `i` 个操作数的缓冲区会被写（上游 `bufferizesToMemoryWrite`）
    fn writes(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool;

    /// 缓冲化后与第 `i` 个操作数别名的值（上游 `getAliasingValues`）
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias>;

    /// 张量值 `v`（`op` 的结果或块参数）缓冲化后的类型（上游 `getBufferType`）；`stack` 是正在求的值，防止递归绕圈
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        a.default_buffer_type(ctx, op, v, stack)
    }

    /// 改写成缓冲区上的 op（上游 `bufferize`）；出错时返回诊断
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError>;

    /// 有张量语义，要缓冲化（上游 `hasTensorSemantics`；默认结果、操作数或 region 块参数里有张量）
    fn tensor_semantics(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId) -> bool {
        a.default_tensor_semantics(ctx, op)
    }

    /// 值 `v` 的缓冲区可以写（上游 `isWritable`；默认 op 结果可写、块参数不可写）
    fn writable(&self, a: &BufferAnalysis<'_, 'a>, _op: OpId, v: ValueId) -> bool {
        matches!(a.ssa().value(v).def(), mlircontext::Def::Result(..))
    }

    /// 第 `i` 个操作数必须原地（上游 `mustBufferizeInPlace`；默认无秩张量）
    fn must_in_place(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool {
        Shaped::tensor(a.ssa().value(a.ssa().op(op).operands()[i]).ty(), ctx).is_some_and(|t| !t.rank().is_some())
    }

    /// 读 `read` 与写 `write`（都是（op, 操作数下标））之间肯定不冲突（上游 `isNotConflicting`）
    fn not_conflicting(&self, _a: &BufferAnalysis<'_, 'a>, _op: OpId, _read: (OpId, usize), _write: (OpId, usize)) -> bool {
        false
    }

    /// 对这些操作数只逐元素访问（上游 `bufferizesToElementwiseAccess`）
    fn elementwise(&self, _a: &BufferAnalysis<'_, 'a>, _op: OpId, _operands: &[usize]) -> bool {
        false
    }

    /// 结果 `v` 缓冲化成新分配（上游 `bufferizesToAllocation`）
    fn allocation(&self, _a: &BufferAnalysis<'_, 'a>, _op: OpId, _v: ValueId) -> bool {
        false
    }

    /// 第 `i` 个 region 会重复执行（上游 `isRepetitiveRegion`；默认按 region 分支能否绕回自身）
    fn repetitive(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool {
        a.region_reaches(op, i, i)
    }

    /// 第 `i` 个 region 并行执行（上游 `isParallelRegion`）
    fn parallel(&self, _a: &BufferAnalysis<'_, 'a>, _op: OpId, _i: usize) -> bool {
        false
    }

    /// 结果 `v` 缓冲化后会写（上游 `resultBufferizesToMemoryWrite`）
    fn result_writes(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId) -> bool {
        a.default_result_writes(ctx, op, v)
    }

    /// 与值 `v`（结果或块参数）别名的操作数（上游 `getAliasingOpOperands`）
    fn aliasing_operands(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId) -> Vec<AliasingOperand> {
        a.default_aliasing_operands(ctx, op, v)
    }

    /// 子集插入（上游 `SubsetInsertionOpInterface`）：（源操作数, 目的操作数）的下标
    fn subset_insertion(&self) -> Option<(usize, usize)> {
        None
    }

    /// 子集提取（上游 `SubsetExtractionOpInterface`）：源操作数的下标
    fn subset_extraction(&self) -> Option<usize> {
        None
    }

    /// 访问的子集（上游 `SubsetOpInterface::getAccessedHyperrectangularSlice`）
    fn subset(&self, _ctx: &Context) -> Option<Slice> {
        None
    }

    /// 作为子集插入时，插入处就是整个目的：与目的等价的值都算同一子集（上游 `isEquivalentSubset` 只比目的，
    /// 如 `bufferization.materialize_in_destination`）；否则按提取 op 的切片比
    fn whole_destination(&self) -> bool {
        false
    }

    /// 子集插入：在 `before` 前构造从目的里取出插入处那块的子集提取（上游 `buildSubsetExtraction`）；做不出为 `None`
    fn build_subset_extraction(&self, _op: OpId, _b: &mut Bufferizer<'_, '_, 'a>, _before: OpId) -> Option<ValueId> {
        None
    }

    /// 构造子集提取要用到的值（上游 `getValuesNeededToBuildSubsetExtraction`）
    fn subset_extraction_values(&self) -> Vec<ValueId> {
        Vec::new()
    }

    /// 原地分析完后检查本 op 的前提，不满足时报错（上游 `verifyAnalysis`）
    fn verify_analysis(&self, _a: &BufferAnalysis<'_, 'a>, _op: OpId) -> Result<(), BufferizeError> {
        Ok(())
    }

    /// 缓冲化前解决原地分析定下的冲突（上游 `resolveConflicts`；默认给不原地的操作数插拷贝，
    /// 即 `resolveTensorOpOperandConflicts`）
    fn resolve_conflicts(&self, ctx: &Context, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        TensorCopies::new(b).resolve(ctx, op)
    }
}

/// 表里的一项：知道具体类型 `T`，取出结构体后调 `T` 的实现
pub trait Handler: Send + Sync {
    fn reads(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn aliases(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias>;
    fn buffer_type(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError>;
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), BufferizeError>;
    fn tensor_semantics(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> bool;
    fn writable(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool;
    fn must_in_place(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn not_conflicting(&self, a: &BufferAnalysis<'_, '_>, op: OpId, read: (OpId, usize), write: (OpId, usize)) -> bool;
    fn elementwise(&self, a: &BufferAnalysis<'_, '_>, op: OpId, operands: &[usize]) -> bool;
    fn allocation(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool;
    fn repetitive(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn parallel(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn result_writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool;
    fn aliasing_operands(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> Vec<AliasingOperand>;
    fn subset_insertion(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<(usize, usize)>;
    fn subset_extraction(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<usize>;
    fn subset(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<Slice>;
    fn whole_destination(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> bool;
    fn build_subset_extraction(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>, before: OpId) -> Option<ValueId>;
    fn subset_extraction_values(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Vec<ValueId>;
    fn verify_analysis(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Result<(), BufferizeError>;
    fn resolve_conflicts(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), BufferizeError>;
}

impl<T: for<'a> Bufferize<'a>> Handler for Typed<T> {
    fn reads(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.ssa().op(op).get::<T>().is_none_or(|t| t.reads(a, op, i))
    }

    fn writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.ssa().op(op).get::<T>().is_none_or(|t| t.writes(a, op, i))
    }

    fn aliases(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias> {
        let ctx = a.ssa().ctx();
        match a.ssa().op(op).get::<T>() {
            Some(t) => t.aliases(a, op, i),
            None => a.unknown_aliases(ctx, op),
        }
    }

    fn buffer_type(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let ctx = a.ssa().ctx();
        match a.ssa().op(op).get::<T>() {
            Some(t) => t.buffer_type(ctx, a, op, v, stack),
            None => a.default_buffer_type(ctx, op, v, stack),
        }
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), BufferizeError> {
        let Some(t) = b.ssa().op(op).get::<T>() else { return Err(BufferizeError::from("op 结构体与登记的类型不符")) };
        t.bufferize(op, b)
    }

    fn tensor_semantics(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> bool {
        let ctx = a.ssa().ctx();
        match a.ssa().op(op).get::<T>() {
            Some(t) => t.tensor_semantics(ctx, a, op),
            None => a.default_tensor_semantics(ctx, op),
        }
    }

    fn writable(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.writable(a, op, v))
    }

    fn must_in_place(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        a.ssa().op(op).get::<T>().is_some_and(|t| t.must_in_place(ctx, a, op, i))
    }

    fn not_conflicting(&self, a: &BufferAnalysis<'_, '_>, op: OpId, read: (OpId, usize), write: (OpId, usize)) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.not_conflicting(a, op, read, write))
    }

    fn elementwise(&self, a: &BufferAnalysis<'_, '_>, op: OpId, operands: &[usize]) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.elementwise(a, op, operands))
    }

    fn allocation(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.allocation(a, op, v))
    }

    fn repetitive(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.repetitive(a, op, i))
    }

    fn parallel(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.parallel(a, op, i))
    }

    fn result_writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool {
        let ctx = a.ssa().ctx();
        a.ssa().op(op).get::<T>().is_none_or(|t| t.result_writes(ctx, a, op, v))
    }

    fn aliasing_operands(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let ctx = a.ssa().ctx();
        match a.ssa().op(op).get::<T>() {
            Some(t) => t.aliasing_operands(ctx, a, op, v),
            None => a.default_aliasing_operands(ctx, op, v),
        }
    }

    fn subset_insertion(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<(usize, usize)> {
        a.ssa().op(op).get::<T>()?.subset_insertion()
    }

    fn subset_extraction(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<usize> {
        a.ssa().op(op).get::<T>()?.subset_extraction()
    }

    fn subset(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<Slice> {
        let ctx = a.ssa().ctx();
        a.ssa().op(op).get::<T>()?.subset(ctx)
    }

    fn whole_destination(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> bool {
        a.ssa().op(op).get::<T>().is_some_and(|t| t.whole_destination())
    }

    fn build_subset_extraction(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>, before: OpId) -> Option<ValueId> {
        b.ssa().op(op).get::<T>()?.build_subset_extraction(op, b, before)
    }

    fn subset_extraction_values(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Vec<ValueId> {
        a.ssa().op(op).get::<T>().map(|t| t.subset_extraction_values()).unwrap_or_default()
    }

    fn verify_analysis(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Result<(), BufferizeError> {
        a.ssa().op(op).get::<T>().map_or(Ok(()), |t| t.verify_analysis(a, op))
    }

    fn resolve_conflicts(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let Some(t) = b.ssa().op(op).get::<T>() else { return Ok(()) };
        t.resolve_conflicts(ctx, op, b)
    }
}

/// 可缓冲化的 op
#[derive(Clone, Copy)]
pub struct Bufferizes<'b>(&'b Behaviors);

impl<'b> Bufferizes<'b> {
    /// `op` 的实现；没登记为 `None`
    pub(crate) fn handler(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn Handler> {
        self.0.row(ssa, op)?.bufferize.as_deref()
    }
}

impl Behaviors {
    /// 各 op 怎样缓冲化
    pub fn bufferize(&self) -> Bufferizes<'_> {
        Bufferizes(self)
    }
}

impl<T: for<'a> Bufferize<'a> + 'static> OpRow<'_, T> {
    /// 登记"可缓冲化"
    pub fn bufferize(self) -> Self {
        self.set(|r| r.bufferize = Some(Box::new(Typed::<T>::new())))
    }
}

/// 登记上游方言的实现
pub(super) fn register(b: &mut Behaviors) {
    b.op::<dialects::arith::Constant>().bufferize();
    b.op::<dialects::arith::IndexCast>().bufferize();
    b.op::<dialects::arith::Select>().bufferize();
    b.op::<dialects::func::FuncOp>().bufferize();
    b.op::<dialects::func::Call>().bufferize();
    b.op::<dialects::func::Return>().bufferize();
    b.op::<dialects::cf::Br>().bufferize();
    b.op::<dialects::cf::CondBr>().bufferize();
    b.op::<dialects::ml_program::GlobalOp>().bufferize();
    b.op::<dialects::ml_program::GlobalLoadOp>().bufferize();
    b.op::<dialects::ml_program::GlobalStoreOp>().bufferize();
    b.op::<dialects::bufferization::AllocTensorOp>().bufferize();
    b.op::<dialects::bufferization::ToBufferOp>().bufferize();
    b.op::<dialects::bufferization::ToTensorOp>().bufferize();
    b.op::<dialects::bufferization::MaterializeInDestinationOp>().bufferize();
    b.op::<dialects::tensor::DimOp>().bufferize();
    b.op::<dialects::tensor::RankOp>().bufferize();
    b.op::<dialects::tensor::EmptyOp>().bufferize();
    b.op::<dialects::tensor::ExtractOp>().bufferize();
    b.op::<dialects::tensor::FromElementsOp>().bufferize();
    b.op::<dialects::tensor::InsertOp>().bufferize();
    b.op::<dialects::tensor::ConcatOp>().bufferize();
    b.op::<dialects::tensor::CastOp>().bufferize();
    b.op::<dialects::tensor::CollapseShapeOp>().bufferize();
    b.op::<dialects::tensor::ExpandShapeOp>().bufferize();
    b.op::<dialects::tensor::ExtractSliceOp>().bufferize();
    b.op::<dialects::tensor::InsertSliceOp>().bufferize();
    b.op::<dialects::tensor::ParallelInsertSliceOp>().bufferize();
    b.op::<dialects::tensor::GenerateOp>().bufferize();
    b.op::<dialects::tensor::SplatOp>().bufferize();
    b.op::<dialects::tensor::PadOp>().bufferize();
    b.op::<dialects::tensor::ReshapeOp>().bufferize();
    b.op::<dialects::scf::For>().bufferize();
    b.op::<dialects::scf::If>().bufferize();
    b.op::<dialects::scf::YieldOp>().bufferize();
    b.op::<dialects::scf::ForallOp>().bufferize();
    b.op::<dialects::scf::InParallelOp>().bufferize();
    b.op::<dialects::scf::While>().bufferize();
    b.op::<dialects::scf::ConditionOp>().bufferize();
    b.op::<dialects::scf::ExecuteRegion>().bufferize();
    b.op::<dialects::scf::IndexSwitch>().bufferize();
    b.op::<dialects::linalg::Generic>().bufferize();
    b.op::<dialects::linalg::SoftmaxOp>().bufferize();
    b.op::<dialects::linalg::PackOp>().bufferize();
    b.op::<dialects::linalg::UnPackOp>().bufferize();
    b.op::<dialects::linalg::Reduce>().bufferize();
    b.op::<dialects::linalg::Abs>().structured();
    b.op::<dialects::linalg::Add>().structured();
    b.op::<dialects::linalg::BatchMatmul>().structured();
    b.op::<dialects::linalg::BatchMatvec>().structured();
    b.op::<dialects::linalg::BatchMmt4D>().structured();
    b.op::<dialects::linalg::BatchReduceMatmul>().structured();
    b.op::<dialects::linalg::BatchVecmat>().structured();
    b.op::<dialects::linalg::Ceil>().structured();
    b.op::<dialects::linalg::Contract>().structured();
    b.op::<dialects::linalg::Conv1d>().structured();
    b.op::<dialects::linalg::Conv1dNcwFcw>().structured();
    b.op::<dialects::linalg::Conv1dNwcWcf>().structured();
    b.op::<dialects::linalg::Conv2d>().structured();
    b.op::<dialects::linalg::Conv2dNchwFchw>().structured();
    b.op::<dialects::linalg::Conv2dNchwFchwQ>().structured();
    b.op::<dialects::linalg::Conv2dNgchwFgchw>().structured();
    b.op::<dialects::linalg::Conv2dNgchwGfchw>().structured();
    b.op::<dialects::linalg::Conv2dNgchwGfchwQ>().structured();
    b.op::<dialects::linalg::Conv2dNhwcFhwc>().structured();
    b.op::<dialects::linalg::Conv2dNhwcFhwcQ>().structured();
    b.op::<dialects::linalg::Conv2dNhwcHwcf>().structured();
    b.op::<dialects::linalg::Conv2dNhwcHwcfQ>().structured();
    b.op::<dialects::linalg::Conv2dNhwgcGfhwc>().structured();
    b.op::<dialects::linalg::Conv2dNhwgcGfhwcQ>().structured();
    b.op::<dialects::linalg::Conv3d>().structured();
    b.op::<dialects::linalg::Conv3dNcdhwFcdhw>().structured();
    b.op::<dialects::linalg::Conv3dNdhwcDhwcf>().structured();
    b.op::<dialects::linalg::Conv3dNdhwcDhwcfQ>().structured();
    b.op::<dialects::linalg::Copy>().structured_copy();
    b.op::<dialects::linalg::DepthwiseConv1dNcwCw>().structured();
    b.op::<dialects::linalg::DepthwiseConv1dNwcWc>().structured();
    b.op::<dialects::linalg::DepthwiseConv1dNwcWcm>().structured();
    b.op::<dialects::linalg::DepthwiseConv2dNchwChw>().structured();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwc>().structured();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwcQ>().structured();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwcm>().structured();
    b.op::<dialects::linalg::DepthwiseConv2dNhwcHwcmQ>().structured();
    b.op::<dialects::linalg::DepthwiseConv3dNcdhwCdhw>().structured();
    b.op::<dialects::linalg::DepthwiseConv3dNdhwcDhwc>().structured();
    b.op::<dialects::linalg::DepthwiseConv3dNdhwcDhwcm>().structured();
    b.op::<dialects::linalg::Broadcast>().structured();
    b.op::<dialects::linalg::Div>().structured();
    b.op::<dialects::linalg::Elementwise>().structured();
    b.op::<dialects::linalg::DivUnsigned>().structured();
    b.op::<dialects::linalg::Dot>().structured();
    b.op::<dialects::linalg::Erf>().structured();
    b.op::<dialects::linalg::Exp>().structured();
    b.op::<dialects::linalg::Fill>().structured();
    b.op::<dialects::linalg::Floor>().structured();
    b.op::<dialects::linalg::Log>().structured();
    b.op::<dialects::linalg::Map>().structured();
    b.op::<dialects::linalg::Matmul>().structured();
    b.op::<dialects::linalg::Matvec>().structured();
    b.op::<dialects::linalg::Max>().structured();
    b.op::<dialects::linalg::Min>().structured();
    b.op::<dialects::linalg::Mmt4D>().structured();
    b.op::<dialects::linalg::Mul>().structured();
    b.op::<dialects::linalg::Negf>().structured();
    b.op::<dialects::linalg::PoolingNchwMax>().structured();
    b.op::<dialects::linalg::PoolingNchwSum>().structured();
    b.op::<dialects::linalg::PoolingNcwMax>().structured();
    b.op::<dialects::linalg::PoolingNcwSum>().structured();
    b.op::<dialects::linalg::PoolingNdhwcMax>().structured();
    b.op::<dialects::linalg::PoolingNdhwcMin>().structured();
    b.op::<dialects::linalg::PoolingNdhwcSum>().structured();
    b.op::<dialects::linalg::PoolingNhwcMax>().structured();
    b.op::<dialects::linalg::PoolingNhwcMaxUnsigned>().structured();
    b.op::<dialects::linalg::PoolingNhwcMin>().structured();
    b.op::<dialects::linalg::PoolingNhwcMinUnsigned>().structured();
    b.op::<dialects::linalg::PoolingNhwcSum>().structured();
    b.op::<dialects::linalg::PoolingNwcMax>().structured();
    b.op::<dialects::linalg::PoolingNwcMaxUnsigned>().structured();
    b.op::<dialects::linalg::PoolingNwcMin>().structured();
    b.op::<dialects::linalg::PoolingNwcMinUnsigned>().structured();
    b.op::<dialects::linalg::PoolingNwcSum>().structured();
    b.op::<dialects::linalg::Powf>().structured();
    b.op::<dialects::linalg::QuantizedBatchMatmul>().structured();
    b.op::<dialects::linalg::QuantizedMatmul>().structured();
    b.op::<dialects::linalg::Reciprocal>().structured();
    b.op::<dialects::linalg::Round>().structured();
    b.op::<dialects::linalg::Rsqrt>().structured();
    b.op::<dialects::linalg::Select>().structured();
    b.op::<dialects::linalg::Sqrt>().structured();
    b.op::<dialects::linalg::Square>().structured();
    b.op::<dialects::linalg::Sub>().structured();
    b.op::<dialects::linalg::Tanh>().structured();
    b.op::<dialects::linalg::Transpose>().structured();
    b.op::<dialects::linalg::Vecmat>().structured();
    b.op::<dialects::vector::TransferReadOp>().bufferize();
    b.op::<dialects::vector::TransferWriteOp>().bufferize();
    b.op::<dialects::vector::MaskOp>().bufferize();
    b.op::<dialects::vector::YieldOp>().bufferize();
    b.op::<dialects::vector::GatherOp>().bufferize();
    b.op::<dialects::vector::ScatterOp>().bufferize();
}
