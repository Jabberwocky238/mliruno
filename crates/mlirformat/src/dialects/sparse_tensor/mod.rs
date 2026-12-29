//! sparse_tensor 方言：编码属性 `#sparse_tensor.encoding`（[`SparseEncoding`]，别名 `sparse`）与各 op（`#[mlir::op]` 生成）。
//! 迭代空间相关的 op（`iterate`、`coiterate`、`extract_iteration_space` 等）尚未搬入。

#[allow(unused_imports)]
use mlircontext::{BlockId, Context, RegionId, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::DimSlice;
mod types;
pub use types::{IterSpaceType, IteratorType, StorageSpecifierType};

#[mlir::dialect(
    "sparse_tensor",
    aliases = [("#sparse_tensor.encoding<", "sparse")],
    types(
        IterSpaceType,
        IteratorType,
        StorageSpecifierType
    ),
    attrs(
        DimSlice,
        SparseEncoding
    )
)]
pub struct SparseTensorDialect;

impl SparseTensorDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(SparseTensor)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<NewOp>();
        d.register_op::<AssembleOp>();
        d.register_op::<DisassembleOp>();
        d.register_op::<ConvertOp>();
        d.register_op::<ReinterpretMapOp>();
        d.register_op::<ToPositionsOp>();
        d.register_op::<ToCoordinatesOp>();
        d.register_op::<ToCoordinatesBufferOp>();
        d.register_op::<ToValuesOp>();
        d.register_op::<NumberOfEntriesOp>();
        d.register_op::<ConcatenateOp>();
        d.register_op::<ToSliceOffsetOp>();
        d.register_op::<ToSliceStrideOp>();
        d.register_op::<LvlOp>();
        d.register_op::<PushBackOp>();
        d.register_op::<ExpandOp>();
        d.register_op::<CompressOp>();
        d.register_op::<LoadOp>();
        d.register_op::<OutOp>();
        d.register_op::<ReorderCOOOp>();
        d.register_op::<SortOp>();
        d.register_op::<YieldOp>();
        d.register_op::<PrintOp>();
        d.register_op::<CrdTranslateOp>();
        d.register_op::<GetStorageSpecifierOp>();
        d.register_op::<SetStorageSpecifierOp>();
        d.register_op::<StorageSpecifierInitOp>();
        d.register_op::<ReduceOp>();
        d.register_op::<SelectOp>();
        d.register_op::<UnaryOp>();
        d.register_op::<BinaryOp>();
        d.register_op::<ForeachOp>();
        d
    }
}

/// 排序算法（`sparse_tensor.sort` / `reorder_coo` 的 `algorithm`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum SortKind {
    hybrid_quick_sort,
    insertion_sort_stable,
    quick_sort,
    heap_sort,
}

/// 存储描述符的字段（`storage_specifier.get` / `set`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum StorageSpecifierKind {
    lvl_sz,
    pos_mem_sz,
    crd_mem_sz,
    val_mem_sz,
    dim_offset,
    dim_stride,
}

/// 坐标换算方向（`crd_translate`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum CrdTransDirection {
    dim_to_lvl,
    lvl_to_dim,
}

mod encoding;
mod new;
mod assemble;
mod disassemble;
mod convert;
mod reinterpret_map;
mod positions;
mod coordinates;
mod coordinates_buffer;
mod values;
mod number_of_entries;
mod concatenate;
mod slice_offset;
mod slice_stride;
mod lvl;
mod push_back;
mod expand;
mod compress;
mod load;
mod out;
mod reorder_coo;
mod sort;
mod yield_;
mod print;
mod crd_translate;
mod storage_specifier_get;
mod storage_specifier_set;
mod storage_specifier_init;
mod reduce;
mod select;
mod unary;
mod binary;
mod foreach;

pub use encoding::{FieldKind, LevelFormat, LevelType, SparseEncoding};
pub use new::NewOp;
pub use assemble::AssembleOp;
pub use disassemble::DisassembleOp;
pub use convert::ConvertOp;
pub use reinterpret_map::ReinterpretMapOp;
pub use positions::ToPositionsOp;
pub use coordinates::ToCoordinatesOp;
pub use coordinates_buffer::ToCoordinatesBufferOp;
pub use values::ToValuesOp;
pub use number_of_entries::NumberOfEntriesOp;
pub use concatenate::ConcatenateOp;
pub use slice_offset::ToSliceOffsetOp;
pub use slice_stride::ToSliceStrideOp;
pub use lvl::LvlOp;
pub use push_back::PushBackOp;
pub use expand::ExpandOp;
pub use compress::CompressOp;
pub use load::LoadOp;
pub use out::OutOp;
pub use reorder_coo::ReorderCOOOp;
pub use sort::SortOp;
pub use yield_::YieldOp;
pub use print::PrintOp;
pub use crd_translate::CrdTranslateOp;
pub use storage_specifier_get::GetStorageSpecifierOp;
pub use storage_specifier_set::SetStorageSpecifierOp;
pub use storage_specifier_init::StorageSpecifierInitOp;
pub use reduce::ReduceOp;
pub use select::SelectOp;
pub use unary::UnaryOp;
pub use binary::BinaryOp;
pub use foreach::ForeachOp;

use crate::traits::{AnySparseTensorSlice, Assemble, Compress, Concatenate, Convert, CrdTranslate, Disassemble, ReinterpretMap, ReorderCoo, SliceDim, SparseTensorStorageSpecifier, SpecifierAccess, Strided1DMemRefOf, StridedMemRefRankOf, ToCoordinates, ToCoordinatesBuffer, ToPositions, ToValues};
use crate::verifys::{Binary, Foreach, Lvl, PushBack, Reduce, Select, Sort, Unary};
#[allow(unused_imports)]
#[cfg(test)]
mod test_verify;
