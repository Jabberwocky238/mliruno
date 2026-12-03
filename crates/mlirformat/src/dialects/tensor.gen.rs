#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::{mlir, Attribute, BlockId, RegionId, Str, Type, ValueId, __Vec as Vec};

#[mlir::op("tensor.bitcast", format = "$source attr-dict `:` type($source) `to` type($dest)", results(dest))]
pub struct BitcastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

#[mlir::op("tensor.cast", format = "$source attr-dict `:` type($source) `to` type($dest)", results(dest))]
pub struct CastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

#[mlir::op("tensor.collapse_shape", format = "$src $reassociation attr-dict `:` type($src) `into` type($result)", results(result))]
pub struct CollapseShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    pub reassociation: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.concat", format = "`dim` `(` $dim `)` $inputs attr-dict `:` functional-type($inputs, $result)", results(result))]
pub struct ConcatOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dim: Attribute<'a>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.dim", format = "attr-dict $source `,` $index `:` type($source)", results(result))]
pub struct DimOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[mlir::op("tensor.empty", format = "`(`$dynamicSizes`)` attr-dict `:` type($result)", results(result))]
pub struct EmptyOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.expand_shape", format = "$src $reassociation `output_shape` custom<DynamicIndexList>($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)", results(result))]
pub struct ExpandShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(output_shape_ty)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_output_shape: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub output_shape_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.extract", format = "$tensor `[` $indices `]` attr-dict `:` type($tensor)", results(result))]
pub struct ExtractOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = tensor_ty)]
    pub result: Type<'a>,
}

#[mlir::op("tensor.extract_slice", format = "$source `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `to` type($result)", results(result))]
pub struct ExtractSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.from_elements", format = "$elements attr-dict `:` type($result)", results(result))]
pub struct FromElementsOp<'a> {
    #[slot(elements_ty)]
    pub elements: Vec<ValueId>,
    #[dtype(el = result)]
    pub elements_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.gather", format = "$source `[` $indices `]` `gather_dims` `(` $gather_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $indices, $result)", results(result))]
pub struct GatherOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub gather_dims: Attribute<'a>,
    pub unique: bool,
    pub source_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.generate", format = "$dynamicExtents $body attr-dict `:` type($result)", results(result))]
pub struct GenerateOp<'a> {
    #[slot(dynamic_extents_ty, name = "dynamicExtents")]
    pub dynamic_extents: Vec<ValueId>,
    pub body: RegionId,
    #[dtype(is = index)]
    pub dynamic_extents_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.insert", format = "$scalar `into` $dest `[` $indices `]` attr-dict `:` type($dest)", results(result))]
pub struct InsertOp<'a> {
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[dtype(el = result)]
    pub scalar_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.insert_slice", format = "$source `into` $dest `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)", results(result))]
pub struct InsertSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.pad", format = "$source (`nofold` $nofold^)? `low` `` custom<DynamicIndexList>($low, $static_low) `high` `` custom<DynamicIndexList>($high, $static_high) $region attr-dict `:` type($source) `to` type($result)", results(result))]
pub struct PadOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(low_ty)]
    pub low: Vec<ValueId>,
    #[slot(high_ty)]
    pub high: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_low: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_high: Attribute<'a>,
    pub nofold: bool,
    pub region: RegionId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub low_ty: Type<'a>,
    #[dtype(is = index)]
    pub high_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.parallel_insert_slice", format = "$source `into` $dest `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)")]
pub struct ParallelInsertSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
}

#[mlir::op("tensor.rank", format = "$tensor attr-dict `:` type($tensor)", results(result))]
pub struct RankOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[mlir::op("tensor.reshape", format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)", results(result))]
pub struct ReshapeOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub source_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.scatter", format = "$source `into` $dest `[` $indices `]` `scatter_dims` `(` $scatter_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $dest $indices, $result)", results(result))]
pub struct ScatterOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub scatter_dims: Attribute<'a>,
    pub unique: bool,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op("tensor.splat", format = "$input (`[` $dynamicSizes^ `]`)? attr-dict `:` type($aggregate)", results(aggregate))]
pub struct SplatOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(el = aggregate)]
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub aggregate: Type<'a>,
}

#[mlir::op("tensor.yield", format = "$value attr-dict `:` type($value)")]
pub struct YieldOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}

#[mlir::dialect(
    "tensor",
    ops = [BitcastOp, CastOp, CollapseShapeOp, ConcatOp, DimOp, EmptyOp, ExpandShapeOp, ExtractOp, ExtractSliceOp, FromElementsOp, GatherOp, GenerateOp, InsertOp, InsertSliceOp, PadOp, ParallelInsertSliceOp, RankOp, ReshapeOp, ScatterOp, SplatOp, YieldOp],
    dependents = ["affine", "arith", "complex"],
    materializer,
    canonicalizer
)]
pub struct TensorDialect;
