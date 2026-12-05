//! The `sparse_tensor` dialect, as upstream's `SparseTensorOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Str;
use crate::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::Sep;
use crate::RegionId;
use crate::ValueId;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;

mod _syntax;
pub use _syntax::*;
mod assemble;
pub use assemble::*;
mod binary;
pub use binary::*;
mod coiterate;
pub use coiterate::*;
mod compress;
pub use compress::*;
mod concatenate;
pub use concatenate::*;
mod convert;
pub use convert::*;
mod coordinates;
pub use coordinates::*;
mod coordinates_buffer;
pub use coordinates_buffer::*;
mod crd_translate;
pub use crd_translate::*;
mod disassemble;
pub use disassemble::*;
mod expand;
pub use expand::*;
mod extract_iteration_space;
pub use extract_iteration_space::*;
mod extract_value;
pub use extract_value::*;
mod foreach;
pub use foreach::*;
mod has_runtime_library;
pub use has_runtime_library::*;
mod iterate;
pub use iterate::*;
mod load;
pub use load::*;
mod lvl;
pub use lvl::*;
mod new;
pub use new::*;
mod number_of_entries;
pub use number_of_entries::*;
mod out;
pub use out::*;
mod positions;
pub use positions::*;
mod print;
pub use print::*;
mod push_back;
pub use push_back::*;
mod reduce;
pub use reduce::*;
mod reinterpret_map;
pub use reinterpret_map::*;
mod reorder_coo;
pub use reorder_coo::*;
mod select;
pub use select::*;
mod slice_offset;
pub use slice_offset::*;
mod slice_stride;
pub use slice_stride::*;
mod sort;
pub use sort::*;
mod storage_specifier_get;
pub use storage_specifier_get::*;
mod storage_specifier_init;
pub use storage_specifier_init::*;
mod storage_specifier_set;
pub use storage_specifier_set::*;
mod unary;
pub use unary::*;
mod values;
pub use values::*;
mod r#yield;
pub use r#yield::*;

/// The `sparse_tensor` dialect.
#[mlir::dialect(
    "sparse_tensor",
    ops = [
        ExtractIterSpaceOp<'a>,
        ExtractValOp<'a>,
        crate::dialects::sparse_tensor::IterateOp<'a>,
        AssembleOp<'a>,
        BinaryOp<'a>,
        crate::dialects::sparse_tensor::CoIterateOp<'a>,
        CompressOp<'a>,
        ConcatenateOp<'a>,
        ConvertOp<'a>,
        CrdTranslateOp<'a>,
        DisassembleOp<'a>,
        ExpandOp<'a>,
        ForeachOp<'a>,
        GetStorageSpecifierOp<'a>,
        HasRuntimeLibraryOp<'a>,
        LoadOp<'a>,
        LvlOp<'a>,
        NewOp<'a>,
        NumberOfEntriesOp<'a>,
        OutOp<'a>,
        PrintOp<'a>,
        PushBackOp<'a>,
        ReduceOp<'a>,
        ReinterpretMapOp<'a>,
        ReorderCOOOp<'a>,
        SelectOp<'a>,
        SetStorageSpecifierOp<'a>,
        SortOp<'a>,
        StorageSpecifierInitOp<'a>,
        ToCoordinatesBufferOp<'a>,
        ToCoordinatesOp<'a>,
        ToPositionsOp<'a>,
        ToSliceOffsetOp<'a>,
        ToSliceStrideOp<'a>,
        ToValuesOp<'a>,
        UnaryOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            LvlOp
        )
    ]
)]
pub enum SparseTensorDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sparse_tensor_combined_0 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>

func.func @sparse_iterate(%sp : tensor<4x8xf32, #COO>, %i : index, %j : index) -> index {
  %l1 = sparse_tensor.extract_iteration_space %sp lvls = 0 : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  %r1 = sparse_tensor.iterate %it1 in %l1 at (%crd) iter_args(%outer = %i): !sparse_tensor.iter_space<#COO, lvls = 0 to 1> -> index {
    sparse_tensor.yield %outer : index
  }
  return %r1 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_iterate(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index) -> index {
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = sparse_tensor.iterate %arg5 in %0 at(%arg4) iter_args(%arg3 = %arg1) : !sparse_tensor.iter_space<#sparse, lvls = 0>  -> index {
      sparse_tensor.yield %arg3 : index
    }
    return %1 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, index, index) -> index, sym_name = "sparse_iterate"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = "sparse_tensor.iterate"(%0, %arg1) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: !sparse_tensor.iterator<#sparse, lvls = 0>):
      "sparse_tensor.yield"(%arg3) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_combined_1 {
            input: r#"#BSR = #sparse_tensor.encoding<{
   map = ( i, j ) ->
      ( i floordiv 2 : dense,
        j floordiv 2 : compressed,
        i mod 2      : dense,
        j mod 2      : dense
      )
}>

func.func @sparse_foreach_reinterpret_map(%6 : tensor<2x4xf64, #BSR>) -> tensor<2x4xf64, #BSR> {
  %7 = bufferization.alloc_tensor() : tensor<2x4xf64, #BSR>
  %8 = sparse_tensor.foreach in %6 init(%7) : tensor<2x4xf64, #BSR>, tensor<2x4xf64, #BSR> -> tensor<2x4xf64, #BSR> do {
    ^bb0(%arg0: index, %arg1: index, %arg2: f64, %arg3: tensor<2x4xf64, #BSR>):
      %inserted = tensor.insert %arg2 into %arg3[%arg0, %arg1] : tensor<2x4xf64, #BSR>
      sparse_tensor.yield %inserted : tensor<2x4xf64, #BSR>
  }
  %9 = sparse_tensor.load %8 hasInserts : tensor<2x4xf64, #BSR>
  return %9 : tensor<2x4xf64, #BSR>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
module {
  func.func @sparse_foreach_reinterpret_map(%arg0: tensor<2x4xf64, #sparse>) -> tensor<2x4xf64, #sparse> {
    %0 = bufferization.alloc_tensor() : tensor<2x4xf64, #sparse>
    %1 = sparse_tensor.foreach in %arg0 init(%0) : tensor<2x4xf64, #sparse>, tensor<2x4xf64, #sparse> -> tensor<2x4xf64, #sparse> do {
    ^bb0(%arg1: index, %arg2: index, %arg3: f64, %arg4: tensor<2x4xf64, #sparse>):
      %inserted = tensor.insert %arg3 into %arg4[%arg1, %arg2] : tensor<2x4xf64, #sparse>
      sparse_tensor.yield %inserted : tensor<2x4xf64, #sparse>
    }
    %2 = sparse_tensor.load %1 hasInserts : tensor<2x4xf64, #sparse>
    return %2 : tensor<2x4xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>) -> tensor<2x4xf64, #sparse>, sym_name = "sparse_foreach_reinterpret_map"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>):
    %0 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<2x4xf64, #sparse>
    %1 = "sparse_tensor.foreach"(%arg0, %0) ({
    ^bb0(%arg1: index, %arg2: index, %arg3: f64, %arg4: tensor<2x4xf64, #sparse>):
      %3 = "tensor.insert"(%arg3, %arg4, %arg1, %arg2) : (f64, tensor<2x4xf64, #sparse>, index, index) -> tensor<2x4xf64, #sparse>
      "sparse_tensor.yield"(%3) : (tensor<2x4xf64, #sparse>) -> ()
    }) : (tensor<2x4xf64, #sparse>, tensor<2x4xf64, #sparse>) -> tensor<2x4xf64, #sparse>
    %2 = "sparse_tensor.load"(%1) <{hasInserts}> : (tensor<2x4xf64, #sparse>) -> tensor<2x4xf64, #sparse>
    "func.return"(%2) : (tensor<2x4xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_combined_2 {
            input: r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>

func.func @sparse_metadata_init() -> !sparse_tensor.storage_specifier<#CSR> {
  %0 = sparse_tensor.storage_specifier.init : !sparse_tensor.storage_specifier<#CSR>
  return %0 : !sparse_tensor.storage_specifier<#CSR>
}

func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#CSR>) -> index {
  %0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 0
       : !sparse_tensor.storage_specifier<#CSR>
  return %0 : index
}

func.func @sparse_set_md(%arg0: !sparse_tensor.storage_specifier<#CSR>, %arg1: index)
          -> !sparse_tensor.storage_specifier<#CSR> {
  %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1
       : !sparse_tensor.storage_specifier<#CSR>
  return %0 : !sparse_tensor.storage_specifier<#CSR>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_metadata_init() -> !sparse_tensor.storage_specifier<#sparse> {
    %0 = sparse_tensor.storage_specifier.init : !sparse_tensor.storage_specifier<#sparse>
    return %0 : !sparse_tensor.storage_specifier<#sparse>
  }
  func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#sparse>) -> index {
    %0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 0 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : index
  }
  func.func @sparse_set_md(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index) -> !sparse_tensor.storage_specifier<#sparse> {
    %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : !sparse_tensor.storage_specifier<#sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_metadata_init"}> ({
    %2 = "sparse_tensor.storage_specifier.init"() : () -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%2) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> index, sym_name = "sparse_get_md"}> ({
  ^bb0(%arg2: !sparse_tensor.storage_specifier<#sparse>):
    %1 = "sparse_tensor.storage_specifier.get"(%arg2) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_set_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index):
    %0 = "sparse_tensor.storage_specifier.set"(%arg0, %arg1) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%0) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_nop_dense2dense_convert(%arg0: tensor<64xf32>) -> tensor<64xf32> {
  %0 = sparse_tensor.convert %arg0 : tensor<64xf32> to tensor<64xf32>
  return %0 : tensor<64xf32>
}

func.func @sparse_dce_convert(%arg0: tensor<64xf32>) {
  %0 = sparse_tensor.convert %arg0 : tensor<64xf32> to tensor<64xf32, #SparseVector>
  return
}

func.func @sparse_dce_getters(%arg0: tensor<64xf32, #SparseVector>) {
  %0 = sparse_tensor.positions %arg0 { level = 0 : index } : tensor<64xf32, #SparseVector> to memref<?xindex>
  %1 = sparse_tensor.coordinates %arg0 { level = 0 : index } : tensor<64xf32, #SparseVector> to memref<?xindex>
  %2 = sparse_tensor.values %arg0 : tensor<64xf32, #SparseVector> to memref<?xf32>
  return
}

func.func @sparse_concat_dce(%arg0: tensor<2xf64, #SparseVector>,
                             %arg1: tensor<3xf64, #SparseVector>,
                             %arg2: tensor<4xf64, #SparseVector>) {
  %0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
       : tensor<2xf64, #SparseVector>,
         tensor<3xf64, #SparseVector>,
         tensor<4xf64, #SparseVector> to tensor<9xf64, #SparseVector>
  return
}

func.func @sparse_get_specifier_dce_fold(%arg0: !sparse_tensor.storage_specifier<#SparseVector>, %arg1: index, %arg2: index) -> index {
  %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1
       : !sparse_tensor.storage_specifier<#SparseVector>
  %1 = sparse_tensor.storage_specifier.set %0 pos_mem_sz at 0 with %arg2
       : !sparse_tensor.storage_specifier<#SparseVector>
  %2 = sparse_tensor.storage_specifier.get %1 lvl_sz at 0
       : !sparse_tensor.storage_specifier<#SparseVector>
  return %2 : index
}



#COO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)}>

func.func @sparse_reorder_coo(%arg0 : tensor<?x?xf32, #COO>) -> tensor<?x?xf32, #COO> {
  %ret = sparse_tensor.reorder_coo quick_sort %arg0 : tensor<?x?xf32, #COO> to tensor<?x?xf32, #COO>
  return %ret : tensor<?x?xf32, #COO>
}


#BSR = #sparse_tensor.encoding<{
  map = ( i, j ) ->
  ( i floordiv 2 : dense,
    j floordiv 3 : compressed,
    i mod 2      : dense,
    j mod 3      : dense
  )
}>

func.func @sparse_crd_translate(%arg0: index, %arg1: index) -> (index, index) {
  %l0, %l1, %l2, %l3 = sparse_tensor.crd_translate dim_to_lvl [%arg0, %arg1] as #BSR : index, index, index, index
  %d0, %d1 = sparse_tensor.crd_translate lvl_to_dim [%l0, %l1, %l2, %l3] as #BSR : index, index
  return  %d0, %d1 : index, index
}

func.func @sparse_lvl_0(%t : tensor<10x?xi32, #BSR>) -> index {
  %lvl = arith.constant 0 : index
  %l0 = sparse_tensor.lvl %t, %lvl : tensor<10x?xi32, #BSR>
  return  %l0 : index
}

func.func @sparse_lvl_3(%t : tensor<?x?xi32, #BSR>) -> index {
  %lvl = arith.constant 3 : index
  %l0 = sparse_tensor.lvl %t, %lvl : tensor<?x?xi32, #BSR>
  return  %l0 : index
}

#DSDD = #sparse_tensor.encoding<{
  map = (i, j, k, l) -> (i: dense, j: compressed, k: dense, l: dense)
}>


func.func @sparse_reinterpret_map(%t0 : tensor<6x12xi32, #BSR>) -> tensor<6x12xi32, #BSR> {
  %t1 = sparse_tensor.reinterpret_map %t0 : tensor<6x12xi32, #BSR>
                                         to tensor<3x4x2x3xi32, #DSDD>
  %t2 = sparse_tensor.reinterpret_map %t1 : tensor<3x4x2x3xi32, #DSDD>
                                         to tensor<6x12xi32, #BSR>
  return %t2 : tensor<6x12xi32, #BSR>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
#sparse3 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
#sparse4 = #sparse_tensor.encoding<{ map = (d0, d1, d2, d3) -> (d0 : dense, d1 : compressed, d2 : dense, d3 : dense) }>
module {
  func.func @sparse_nop_dense2dense_convert(%arg0: tensor<64xf32>) -> tensor<64xf32> {
    %0 = sparse_tensor.convert %arg0 : tensor<64xf32> to tensor<64xf32>
    return %0 : tensor<64xf32>
  }
  func.func @sparse_dce_convert(%arg0: tensor<64xf32>) {
    %0 = sparse_tensor.convert %arg0 : tensor<64xf32> to tensor<64xf32, #sparse>
    return
  }
  func.func @sparse_dce_getters(%arg0: tensor<64xf32, #sparse>) {
    %0 = sparse_tensor.positions %arg0 {level = 0 : index} : tensor<64xf32, #sparse> to memref<?xindex>
    %1 = sparse_tensor.coordinates %arg0 {level = 0 : index} : tensor<64xf32, #sparse> to memref<?xindex>
    %2 = sparse_tensor.values %arg0 : tensor<64xf32, #sparse> to memref<?xf32>
    return
  }
  func.func @sparse_concat_dce(%arg0: tensor<2xf64, #sparse>, %arg1: tensor<3xf64, #sparse>, %arg2: tensor<4xf64, #sparse>) {
    %0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index} : tensor<2xf64, #sparse>, tensor<3xf64, #sparse>, tensor<4xf64, #sparse> to tensor<9xf64, #sparse>
    return
  }
  func.func @sparse_get_specifier_dce_fold(%arg0: !sparse_tensor.storage_specifier<#sparse1>, %arg1: index, %arg2: index) -> index {
    %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1 : !sparse_tensor.storage_specifier<#sparse1>
    %1 = sparse_tensor.storage_specifier.set %0 pos_mem_sz at 0 with %arg2 : !sparse_tensor.storage_specifier<#sparse1>
    %2 = sparse_tensor.storage_specifier.get %1 lvl_sz at 0 : !sparse_tensor.storage_specifier<#sparse1>
    return %2 : index
  }
  func.func @sparse_reorder_coo(%arg0: tensor<?x?xf32, #sparse2>) -> tensor<?x?xf32, #sparse2> {
    %0 = sparse_tensor.reorder_coo quick_sort %arg0 : tensor<?x?xf32, #sparse2> to tensor<?x?xf32, #sparse2>
    return %0 : tensor<?x?xf32, #sparse2>
  }
  func.func @sparse_crd_translate(%arg0: index, %arg1: index) -> (index, index) {
    %0:4 = sparse_tensor.crd_translate dim_to_lvl[%arg0, %arg1] as #sparse3 : index, index, index, index
    %1:2 = sparse_tensor.crd_translate lvl_to_dim[%0#0, %0#1, %0#2, %0#3] as #sparse3 : index, index
    return %1#0, %1#1 : index, index
  }
  func.func @sparse_lvl_0(%arg0: tensor<10x?xi32, #sparse3>) -> index {
    %c0 = arith.constant 0 : index
    %0 = sparse_tensor.lvl %arg0, %c0 : tensor<10x?xi32, #sparse3>
    return %0 : index
  }
  func.func @sparse_lvl_3(%arg0: tensor<?x?xi32, #sparse3>) -> index {
    %c3 = arith.constant 3 : index
    %0 = sparse_tensor.lvl %arg0, %c3 : tensor<?x?xi32, #sparse3>
    return %0 : index
  }
  func.func @sparse_reinterpret_map(%arg0: tensor<6x12xi32, #sparse3>) -> tensor<6x12xi32, #sparse3> {
    %0 = sparse_tensor.reinterpret_map %arg0 : tensor<6x12xi32, #sparse3> to tensor<3x4x2x3xi32, #sparse4>
    %1 = sparse_tensor.reinterpret_map %0 : tensor<3x4x2x3xi32, #sparse4> to tensor<6x12xi32, #sparse3>
    return %1 : tensor<6x12xi32, #sparse3>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
#sparse3 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
#sparse4 = #sparse_tensor.encoding<{ map = (d0, d1, d2, d3) -> (d0 : dense, d1 : compressed, d2 : dense, d3 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>) -> tensor<64xf32>, sym_name = "sparse_nop_dense2dense_convert"}> ({
  ^bb0(%arg14: tensor<64xf32>):
    %17 = "sparse_tensor.convert"(%arg14) : (tensor<64xf32>) -> tensor<64xf32>
    "func.return"(%17) : (tensor<64xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<64xf32>) -> (), sym_name = "sparse_dce_convert"}> ({
  ^bb0(%arg13: tensor<64xf32>):
    %16 = "sparse_tensor.convert"(%arg13) : (tensor<64xf32>) -> tensor<64xf32, #sparse>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<64xf32, #sparse>) -> (), sym_name = "sparse_dce_getters"}> ({
  ^bb0(%arg12: tensor<64xf32, #sparse>):
    %13 = "sparse_tensor.positions"(%arg12) <{level = 0 : index}> : (tensor<64xf32, #sparse>) -> memref<?xindex>
    %14 = "sparse_tensor.coordinates"(%arg12) <{level = 0 : index}> : (tensor<64xf32, #sparse>) -> memref<?xindex>
    %15 = "sparse_tensor.values"(%arg12) : (tensor<64xf32, #sparse>) -> memref<?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xf64, #sparse>, tensor<3xf64, #sparse>, tensor<4xf64, #sparse>) -> (), sym_name = "sparse_concat_dce"}> ({
  ^bb0(%arg9: tensor<2xf64, #sparse>, %arg10: tensor<3xf64, #sparse>, %arg11: tensor<4xf64, #sparse>):
    %12 = "sparse_tensor.concatenate"(%arg9, %arg10, %arg11) <{dimension = 0 : index}> : (tensor<2xf64, #sparse>, tensor<3xf64, #sparse>, tensor<4xf64, #sparse>) -> tensor<9xf64, #sparse>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse1>, index, index) -> index, sym_name = "sparse_get_specifier_dce_fold"}> ({
  ^bb0(%arg6: !sparse_tensor.storage_specifier<#sparse1>, %arg7: index, %arg8: index):
    %9 = "sparse_tensor.storage_specifier.set"(%arg6, %arg7) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse1>, index) -> !sparse_tensor.storage_specifier<#sparse1>
    %10 = "sparse_tensor.storage_specifier.set"(%9, %arg8) <{level = 0 : index, specifierKind = #sparse_tensor<kind pos_mem_sz>}> : (!sparse_tensor.storage_specifier<#sparse1>, index) -> !sparse_tensor.storage_specifier<#sparse1>
    %11 = "sparse_tensor.storage_specifier.get"(%10) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse1>) -> index
    "func.return"(%11) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32, #sparse2>) -> tensor<?x?xf32, #sparse2>, sym_name = "sparse_reorder_coo"}> ({
  ^bb0(%arg5: tensor<?x?xf32, #sparse2>):
    %8 = "sparse_tensor.reorder_coo"(%arg5) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm quick_sort>}> : (tensor<?x?xf32, #sparse2>) -> tensor<?x?xf32, #sparse2>
    "func.return"(%8) : (tensor<?x?xf32, #sparse2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (index, index), sym_name = "sparse_crd_translate"}> ({
  ^bb0(%arg3: index, %arg4: index):
    %6:4 = "sparse_tensor.crd_translate"(%arg3, %arg4) <{direction = #sparse_tensor<CrdTransDirection dim_to_lvl>, encoder = #sparse3}> : (index, index) -> (index, index, index, index)
    %7:2 = "sparse_tensor.crd_translate"(%6#0, %6#1, %6#2, %6#3) <{direction = #sparse_tensor<CrdTransDirection lvl_to_dim>, encoder = #sparse3}> : (index, index, index, index) -> (index, index)
    "func.return"(%7#0, %7#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<10x?xi32, #sparse3>) -> index, sym_name = "sparse_lvl_0"}> ({
  ^bb0(%arg2: tensor<10x?xi32, #sparse3>):
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "sparse_tensor.lvl"(%arg2, %4) : (tensor<10x?xi32, #sparse3>, index) -> index
    "func.return"(%5) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32, #sparse3>) -> index, sym_name = "sparse_lvl_3"}> ({
  ^bb0(%arg1: tensor<?x?xi32, #sparse3>):
    %2 = "arith.constant"() <{value = 3 : index}> : () -> index
    %3 = "sparse_tensor.lvl"(%arg1, %2) : (tensor<?x?xi32, #sparse3>, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<6x12xi32, #sparse3>) -> tensor<6x12xi32, #sparse3>, sym_name = "sparse_reinterpret_map"}> ({
  ^bb0(%arg0: tensor<6x12xi32, #sparse3>):
    %0 = "sparse_tensor.reinterpret_map"(%arg0) : (tensor<6x12xi32, #sparse3>) -> tensor<3x4x2x3xi32, #sparse4>
    %1 = "sparse_tensor.reinterpret_map"(%0) : (tensor<3x4x2x3xi32, #sparse4>) -> tensor<6x12xi32, #sparse3>
    "func.return"(%1) : (tensor<6x12xi32, #sparse3>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_1 {
            input: r#"#SV = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>

#SparseVector = #sparse_tensor.encoding<{
  map = (d0) -> (d0 : compressed),
  crdWidth = 64,
  posWidth = 32
}>

#Dense2D = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : dense),
  crdWidth = 64,
  posWidth = 32
}>

#Row = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed, d1 : dense),
  crdWidth = 64,
  posWidth = 32
}>

#CSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed),
  crdWidth = 64,
  posWidth = 32
}>

#UCSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed(nonordered))
}>

#CSC = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : dense, d0 : compressed)
}>

#BCSR = #sparse_tensor.encoding<{
  map = (d0, d1, d2, d3) -> (d0: batch, d1: batch, d2 : dense, d3 : compressed)
}>

#DCSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed, d1 : compressed),
  crdWidth = 64,
  posWidth = 32
}>

#Dense3D = #sparse_tensor.encoding<{
  map = (d0, d1, d2) -> (d2 : dense, d0 : dense, d1 : dense)
}>

#Coo = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)
}>

#SoACOO = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa))
}>

#CooPNo = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : compressed(nonunique), d0 : singleton(nonordered))
}>

#ccoo = #sparse_tensor.encoding<{
  map = (d0, d1, d2) -> (d0 : compressed, d1 : compressed(nonunique), d2 : singleton)
}>

func.func @sparse_nop(%arg0: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector> {
  return %arg0 : tensor<?xf64, #SparseVector>
}

func.func @sparse_nop_aos_coo(%arg0: tensor<?x?xf64, #Coo>) -> tensor<?x?xf64, #Coo> {
  return %arg0 : tensor<?x?xf64, #Coo>
}

func.func @sparse_nop_soa_coo(%arg0: tensor<?x?xf64, #SoACOO>) -> tensor<?x?xf64, #SoACOO> {
  return %arg0 : tensor<?x?xf64, #SoACOO>
}


func.func @sparse_nop_multi_ret(%arg0: tensor<?xf64, #SparseVector>,
                                %arg1: tensor<?xf64, #SparseVector>) ->
                                (tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>) {
  return %arg0, %arg1 : tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>
}

func.func @sparse_nop_call(%arg0: tensor<?xf64, #SparseVector>,
                           %arg1: tensor<?xf64, #SparseVector>) ->
                           (tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>) {
  %1, %2 = call @sparse_nop_multi_ret(%arg0, %arg1) :
                           (tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>) ->
                           (tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>)
  return %1, %2: tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>
}

func.func @sparse_nop_cast(%arg0: tensor<64xf32, #SparseVector>) -> tensor<?xf32, #SparseVector> {
  %0 = tensor.cast %arg0 : tensor<64xf32, #SparseVector> to tensor<?xf32, #SparseVector>
  return %0 : tensor<?xf32, #SparseVector>
}

func.func @sparse_nop_cast_3d(%arg0: tensor<10x20x30xf32, #Dense3D>) -> tensor<?x?x?xf32, #Dense3D> {
  %0 = tensor.cast %arg0 : tensor<10x20x30xf32, #Dense3D> to tensor<?x?x?xf32, #Dense3D>
  return %0 : tensor<?x?x?xf32, #Dense3D>
}

func.func @sparse_dense_2d(%arg0: tensor<?x?xf64, #Dense2D>) {
  return
}

func.func @sparse_row(%arg0: tensor<?x?xf64, #Row>) {
  return
}

func.func @sparse_csr(%arg0: tensor<?x?xf64, #CSR>) {
  return
}

func.func @sparse_bcsr_0(%arg0: tensor<?x2x?x?xf64, #BCSR>) {
  return
}

func.func @sparse_bcsr_1(%arg0: tensor<?x?x?x?xf64, #BCSR>) {
  return
}

func.func @sparse_bcsr_2(%arg0: tensor<18x6x4x2xf64, #BCSR>) {
  return
}

func.func @sparse_dcsr(%arg0: tensor<?x?xf64, #DCSR>) {
  return
}

//
// Querying for dimension 1 in the tensor type can immediately
// fold using the original static dimension sizes.
//
func.func @sparse_dense_3d(%arg0: tensor<10x20x30xf64, #Dense3D>) -> index {
  %c = arith.constant 1 : index
  %0 = tensor.dim %arg0, %c : tensor<10x20x30xf64, #Dense3D>
  return %0 : index
}

//
// Querying for dimension 1 in the tensor type needs to be permuted
// into querying for dimension 2 in the stored sparse tensor scheme,
// since the latter honors the dimToLvl mapping.
//
func.func @sparse_dense_3d_dyn(%arg0: tensor<?x?x?xf64, #Dense3D>) -> index {
  %c = arith.constant 1 : index
  %0 = tensor.dim %arg0, %c : tensor<?x?x?xf64, #Dense3D>
  return %0 : index
}

func.func @sparse_positions_dcsr(%arg0: tensor<?x?xf64, #DCSR>) -> memref<?xi32> {
  %0 = sparse_tensor.positions %arg0 { level = 1 : index } : tensor<?x?xf64, #DCSR> to memref<?xi32>
  return %0 : memref<?xi32>
}

func.func @sparse_indices_dcsr(%arg0: tensor<?x?xf64, #DCSR>) -> memref<?xi64> {
  %0 = sparse_tensor.coordinates %arg0 { level = 1 : index } : tensor<?x?xf64, #DCSR> to memref<?xi64>
  return %0 : memref<?xi64>
}

func.func @sparse_values_dcsr(%arg0: tensor<?x?xf64, #DCSR>) -> memref<?xf64> {
  %0 = sparse_tensor.values %arg0 : tensor<?x?xf64, #DCSR> to memref<?xf64>
  return %0 : memref<?xf64>
}

func.func @sparse_values_coo(%arg0: tensor<?x?x?xf64, #ccoo>) -> memref<?xf64> {
  %0 = sparse_tensor.values %arg0 : tensor<?x?x?xf64, #ccoo> to memref<?xf64>
  return %0 : memref<?xf64>
}

func.func @sparse_indices_coo(%arg0: tensor<?x?x?xf64, #ccoo>) -> memref<?xindex, strided<[?], offset: ?>> {
  %0 = sparse_tensor.coordinates  %arg0 { level = 1 : index } : tensor<?x?x?xf64, #ccoo> to memref<?xindex, strided<[?], offset: ?>>
  return %0 : memref<?xindex, strided<[?], offset: ?>>
}

func.func @sparse_indices_buffer_coo(%arg0: tensor<?x?x?xf64, #ccoo>) -> memref<?xindex> {
  %0 = sparse_tensor.coordinates_buffer  %arg0 : tensor<?x?x?xf64, #ccoo> to memref<?xindex>
  return %0 : memref<?xindex>
}

func.func @sparse_noe(%arg0: tensor<128xf64, #SparseVector>) -> index {
  %0 = sparse_tensor.number_of_entries %arg0 : tensor<128xf64, #SparseVector>
  return %0 : index
}

func.func @sparse_dealloc_csr(%arg0: tensor<?x?xf64, #CSR>) {
  bufferization.dealloc_tensor %arg0 : tensor<?x?xf64, #CSR>
  return
}

func.func @sparse_alloc_csc(%arg0: index) -> tensor<10x?xf64, #CSC> {
  %0 = tensor.empty(%arg0) : tensor<10x?xf64, #CSC>
  %1 = sparse_tensor.load %0 : tensor<10x?xf64, #CSC>
  return %1 : tensor<10x?xf64, #CSC>
}

func.func @sparse_alloc_3d() -> tensor<10x20x30xf64, #Dense3D> {
  %0 = tensor.empty() : tensor<10x20x30xf64, #Dense3D>
  %1 = sparse_tensor.load %0 : tensor<10x20x30xf64, #Dense3D>
  return %1 : tensor<10x20x30xf64, #Dense3D>
}

func.func @sparse_expansion1() -> memref<?xindex> {
  %0 = tensor.empty() : tensor<4x8xf64, #CSR>
  %values, %filled, %added, %count = sparse_tensor.expand %0
    : tensor<4x8xf64, #CSR> to memref<?xf64>, memref<?xi1>, memref<?xindex>
  return %added : memref<?xindex>
}

func.func @sparse_expansion2() -> memref<?xindex> {
  %0 = tensor.empty() : tensor<4x8xf64, #CSC>
  %values, %filled, %added, %count = sparse_tensor.expand %0
    : tensor<4x8xf64, #CSC> to memref<?xf64>, memref<?xi1>, memref<?xindex>
  return %added : memref<?xindex>
}

func.func @sparse_expansion3(%arg0: index, %arg1: index) -> memref<?xindex> {
  %0 = tensor.empty(%arg0, %arg1) : tensor<?x?xf64, #CSC>
  %values, %filled, %added, %count = sparse_tensor.expand %0
    : tensor<?x?xf64, #CSC> to memref<?xf64>, memref<?xi1>, memref<?xindex>
  return %added : memref<?xindex>
}

//
func.func @sparse_compression_1d(%tensor: tensor<100xf64, #SV>,
                                 %values: memref<?xf64>,
                                 %filled: memref<?xi1>,
                                 %added: memref<?xindex>,
                                 %count: index) -> tensor<100xf64, #SV> {
  %0 = sparse_tensor.compress %values, %filled, %added, %count into %tensor[]
    : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<100xf64, #SV>
  %1 = sparse_tensor.load %0 hasInserts : tensor<100xf64, #SV>
  return %1 : tensor<100xf64, #SV>
}

//
func.func @sparse_compression(%tensor: tensor<8x8xf64, #CSR>,
                              %values: memref<?xf64>,
                              %filled: memref<?xi1>,
                              %added: memref<?xindex>,
                              %count: index,
                              %i: index) -> tensor<8x8xf64, #CSR> {
  %0 = sparse_tensor.compress %values, %filled, %added, %count into %tensor[%i]
    : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #CSR>
  %1 = sparse_tensor.load %0 hasInserts : tensor<8x8xf64, #CSR>
  return %1 : tensor<8x8xf64, #CSR>
}

//
func.func @sparse_compression_unordered(%tensor: tensor<8x8xf64, #UCSR>,
                                        %values: memref<?xf64>,
                                        %filled: memref<?xi1>,
                                        %added: memref<?xindex>,
                                        %count: index,
                                        %i: index) -> tensor<8x8xf64, #UCSR> {
  %0 = sparse_tensor.compress %values, %filled, %added, %count into %tensor[%i]
    : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #UCSR>
  %1 = sparse_tensor.load %0 hasInserts : tensor<8x8xf64, #UCSR>
  return %1 : tensor<8x8xf64, #UCSR>
}

//
func.func @sparse_insert(%arg0: tensor<128xf64, #SV>, %arg1: index, %arg2: f64) -> tensor<128xf64, #SV> {
  %0 = tensor.insert %arg2 into %arg0[%arg1] : tensor<128xf64, #SV>
  %1 = sparse_tensor.load %0 hasInserts : tensor<128xf64, #SV>
  return %1 : tensor<128xf64, #SV>
}

//
func.func @sparse_insert_typed(%arg0: tensor<128xf64, #SparseVector>, %arg1: index, %arg2: f64) -> tensor<128xf64, #SparseVector> {
  %0 = tensor.insert %arg2 into %arg0[%arg1] : tensor<128xf64, #SparseVector>
  %1 = sparse_tensor.load %0 hasInserts : tensor<128xf64, #SparseVector>
  return %1 : tensor<128xf64, #SparseVector>
}

//
func.func @sparse_insert_coo(%arg0: tensor<5x6xf64, #Coo>, %arg1: index, %arg2: f64) -> tensor<5x6xf64, #Coo> {
  %0 = tensor.insert %arg2 into %arg0[%arg1, %arg1] : tensor<5x6xf64, #Coo>
  %1 = sparse_tensor.load %0 hasInserts : tensor<5x6xf64, #Coo>
  return %1 : tensor<5x6xf64, #Coo>
}

func.func @sparse_nop_convert(%arg0: tensor<32xf32, #SparseVector>) -> tensor<?xf32, #SparseVector> {
  %0 = sparse_tensor.convert %arg0 : tensor<32xf32, #SparseVector> to tensor<?xf32, #SparseVector>
  return %0 : tensor<?xf32, #SparseVector>
}

func.func @sparse_convert_element_type(%arg0: tensor<32xf32, #SparseVector>) -> tensor<?xi32, #SparseVector> {
  %0 = sparse_tensor.convert %arg0 : tensor<32xf32, #SparseVector> to tensor<?xi32, #SparseVector>
  return %0 : tensor<?xi32, #SparseVector>
}

func.func @sparse_new_coo(%arg0: !llvm.ptr) -> tensor<?x?xf32, #Coo> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #Coo>
  return %0 : tensor<?x?xf32, #Coo>
}

func.func @sparse_new_coo_permute_no(%arg0: !llvm.ptr) -> tensor<?x?xf32, #CooPNo> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #CooPNo>
  return %0 : tensor<?x?xf32, #CooPNo>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), posWidth = 32, crdWidth = 64 }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
#sparse3 = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d2 : dense, d0 : dense, d1 : dense) }>
#sparse4 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : dense), posWidth = 32, crdWidth = 64 }>
#sparse5 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : dense), posWidth = 32, crdWidth = 64 }>
#sparse6 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed), posWidth = 32, crdWidth = 64 }>
#sparse7 = #sparse_tensor.encoding<{ map = (d0, d1, d2, d3) -> (d0 : batch, d1 : batch, d2 : dense, d3 : compressed) }>
#sparse8 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed), posWidth = 32, crdWidth = 64 }>
#sparse9 = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : compressed, d1 : compressed(nonunique), d2 : singleton) }>
#sparse10 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
#sparse11 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse12 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed(nonordered)) }>
#sparse13 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : compressed(nonunique), d0 : singleton(nonordered)) }>
module {
  func.func @sparse_nop(%arg0: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse> {
    return %arg0 : tensor<?xf64, #sparse>
  }
  func.func @sparse_nop_aos_coo(%arg0: tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1> {
    return %arg0 : tensor<?x?xf64, #sparse1>
  }
  func.func @sparse_nop_soa_coo(%arg0: tensor<?x?xf64, #sparse2>) -> tensor<?x?xf64, #sparse2> {
    return %arg0 : tensor<?x?xf64, #sparse2>
  }
  func.func @sparse_nop_multi_ret(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>) -> (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) {
    return %arg0, %arg1 : tensor<?xf64, #sparse>, tensor<?xf64, #sparse>
  }
  func.func @sparse_nop_call(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>) -> (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) {
    %0:2 = call @sparse_nop_multi_ret(%arg0, %arg1) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>)
    return %0#0, %0#1 : tensor<?xf64, #sparse>, tensor<?xf64, #sparse>
  }
  func.func @sparse_nop_cast(%arg0: tensor<64xf32, #sparse>) -> tensor<?xf32, #sparse> {
    %cast = tensor.cast %arg0 : tensor<64xf32, #sparse> to tensor<?xf32, #sparse>
    return %cast : tensor<?xf32, #sparse>
  }
  func.func @sparse_nop_cast_3d(%arg0: tensor<10x20x30xf32, #sparse3>) -> tensor<?x?x?xf32, #sparse3> {
    %cast = tensor.cast %arg0 : tensor<10x20x30xf32, #sparse3> to tensor<?x?x?xf32, #sparse3>
    return %cast : tensor<?x?x?xf32, #sparse3>
  }
  func.func @sparse_dense_2d(%arg0: tensor<?x?xf64, #sparse4>) {
    return
  }
  func.func @sparse_row(%arg0: tensor<?x?xf64, #sparse5>) {
    return
  }
  func.func @sparse_csr(%arg0: tensor<?x?xf64, #sparse6>) {
    return
  }
  func.func @sparse_bcsr_0(%arg0: tensor<?x2x?x?xf64, #sparse7>) {
    return
  }
  func.func @sparse_bcsr_1(%arg0: tensor<?x?x?x?xf64, #sparse7>) {
    return
  }
  func.func @sparse_bcsr_2(%arg0: tensor<18x6x4x2xf64, #sparse7>) {
    return
  }
  func.func @sparse_dcsr(%arg0: tensor<?x?xf64, #sparse8>) {
    return
  }
  func.func @sparse_dense_3d(%arg0: tensor<10x20x30xf64, #sparse3>) -> index {
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c1 : tensor<10x20x30xf64, #sparse3>
    return %dim : index
  }
  func.func @sparse_dense_3d_dyn(%arg0: tensor<?x?x?xf64, #sparse3>) -> index {
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c1 : tensor<?x?x?xf64, #sparse3>
    return %dim : index
  }
  func.func @sparse_positions_dcsr(%arg0: tensor<?x?xf64, #sparse8>) -> memref<?xi32> {
    %0 = sparse_tensor.positions %arg0 {level = 1 : index} : tensor<?x?xf64, #sparse8> to memref<?xi32>
    return %0 : memref<?xi32>
  }
  func.func @sparse_indices_dcsr(%arg0: tensor<?x?xf64, #sparse8>) -> memref<?xi64> {
    %0 = sparse_tensor.coordinates %arg0 {level = 1 : index} : tensor<?x?xf64, #sparse8> to memref<?xi64>
    return %0 : memref<?xi64>
  }
  func.func @sparse_values_dcsr(%arg0: tensor<?x?xf64, #sparse8>) -> memref<?xf64> {
    %0 = sparse_tensor.values %arg0 : tensor<?x?xf64, #sparse8> to memref<?xf64>
    return %0 : memref<?xf64>
  }
  func.func @sparse_values_coo(%arg0: tensor<?x?x?xf64, #sparse9>) -> memref<?xf64> {
    %0 = sparse_tensor.values %arg0 : tensor<?x?x?xf64, #sparse9> to memref<?xf64>
    return %0 : memref<?xf64>
  }
  func.func @sparse_indices_coo(%arg0: tensor<?x?x?xf64, #sparse9>) -> memref<?xindex, strided<[?], offset: ?>> {
    %0 = sparse_tensor.coordinates %arg0 {level = 1 : index} : tensor<?x?x?xf64, #sparse9> to memref<?xindex, strided<[?], offset: ?>>
    return %0 : memref<?xindex, strided<[?], offset: ?>>
  }
  func.func @sparse_indices_buffer_coo(%arg0: tensor<?x?x?xf64, #sparse9>) -> memref<?xindex> {
    %0 = sparse_tensor.coordinates_buffer %arg0 : tensor<?x?x?xf64, #sparse9> to memref<?xindex>
    return %0 : memref<?xindex>
  }
  func.func @sparse_noe(%arg0: tensor<128xf64, #sparse>) -> index {
    %0 = sparse_tensor.number_of_entries %arg0 : tensor<128xf64, #sparse>
    return %0 : index
  }
  func.func @sparse_dealloc_csr(%arg0: tensor<?x?xf64, #sparse6>) {
    bufferization.dealloc_tensor %arg0 : tensor<?x?xf64, #sparse6>
    return
  }
  func.func @sparse_alloc_csc(%arg0: index) -> tensor<10x?xf64, #sparse10> {
    %0 = tensor.empty(%arg0) : tensor<10x?xf64, #sparse10>
    %1 = sparse_tensor.load %0 : tensor<10x?xf64, #sparse10>
    return %1 : tensor<10x?xf64, #sparse10>
  }
  func.func @sparse_alloc_3d() -> tensor<10x20x30xf64, #sparse3> {
    %0 = tensor.empty() : tensor<10x20x30xf64, #sparse3>
    %1 = sparse_tensor.load %0 : tensor<10x20x30xf64, #sparse3>
    return %1 : tensor<10x20x30xf64, #sparse3>
  }
  func.func @sparse_expansion1() -> memref<?xindex> {
    %0 = tensor.empty() : tensor<4x8xf64, #sparse6>
    %values, %filled, %added, %count = sparse_tensor.expand %0 : tensor<4x8xf64, #sparse6> to memref<?xf64>, memref<?xi1>, memref<?xindex>
    return %added : memref<?xindex>
  }
  func.func @sparse_expansion2() -> memref<?xindex> {
    %0 = tensor.empty() : tensor<4x8xf64, #sparse10>
    %values, %filled, %added, %count = sparse_tensor.expand %0 : tensor<4x8xf64, #sparse10> to memref<?xf64>, memref<?xi1>, memref<?xindex>
    return %added : memref<?xindex>
  }
  func.func @sparse_expansion3(%arg0: index, %arg1: index) -> memref<?xindex> {
    %0 = tensor.empty(%arg0, %arg1) : tensor<?x?xf64, #sparse10>
    %values, %filled, %added, %count = sparse_tensor.expand %0 : tensor<?x?xf64, #sparse10> to memref<?xf64>, memref<?xi1>, memref<?xindex>
    return %added : memref<?xindex>
  }
  func.func @sparse_compression_1d(%arg0: tensor<100xf64, #sparse11>, %arg1: memref<?xf64>, %arg2: memref<?xi1>, %arg3: memref<?xindex>, %arg4: index) -> tensor<100xf64, #sparse11> {
    %0 = sparse_tensor.compress %arg1, %arg2, %arg3, %arg4 into %arg0[] : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<100xf64, #sparse11>
    %1 = sparse_tensor.load %0 hasInserts : tensor<100xf64, #sparse11>
    return %1 : tensor<100xf64, #sparse11>
  }
  func.func @sparse_compression(%arg0: tensor<8x8xf64, #sparse6>, %arg1: memref<?xf64>, %arg2: memref<?xi1>, %arg3: memref<?xindex>, %arg4: index, %arg5: index) -> tensor<8x8xf64, #sparse6> {
    %0 = sparse_tensor.compress %arg1, %arg2, %arg3, %arg4 into %arg0[%arg5] : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #sparse6>
    %1 = sparse_tensor.load %0 hasInserts : tensor<8x8xf64, #sparse6>
    return %1 : tensor<8x8xf64, #sparse6>
  }
  func.func @sparse_compression_unordered(%arg0: tensor<8x8xf64, #sparse12>, %arg1: memref<?xf64>, %arg2: memref<?xi1>, %arg3: memref<?xindex>, %arg4: index, %arg5: index) -> tensor<8x8xf64, #sparse12> {
    %0 = sparse_tensor.compress %arg1, %arg2, %arg3, %arg4 into %arg0[%arg5] : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #sparse12>
    %1 = sparse_tensor.load %0 hasInserts : tensor<8x8xf64, #sparse12>
    return %1 : tensor<8x8xf64, #sparse12>
  }
  func.func @sparse_insert(%arg0: tensor<128xf64, #sparse11>, %arg1: index, %arg2: f64) -> tensor<128xf64, #sparse11> {
    %inserted = tensor.insert %arg2 into %arg0[%arg1] : tensor<128xf64, #sparse11>
    %0 = sparse_tensor.load %inserted hasInserts : tensor<128xf64, #sparse11>
    return %0 : tensor<128xf64, #sparse11>
  }
  func.func @sparse_insert_typed(%arg0: tensor<128xf64, #sparse>, %arg1: index, %arg2: f64) -> tensor<128xf64, #sparse> {
    %inserted = tensor.insert %arg2 into %arg0[%arg1] : tensor<128xf64, #sparse>
    %0 = sparse_tensor.load %inserted hasInserts : tensor<128xf64, #sparse>
    return %0 : tensor<128xf64, #sparse>
  }
  func.func @sparse_insert_coo(%arg0: tensor<5x6xf64, #sparse1>, %arg1: index, %arg2: f64) -> tensor<5x6xf64, #sparse1> {
    %inserted = tensor.insert %arg2 into %arg0[%arg1, %arg1] : tensor<5x6xf64, #sparse1>
    %0 = sparse_tensor.load %inserted hasInserts : tensor<5x6xf64, #sparse1>
    return %0 : tensor<5x6xf64, #sparse1>
  }
  func.func @sparse_nop_convert(%arg0: tensor<32xf32, #sparse>) -> tensor<?xf32, #sparse> {
    %0 = sparse_tensor.convert %arg0 : tensor<32xf32, #sparse> to tensor<?xf32, #sparse>
    return %0 : tensor<?xf32, #sparse>
  }
  func.func @sparse_convert_element_type(%arg0: tensor<32xf32, #sparse>) -> tensor<?xi32, #sparse> {
    %0 = sparse_tensor.convert %arg0 : tensor<32xf32, #sparse> to tensor<?xi32, #sparse>
    return %0 : tensor<?xi32, #sparse>
  }
  func.func @sparse_new_coo(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse1> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse1>
    return %0 : tensor<?x?xf32, #sparse1>
  }
  func.func @sparse_new_coo_permute_no(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse13> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse13>
    return %0 : tensor<?x?xf32, #sparse13>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), posWidth = 32, crdWidth = 64 }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
#sparse3 = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d2 : dense, d0 : dense, d1 : dense) }>
#sparse4 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : dense), posWidth = 32, crdWidth = 64 }>
#sparse5 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : dense), posWidth = 32, crdWidth = 64 }>
#sparse6 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed), posWidth = 32, crdWidth = 64 }>
#sparse7 = #sparse_tensor.encoding<{ map = (d0, d1, d2, d3) -> (d0 : batch, d1 : batch, d2 : dense, d3 : compressed) }>
#sparse8 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed), posWidth = 32, crdWidth = 64 }>
#sparse9 = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : compressed, d1 : compressed(nonunique), d2 : singleton) }>
#sparse10 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
#sparse11 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse12 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed(nonordered)) }>
#sparse13 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : compressed(nonunique), d0 : singleton(nonordered)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>, sym_name = "sparse_nop"}> ({
  ^bb0(%arg58: tensor<?xf64, #sparse>):
    "func.return"(%arg58) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1>, sym_name = "sparse_nop_aos_coo"}> ({
  ^bb0(%arg57: tensor<?x?xf64, #sparse1>):
    "func.return"(%arg57) : (tensor<?x?xf64, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse2>) -> tensor<?x?xf64, #sparse2>, sym_name = "sparse_nop_soa_coo"}> ({
  ^bb0(%arg56: tensor<?x?xf64, #sparse2>):
    "func.return"(%arg56) : (tensor<?x?xf64, #sparse2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>), sym_name = "sparse_nop_multi_ret"}> ({
  ^bb0(%arg54: tensor<?xf64, #sparse>, %arg55: tensor<?xf64, #sparse>):
    "func.return"(%arg54, %arg55) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>), sym_name = "sparse_nop_call"}> ({
  ^bb0(%arg52: tensor<?xf64, #sparse>, %arg53: tensor<?xf64, #sparse>):
    %39:2 = "func.call"(%arg52, %arg53) <{callee = @sparse_nop_multi_ret}> : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>)
    "func.return"(%39#0, %39#1) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<64xf32, #sparse>) -> tensor<?xf32, #sparse>, sym_name = "sparse_nop_cast"}> ({
  ^bb0(%arg51: tensor<64xf32, #sparse>):
    %38 = "tensor.cast"(%arg51) : (tensor<64xf32, #sparse>) -> tensor<?xf32, #sparse>
    "func.return"(%38) : (tensor<?xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<10x20x30xf32, #sparse3>) -> tensor<?x?x?xf32, #sparse3>, sym_name = "sparse_nop_cast_3d"}> ({
  ^bb0(%arg50: tensor<10x20x30xf32, #sparse3>):
    %37 = "tensor.cast"(%arg50) : (tensor<10x20x30xf32, #sparse3>) -> tensor<?x?x?xf32, #sparse3>
    "func.return"(%37) : (tensor<?x?x?xf32, #sparse3>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse4>) -> (), sym_name = "sparse_dense_2d"}> ({
  ^bb0(%arg49: tensor<?x?xf64, #sparse4>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse5>) -> (), sym_name = "sparse_row"}> ({
  ^bb0(%arg48: tensor<?x?xf64, #sparse5>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse6>) -> (), sym_name = "sparse_csr"}> ({
  ^bb0(%arg47: tensor<?x?xf64, #sparse6>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x2x?x?xf64, #sparse7>) -> (), sym_name = "sparse_bcsr_0"}> ({
  ^bb0(%arg46: tensor<?x2x?x?xf64, #sparse7>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?x?xf64, #sparse7>) -> (), sym_name = "sparse_bcsr_1"}> ({
  ^bb0(%arg45: tensor<?x?x?x?xf64, #sparse7>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<18x6x4x2xf64, #sparse7>) -> (), sym_name = "sparse_bcsr_2"}> ({
  ^bb0(%arg44: tensor<18x6x4x2xf64, #sparse7>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse8>) -> (), sym_name = "sparse_dcsr"}> ({
  ^bb0(%arg43: tensor<?x?xf64, #sparse8>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<10x20x30xf64, #sparse3>) -> index, sym_name = "sparse_dense_3d"}> ({
  ^bb0(%arg42: tensor<10x20x30xf64, #sparse3>):
    %35 = "arith.constant"() <{value = 1 : index}> : () -> index
    %36 = "tensor.dim"(%arg42, %35) : (tensor<10x20x30xf64, #sparse3>, index) -> index
    "func.return"(%36) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf64, #sparse3>) -> index, sym_name = "sparse_dense_3d_dyn"}> ({
  ^bb0(%arg41: tensor<?x?x?xf64, #sparse3>):
    %33 = "arith.constant"() <{value = 1 : index}> : () -> index
    %34 = "tensor.dim"(%arg41, %33) : (tensor<?x?x?xf64, #sparse3>, index) -> index
    "func.return"(%34) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse8>) -> memref<?xi32>, sym_name = "sparse_positions_dcsr"}> ({
  ^bb0(%arg40: tensor<?x?xf64, #sparse8>):
    %32 = "sparse_tensor.positions"(%arg40) <{level = 1 : index}> : (tensor<?x?xf64, #sparse8>) -> memref<?xi32>
    "func.return"(%32) : (memref<?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse8>) -> memref<?xi64>, sym_name = "sparse_indices_dcsr"}> ({
  ^bb0(%arg39: tensor<?x?xf64, #sparse8>):
    %31 = "sparse_tensor.coordinates"(%arg39) <{level = 1 : index}> : (tensor<?x?xf64, #sparse8>) -> memref<?xi64>
    "func.return"(%31) : (memref<?xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse8>) -> memref<?xf64>, sym_name = "sparse_values_dcsr"}> ({
  ^bb0(%arg38: tensor<?x?xf64, #sparse8>):
    %30 = "sparse_tensor.values"(%arg38) : (tensor<?x?xf64, #sparse8>) -> memref<?xf64>
    "func.return"(%30) : (memref<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf64, #sparse9>) -> memref<?xf64>, sym_name = "sparse_values_coo"}> ({
  ^bb0(%arg37: tensor<?x?x?xf64, #sparse9>):
    %29 = "sparse_tensor.values"(%arg37) : (tensor<?x?x?xf64, #sparse9>) -> memref<?xf64>
    "func.return"(%29) : (memref<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf64, #sparse9>) -> memref<?xindex, strided<[?], offset: ?>>, sym_name = "sparse_indices_coo"}> ({
  ^bb0(%arg36: tensor<?x?x?xf64, #sparse9>):
    %28 = "sparse_tensor.coordinates"(%arg36) <{level = 1 : index}> : (tensor<?x?x?xf64, #sparse9>) -> memref<?xindex, strided<[?], offset: ?>>
    "func.return"(%28) : (memref<?xindex, strided<[?], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf64, #sparse9>) -> memref<?xindex>, sym_name = "sparse_indices_buffer_coo"}> ({
  ^bb0(%arg35: tensor<?x?x?xf64, #sparse9>):
    %27 = "sparse_tensor.coordinates_buffer"(%arg35) : (tensor<?x?x?xf64, #sparse9>) -> memref<?xindex>
    "func.return"(%27) : (memref<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<128xf64, #sparse>) -> index, sym_name = "sparse_noe"}> ({
  ^bb0(%arg34: tensor<128xf64, #sparse>):
    %26 = "sparse_tensor.number_of_entries"(%arg34) : (tensor<128xf64, #sparse>) -> index
    "func.return"(%26) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse6>) -> (), sym_name = "sparse_dealloc_csr"}> ({
  ^bb0(%arg33: tensor<?x?xf64, #sparse6>):
    "bufferization.dealloc_tensor"(%arg33) : (tensor<?x?xf64, #sparse6>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> tensor<10x?xf64, #sparse10>, sym_name = "sparse_alloc_csc"}> ({
  ^bb0(%arg32: index):
    %24 = "tensor.empty"(%arg32) : (index) -> tensor<10x?xf64, #sparse10>
    %25 = "sparse_tensor.load"(%24) : (tensor<10x?xf64, #sparse10>) -> tensor<10x?xf64, #sparse10>
    "func.return"(%25) : (tensor<10x?xf64, #sparse10>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<10x20x30xf64, #sparse3>, sym_name = "sparse_alloc_3d"}> ({
    %22 = "tensor.empty"() : () -> tensor<10x20x30xf64, #sparse3>
    %23 = "sparse_tensor.load"(%22) : (tensor<10x20x30xf64, #sparse3>) -> tensor<10x20x30xf64, #sparse3>
    "func.return"(%23) : (tensor<10x20x30xf64, #sparse3>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> memref<?xindex>, sym_name = "sparse_expansion1"}> ({
    %20 = "tensor.empty"() : () -> tensor<4x8xf64, #sparse6>
    %21:4 = "sparse_tensor.expand"(%20) : (tensor<4x8xf64, #sparse6>) -> (memref<?xf64>, memref<?xi1>, memref<?xindex>, index)
    "func.return"(%21#2) : (memref<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> memref<?xindex>, sym_name = "sparse_expansion2"}> ({
    %18 = "tensor.empty"() : () -> tensor<4x8xf64, #sparse10>
    %19:4 = "sparse_tensor.expand"(%18) : (tensor<4x8xf64, #sparse10>) -> (memref<?xf64>, memref<?xi1>, memref<?xindex>, index)
    "func.return"(%19#2) : (memref<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> memref<?xindex>, sym_name = "sparse_expansion3"}> ({
  ^bb0(%arg30: index, %arg31: index):
    %16 = "tensor.empty"(%arg30, %arg31) : (index, index) -> tensor<?x?xf64, #sparse10>
    %17:4 = "sparse_tensor.expand"(%16) : (tensor<?x?xf64, #sparse10>) -> (memref<?xf64>, memref<?xi1>, memref<?xindex>, index)
    "func.return"(%17#2) : (memref<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<100xf64, #sparse11>, memref<?xf64>, memref<?xi1>, memref<?xindex>, index) -> tensor<100xf64, #sparse11>, sym_name = "sparse_compression_1d"}> ({
  ^bb0(%arg25: tensor<100xf64, #sparse11>, %arg26: memref<?xf64>, %arg27: memref<?xi1>, %arg28: memref<?xindex>, %arg29: index):
    %14 = "sparse_tensor.compress"(%arg26, %arg27, %arg28, %arg29, %arg25) : (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<100xf64, #sparse11>) -> tensor<100xf64, #sparse11>
    %15 = "sparse_tensor.load"(%14) <{hasInserts}> : (tensor<100xf64, #sparse11>) -> tensor<100xf64, #sparse11>
    "func.return"(%15) : (tensor<100xf64, #sparse11>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x8xf64, #sparse6>, memref<?xf64>, memref<?xi1>, memref<?xindex>, index, index) -> tensor<8x8xf64, #sparse6>, sym_name = "sparse_compression"}> ({
  ^bb0(%arg19: tensor<8x8xf64, #sparse6>, %arg20: memref<?xf64>, %arg21: memref<?xi1>, %arg22: memref<?xindex>, %arg23: index, %arg24: index):
    %12 = "sparse_tensor.compress"(%arg20, %arg21, %arg22, %arg23, %arg19, %arg24) : (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<8x8xf64, #sparse6>, index) -> tensor<8x8xf64, #sparse6>
    %13 = "sparse_tensor.load"(%12) <{hasInserts}> : (tensor<8x8xf64, #sparse6>) -> tensor<8x8xf64, #sparse6>
    "func.return"(%13) : (tensor<8x8xf64, #sparse6>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x8xf64, #sparse12>, memref<?xf64>, memref<?xi1>, memref<?xindex>, index, index) -> tensor<8x8xf64, #sparse12>, sym_name = "sparse_compression_unordered"}> ({
  ^bb0(%arg13: tensor<8x8xf64, #sparse12>, %arg14: memref<?xf64>, %arg15: memref<?xi1>, %arg16: memref<?xindex>, %arg17: index, %arg18: index):
    %10 = "sparse_tensor.compress"(%arg14, %arg15, %arg16, %arg17, %arg13, %arg18) : (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<8x8xf64, #sparse12>, index) -> tensor<8x8xf64, #sparse12>
    %11 = "sparse_tensor.load"(%10) <{hasInserts}> : (tensor<8x8xf64, #sparse12>) -> tensor<8x8xf64, #sparse12>
    "func.return"(%11) : (tensor<8x8xf64, #sparse12>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<128xf64, #sparse11>, index, f64) -> tensor<128xf64, #sparse11>, sym_name = "sparse_insert"}> ({
  ^bb0(%arg10: tensor<128xf64, #sparse11>, %arg11: index, %arg12: f64):
    %8 = "tensor.insert"(%arg12, %arg10, %arg11) : (f64, tensor<128xf64, #sparse11>, index) -> tensor<128xf64, #sparse11>
    %9 = "sparse_tensor.load"(%8) <{hasInserts}> : (tensor<128xf64, #sparse11>) -> tensor<128xf64, #sparse11>
    "func.return"(%9) : (tensor<128xf64, #sparse11>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<128xf64, #sparse>, index, f64) -> tensor<128xf64, #sparse>, sym_name = "sparse_insert_typed"}> ({
  ^bb0(%arg7: tensor<128xf64, #sparse>, %arg8: index, %arg9: f64):
    %6 = "tensor.insert"(%arg9, %arg7, %arg8) : (f64, tensor<128xf64, #sparse>, index) -> tensor<128xf64, #sparse>
    %7 = "sparse_tensor.load"(%6) <{hasInserts}> : (tensor<128xf64, #sparse>) -> tensor<128xf64, #sparse>
    "func.return"(%7) : (tensor<128xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf64, #sparse1>, index, f64) -> tensor<5x6xf64, #sparse1>, sym_name = "sparse_insert_coo"}> ({
  ^bb0(%arg4: tensor<5x6xf64, #sparse1>, %arg5: index, %arg6: f64):
    %4 = "tensor.insert"(%arg6, %arg4, %arg5, %arg5) : (f64, tensor<5x6xf64, #sparse1>, index, index) -> tensor<5x6xf64, #sparse1>
    %5 = "sparse_tensor.load"(%4) <{hasInserts}> : (tensor<5x6xf64, #sparse1>) -> tensor<5x6xf64, #sparse1>
    "func.return"(%5) : (tensor<5x6xf64, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32xf32, #sparse>) -> tensor<?xf32, #sparse>, sym_name = "sparse_nop_convert"}> ({
  ^bb0(%arg3: tensor<32xf32, #sparse>):
    %3 = "sparse_tensor.convert"(%arg3) : (tensor<32xf32, #sparse>) -> tensor<?xf32, #sparse>
    "func.return"(%3) : (tensor<?xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32xf32, #sparse>) -> tensor<?xi32, #sparse>, sym_name = "sparse_convert_element_type"}> ({
  ^bb0(%arg2: tensor<32xf32, #sparse>):
    %2 = "sparse_tensor.convert"(%arg2) : (tensor<32xf32, #sparse>) -> tensor<?xi32, #sparse>
    "func.return"(%2) : (tensor<?xi32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse1>, sym_name = "sparse_new_coo"}> ({
  ^bb0(%arg1: !llvm.ptr):
    %1 = "sparse_tensor.new"(%arg1) : (!llvm.ptr) -> tensor<?x?xf32, #sparse1>
    "func.return"(%1) : (tensor<?x?xf32, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse13>, sym_name = "sparse_new_coo_permute_no"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "sparse_tensor.new"(%arg0) : (!llvm.ptr) -> tensor<?x?xf32, #sparse13>
    "func.return"(%0) : (tensor<?x?xf32, #sparse13>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_2 {
            input: r#"// NOTE: this test requires gpu-sm80
//
// DEFINE: %{compile} = mlir-opt %s \
// DEFINE:   --sparsifier="enable-gpu-libgen gpu-triple=nvptx64-nvidia-cuda gpu-chip=sm_80 gpu-features=+ptx71 gpu-format=%gpu_compilation_format
// DEFINE: %{run} = \
// DEFINE:   env TENSOR0="%mlir_src_dir/test/Integration/data/test.mtx" \
// DEFINE:   mlir-runner \
// DEFINE:   --shared-libs=%mlir_cuda_runtime \
// DEFINE:   --shared-libs=%mlir_c_runner_utils \
// DEFINE:   --e main --entry-point-result=void \
// DEFINE: | FileCheck %s
//
// with RT lib:
//
//
// without RT lib:
//

!Filename = !llvm.ptr

#CSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed)
}>

#trait_sampled_dense_dense = {
  indexing_maps = [
    affine_map<(i,j,k) -> (i,k)>,  // A
    affine_map<(i,j,k) -> (k,j)>,  // B
    affine_map<(i,j,k) -> (i,j)>   // S (in/out)
  ],
  iterator_types = ["parallel", "parallel", "reduction"],
  doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)"
}

//
// Integration test that lowers a kernel annotated as sparse to
// actual sparse code, initializes sparse storage schemes, and
// runs the resulting code with the JIT compiler.
//
module {
  llvm.func @mgpuCreateSparseEnv()
  llvm.func @mgpuDestroySparseEnv()

  //
  // A kernel that computes a sampled dense matrix matrix multiplication
  // using a "spy" function and in-place update of the sampling sparse matrix.
  //
  func.func @sampled_dense_dense(%args: tensor<?x?xf32, #CSR>,
                                 %arga: tensor<?x?xf32>,
                                 %argb: tensor<?x?xf32>) -> tensor<?x?xf32, #CSR> {
    %result = linalg.generic #trait_sampled_dense_dense
      ins(%arga, %argb: tensor<?x?xf32>, tensor<?x?xf32>)
      outs(%args: tensor<?x?xf32, #CSR>) {
        ^bb(%a: f32, %b: f32, %s: f32):
           %f0 = arith.constant 0.0 : f32
           %u = sparse_tensor.unary %s : f32 to f32
             present={
                ^bb0(%p: f32):
                  %mul = arith.mulf %a, %b : f32
                  sparse_tensor.yield %mul : f32
             }
             absent={}
           %r = sparse_tensor.reduce %s, %u, %f0 : f32 {
              ^bb0(%p: f32, %q: f32):
                %add = arith.addf %p, %q : f32
                sparse_tensor.yield %add : f32
            }
           linalg.yield %r : f32
      } -> tensor<?x?xf32, #CSR>
    return %result : tensor<?x?xf32, #CSR>
  }

  func.func private @getTensorFilename(index) -> (!Filename)

  //
  // Main driver.
  //
  func.func @main() {
    llvm.call @mgpuCreateSparseEnv() : () -> ()
    %d0 = arith.constant 0.0 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %c10 = arith.constant 10 : index

    // Initialize dense matrices.
    %a = tensor.generate %c5, %c10 {
    ^bb0(%i: index, %j: index):
      %p = arith.addi %i, %c1 : index
      %q = arith.index_cast %p : index to i32
      %d = arith.sitofp %q : i32 to f32
      tensor.yield %d : f32
    } : tensor<?x?xf32>
    %b = tensor.generate %c10, %c5 {
    ^bb0(%i: index, %j: index):
      %p = arith.addi %j, %c1 : index
      %q = arith.index_cast %p : index to i32
      %d = arith.sitofp %q : i32 to f32
      tensor.yield %d : f32
    } : tensor<?x?xf32>

    // Read the sparse matrix from file, construct sparse storage.
    %fileName = call @getTensorFilename(%c0) : (index) -> (!Filename)
    %s = sparse_tensor.new %fileName : !Filename to tensor<?x?xf32, #CSR>

    // Call the kernel.
    %0 = call @sampled_dense_dense(%s, %a, %b)
       : (tensor<?x?xf32, #CSR>,
          tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #CSR>

    //
    // Print the result for verification.
    //
    sparse_tensor.print %0 : tensor<?x?xf32, #CSR>

    // Create a much sparser sampling matrix.
    %t = arith.constant sparse<[[0,0], [0,1], [1,0], [3,4], [7,7]],
                               [1.0, 2.0, 3.0, 4.0, 5.0]
			      > : tensor<8x8xf32>
    %q = sparse_tensor.convert %t : tensor<8x8xf32> to tensor<?x?xf32, #CSR>
    %a2 = arith.constant dense<2.0> : tensor<8x8xf32>
    %b1 = arith.constant dense<1.0> : tensor<8x8xf32>
    %a2c = tensor.cast %a2 : tensor<8x8xf32> to tensor<?x?xf32>
    %b1c = tensor.cast %b1 : tensor<8x8xf32> to tensor<?x?xf32>

    // Call the kernel again.
    %1 = call @sampled_dense_dense(%q, %a2c, %b1c)
       : (tensor<?x?xf32, #CSR>,
          tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #CSR>

    //
    // Print the result for verification.
    //
    //
    sparse_tensor.print %1 : tensor<?x?xf32, #CSR>

    // Release the resources.
    bufferization.dealloc_tensor %0 : tensor<?x?xf32, #CSR>
    bufferization.dealloc_tensor %1 : tensor<?x?xf32, #CSR>

    llvm.call @mgpuDestroySparseEnv() : () -> ()
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  llvm.func @mgpuCreateSparseEnv()
  llvm.func @mgpuDestroySparseEnv()
  func.func @sampled_dense_dense(%arg0: tensor<?x?xf32, #sparse>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32, #sparse> {
    %0 = linalg.generic {doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg1, %arg2 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg0 : tensor<?x?xf32, #sparse>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %cst = arith.constant 0.000000e+00 : f32
      %1 = sparse_tensor.unary %out : f32 to f32
       present = {
      ^bb0(%arg3: f32):
        %3 = arith.mulf %in, %in_0 : f32
        sparse_tensor.yield %3 : f32
      }
       absent = {
      }
      %2 = sparse_tensor.reduce %out, %1, %cst : f32 {
      ^bb0(%arg3: f32, %arg4: f32):
        %3 = arith.addf %arg3, %arg4 : f32
        sparse_tensor.yield %3 : f32
      }
      linalg.yield %2 : f32
    } -> tensor<?x?xf32, #sparse>
    return %0 : tensor<?x?xf32, #sparse>
  }
  func.func private @getTensorFilename(index) -> !llvm.ptr
  func.func @main() {
    llvm.call @mgpuCreateSparseEnv() : () -> ()
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %c10 = arith.constant 10 : index
    %generated = tensor.generate %c5, %c10 {
    ^bb0(%arg0: index, %arg1: index):
      %5 = arith.addi %arg0, %c1 : index
      %6 = arith.index_cast %5 : index to i32
      %7 = arith.sitofp %6 : i32 to f32
      tensor.yield %7 : f32
    } : tensor<?x?xf32>
    %generated_0 = tensor.generate %c10, %c5 {
    ^bb0(%arg0: index, %arg1: index):
      %5 = arith.addi %arg1, %c1 : index
      %6 = arith.index_cast %5 : index to i32
      %7 = arith.sitofp %6 : i32 to f32
      tensor.yield %7 : f32
    } : tensor<?x?xf32>
    %0 = call @getTensorFilename(%c0) : (index) -> !llvm.ptr
    %1 = sparse_tensor.new %0 : !llvm.ptr to tensor<?x?xf32, #sparse>
    %2 = call @sampled_dense_dense(%1, %generated, %generated_0) : (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>
    sparse_tensor.print %2 : tensor<?x?xf32, #sparse>
    %cst_1 = arith.constant sparse<[[0, 0], [0, 1], [1, 0], [3, 4], [7, 7]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00]> : tensor<8x8xf32>
    %3 = sparse_tensor.convert %cst_1 : tensor<8x8xf32> to tensor<?x?xf32, #sparse>
    %cst_2 = arith.constant dense<2.000000e+00> : tensor<8x8xf32>
    %cst_3 = arith.constant dense<1.000000e+00> : tensor<8x8xf32>
    %cast = tensor.cast %cst_2 : tensor<8x8xf32> to tensor<?x?xf32>
    %cast_4 = tensor.cast %cst_3 : tensor<8x8xf32> to tensor<?x?xf32>
    %4 = call @sampled_dense_dense(%3, %cast, %cast_4) : (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>
    sparse_tensor.print %4 : tensor<?x?xf32, #sparse>
    bufferization.dealloc_tensor %2 : tensor<?x?xf32, #sparse>
    bufferization.dealloc_tensor %4 : tensor<?x?xf32, #sparse>
    llvm.call @mgpuDestroySparseEnv() : () -> ()
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "mgpuCreateSparseEnv", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "mgpuDestroySparseEnv", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>, sym_name = "sampled_dense_dense"}> ({
  ^bb0(%arg4: tensor<?x?xf32, #sparse>, %arg5: tensor<?x?xf32>, %arg6: tensor<?x?xf32>):
    %23 = "linalg.generic"(%arg5, %arg6, %arg4) <{doc = "S(i,j) += spy[S(i,j)] x SUM_k A(i,k) B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg7: f32, %arg8: f32, %arg9: f32):
      %24 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %25 = "sparse_tensor.unary"(%arg9) ({
      ^bb0(%arg12: f32):
        %28 = "arith.mulf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "sparse_tensor.yield"(%28) : (f32) -> ()
      }, {
      }) : (f32) -> f32
      %26 = "sparse_tensor.reduce"(%arg9, %25, %24) ({
      ^bb0(%arg10: f32, %arg11: f32):
        %27 = "arith.addf"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "sparse_tensor.yield"(%27) : (f32) -> ()
      }) : (f32, f32, f32) -> f32
      "linalg.yield"(%26) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32, #sparse>) -> tensor<?x?xf32, #sparse>
    "func.return"(%23) : (tensor<?x?xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> !llvm.ptr, sym_name = "getTensorFilename", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @mgpuCreateSparseEnv, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 5 : index}> : () -> index
    %4 = "arith.constant"() <{value = 10 : index}> : () -> index
    %5 = "tensor.generate"(%3, %4) ({
    ^bb0(%arg2: index, %arg3: index):
      %20 = "arith.addi"(%arg2, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %21 = "arith.index_cast"(%20) : (index) -> i32
      %22 = "arith.sitofp"(%21) : (i32) -> f32
      "tensor.yield"(%22) : (f32) -> ()
    }) : (index, index) -> tensor<?x?xf32>
    %6 = "tensor.generate"(%4, %3) ({
    ^bb0(%arg0: index, %arg1: index):
      %17 = "arith.addi"(%arg1, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %18 = "arith.index_cast"(%17) : (index) -> i32
      %19 = "arith.sitofp"(%18) : (i32) -> f32
      "tensor.yield"(%19) : (f32) -> ()
    }) : (index, index) -> tensor<?x?xf32>
    %7 = "func.call"(%1) <{callee = @getTensorFilename}> : (index) -> !llvm.ptr
    %8 = "sparse_tensor.new"(%7) : (!llvm.ptr) -> tensor<?x?xf32, #sparse>
    %9 = "func.call"(%8, %5, %6) <{callee = @sampled_dense_dense}> : (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>
    "sparse_tensor.print"(%9) : (tensor<?x?xf32, #sparse>) -> ()
    %10 = "arith.constant"() <{value = sparse<[[0, 0], [0, 1], [1, 0], [3, 4], [7, 7]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00]> : tensor<8x8xf32>}> : () -> tensor<8x8xf32>
    %11 = "sparse_tensor.convert"(%10) : (tensor<8x8xf32>) -> tensor<?x?xf32, #sparse>
    %12 = "arith.constant"() <{value = dense<2.000000e+00> : tensor<8x8xf32>}> : () -> tensor<8x8xf32>
    %13 = "arith.constant"() <{value = dense<1.000000e+00> : tensor<8x8xf32>}> : () -> tensor<8x8xf32>
    %14 = "tensor.cast"(%12) : (tensor<8x8xf32>) -> tensor<?x?xf32>
    %15 = "tensor.cast"(%13) : (tensor<8x8xf32>) -> tensor<?x?xf32>
    %16 = "func.call"(%11, %14, %15) <{callee = @sampled_dense_dense}> : (tensor<?x?xf32, #sparse>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32, #sparse>
    "sparse_tensor.print"(%16) : (tensor<?x?xf32, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%9) : (tensor<?x?xf32, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%16) : (tensor<?x?xf32, #sparse>) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @mgpuDestroySparseEnv, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_3 {
            input: r#"//--------------------------------------------------------------------------------------------------
// WHEN CREATING A NEW TEST, PLEASE JUST COPY & PASTE WITHOUT EDITS.
//
// Set-up that's shared across all tests in this directory. In principle, this
// config could be moved to lit.local.cfg. However, there are downstream users that
//  do not use these LIT config files. Hence why this is kept inline.
//
// DEFINE: %{sparsifier_opts} = enable-runtime-library=true
// DEFINE: %{sparsifier_opts_sve} = enable-arm-sve=true %{sparsifier_opts}
// DEFINE: %{compile} = mlir-opt %s --sparsifier="%{sparsifier_opts}"
// DEFINE: %{compile_sve} = mlir-opt %s --sparsifier="%{sparsifier_opts_sve}"
// DEFINE: %{run_libs} = -shared-libs=%mlir_c_runner_utils,%mlir_runner_utils
// DEFINE: %{run_libs_sve} = -shared-libs=%native_mlir_runner_utils,%native_mlir_c_runner_utils
// DEFINE: %{run_opts} = -e main -entry-point-result=void
// DEFINE: %{run} = mlir-runner %{run_opts} %{run_libs}
// DEFINE: %{run_sve} = %mcr_aarch64_cmd --march=aarch64 --mattr="+sve" %{run_opts} %{run_libs_sve}
//
// DEFINE: %{env} =
//--------------------------------------------------------------------------------------------------

//
// Do the same run, but now with direct IR generation.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false enable-buffer-initialization=true
//
// Do the same run, but now with direct IR generation and vectorization.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false enable-buffer-initialization=true vl=2 reassociate-fp-reductions=true enable-index-optimizations=true
//
// Do the same run, but now with direct IR generation and VLA vectorization.

// Reduction in this file _are_ supported by the AArch64 SVE backend

#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
#CSC = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : dense, d0 : compressed)
}>

//
// Traits for tensor operations.
//
#trait_matmul = {
  indexing_maps = [
    affine_map<(i,j,k) -> (i,k)>, // A
    affine_map<(i,j,k) -> (k,j)>, // B
    affine_map<(i,j,k) -> (i,j)>  // C (out)
  ],
  iterator_types = ["parallel", "parallel", "reduction"],
  doc = "C(i,j) = SUM_k A(i,k) * B(k,j)"
}

module {
  func.func @min_plus_csrcsr(%arga: tensor<?x?xf64, #CSR>,
                             %argb: tensor<?x?xf64, #CSR>) -> tensor<?x?xf64, #CSR> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %maxf = arith.constant 1.0e999 : f64
    %d0 = tensor.dim %arga, %c0 : tensor<?x?xf64, #CSR>
    %d1 = tensor.dim %argb, %c1 : tensor<?x?xf64, #CSR>
    %xm = tensor.empty(%d0, %d1) : tensor<?x?xf64, #CSR>
    %0 = linalg.generic #trait_matmul
       ins(%arga, %argb: tensor<?x?xf64, #CSR>, tensor<?x?xf64, #CSR>)
        outs(%xm: tensor<?x?xf64, #CSR>) {
        ^bb(%a: f64, %b: f64, %output: f64):
          %1 = sparse_tensor.binary %a, %b : f64, f64 to f64
            overlap = {
              ^bb0(%x: f64, %y: f64):
                %3 = arith.addf %x, %y : f64
                sparse_tensor.yield %3 : f64
            }
            left={}
            right={}
          %2 = sparse_tensor.reduce %1, %output, %maxf : f64 {
              ^bb0(%x: f64, %y: f64):
                %cmp = arith.cmpf "olt", %x, %y : f64
                %3 = arith.select %cmp, %x, %y : f64
                sparse_tensor.yield %3 : f64
            }
          linalg.yield %2 : f64
    } -> tensor<?x?xf64, #CSR>
    return %0 : tensor<?x?xf64, #CSR>
  }

  func.func @min_plus_csrcsc(%arga: tensor<?x?xf64, #CSR>,
                             %argb: tensor<?x?xf64, #CSC>) -> tensor<?x?xf64, #CSR> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %maxf = arith.constant 1.0e999 : f64
    %d0 = tensor.dim %arga, %c0 : tensor<?x?xf64, #CSR>
    %d1 = tensor.dim %argb, %c1 : tensor<?x?xf64, #CSC>
    %xm = tensor.empty(%d0, %d1) : tensor<?x?xf64, #CSR>
    %0 = linalg.generic #trait_matmul
       ins(%arga, %argb: tensor<?x?xf64, #CSR>, tensor<?x?xf64, #CSC>)
        outs(%xm: tensor<?x?xf64, #CSR>) {
        ^bb(%a: f64, %b: f64, %output: f64):
          %1 = sparse_tensor.binary %a, %b : f64, f64 to f64
            overlap = {
              ^bb0(%x: f64, %y: f64):
                %3 = arith.addf %x, %y : f64
                sparse_tensor.yield %3 : f64
            }
            left={}
            right={}
          %2 = sparse_tensor.reduce %1, %output, %maxf : f64 {
              ^bb0(%x: f64, %y: f64):
                %cmp = arith.cmpf "olt", %x, %y : f64
                %3 = arith.select %cmp, %x, %y : f64
                sparse_tensor.yield %3 : f64
            }
          linalg.yield %2 : f64
    } -> tensor<?x?xf64, #CSR>
    return %0 : tensor<?x?xf64, #CSR>
  }

  // Driver method to call and verify vector kernels.
  func.func @main() {
    %c0 = arith.constant 0 : index

    // Setup sparse matrices.
    %m1 = arith.constant sparse<
       [ [0,0], [0,1], [1,0], [2,2], [2,3], [2,4], [3,0], [3,2], [3,3] ],
         [ 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0 ]
    > : tensor<4x5xf64>
    %m2 = arith.constant sparse<
       [ [0,0], [1,3], [2,0], [2,3], [3,1], [4,1] ],
         [6.0, 5.0, 4.0, 3.0, 2.0, 11.0 ]
    > : tensor<5x4xf64>
    %sm1 = sparse_tensor.convert %m1 : tensor<4x5xf64> to tensor<?x?xf64, #CSR>
    %sm2r = sparse_tensor.convert %m2 : tensor<5x4xf64> to tensor<?x?xf64, #CSR>
    %sm2c = sparse_tensor.convert %m2 : tensor<5x4xf64> to tensor<?x?xf64, #CSC>

    // Call sparse matrix kernels.
    %5 = call @min_plus_csrcsr(%sm1, %sm2r)
      : (tensor<?x?xf64, #CSR>, tensor<?x?xf64, #CSR>) -> tensor<?x?xf64, #CSR>
    %6 = call @min_plus_csrcsc(%sm1, %sm2c)
      : (tensor<?x?xf64, #CSR>, tensor<?x?xf64, #CSC>) -> tensor<?x?xf64, #CSR>

    //
    // Verify the results.
    //
    //
    sparse_tensor.print %sm1 : tensor<?x?xf64, #CSR>
    sparse_tensor.print %sm2r : tensor<?x?xf64, #CSR>
    sparse_tensor.print %5 : tensor<?x?xf64, #CSR>
    sparse_tensor.print %6 : tensor<?x?xf64, #CSR>

    // Release the resources.
    bufferization.dealloc_tensor %sm1 : tensor<?x?xf64, #CSR>
    bufferization.dealloc_tensor %sm2r : tensor<?x?xf64, #CSR>
    bufferization.dealloc_tensor %sm2c : tensor<?x?xf64, #CSC>
    bufferization.dealloc_tensor %5 : tensor<?x?xf64, #CSR>
    bufferization.dealloc_tensor %6 : tensor<?x?xf64, #CSR>
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
module {
  func.func @min_plus_csrcsr(%arg0: tensor<?x?xf64, #sparse>, %arg1: tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 0x7FF0000000000000 : f64
    %dim = tensor.dim %arg0, %c0 : tensor<?x?xf64, #sparse>
    %dim_0 = tensor.dim %arg1, %c1 : tensor<?x?xf64, #sparse>
    %0 = tensor.empty(%dim, %dim_0) : tensor<?x?xf64, #sparse>
    %1 = linalg.generic {doc = "C(i,j) = SUM_k A(i,k) * B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg0, %arg1 : tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse>) outs(%0 : tensor<?x?xf64, #sparse>) {
    ^bb0(%in: f64, %in_1: f64, %out: f64):
      %2 = sparse_tensor.binary %in, %in_1 : f64, f64 to f64
       overlap = {
      ^bb0(%arg2: f64, %arg3: f64):
        %4 = arith.addf %arg2, %arg3 : f64
        sparse_tensor.yield %4 : f64
      }
       left = {
      }
       right = {
      }
      %3 = sparse_tensor.reduce %2, %out, %cst : f64 {
      ^bb0(%arg2: f64, %arg3: f64):
        %4 = arith.cmpf olt, %arg2, %arg3 : f64
        %5 = arith.select %4, %arg2, %arg3 : f64
        sparse_tensor.yield %5 : f64
      }
      linalg.yield %3 : f64
    } -> tensor<?x?xf64, #sparse>
    return %1 : tensor<?x?xf64, #sparse>
  }
  func.func @min_plus_csrcsc(%arg0: tensor<?x?xf64, #sparse>, %arg1: tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 0x7FF0000000000000 : f64
    %dim = tensor.dim %arg0, %c0 : tensor<?x?xf64, #sparse>
    %dim_0 = tensor.dim %arg1, %c1 : tensor<?x?xf64, #sparse1>
    %0 = tensor.empty(%dim, %dim_0) : tensor<?x?xf64, #sparse>
    %1 = linalg.generic {doc = "C(i,j) = SUM_k A(i,k) * B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg0, %arg1 : tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse1>) outs(%0 : tensor<?x?xf64, #sparse>) {
    ^bb0(%in: f64, %in_1: f64, %out: f64):
      %2 = sparse_tensor.binary %in, %in_1 : f64, f64 to f64
       overlap = {
      ^bb0(%arg2: f64, %arg3: f64):
        %4 = arith.addf %arg2, %arg3 : f64
        sparse_tensor.yield %4 : f64
      }
       left = {
      }
       right = {
      }
      %3 = sparse_tensor.reduce %2, %out, %cst : f64 {
      ^bb0(%arg2: f64, %arg3: f64):
        %4 = arith.cmpf olt, %arg2, %arg3 : f64
        %5 = arith.select %4, %arg2, %arg3 : f64
        sparse_tensor.yield %5 : f64
      }
      linalg.yield %3 : f64
    } -> tensor<?x?xf64, #sparse>
    return %1 : tensor<?x?xf64, #sparse>
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant sparse<[[0, 0], [0, 1], [1, 0], [2, 2], [2, 3], [2, 4], [3, 0], [3, 2], [3, 3]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00]> : tensor<4x5xf64>
    %cst_0 = arith.constant sparse<[[0, 0], [1, 3], [2, 0], [2, 3], [3, 1], [4, 1]], [6.000000e+00, 5.000000e+00, 4.000000e+00, 3.000000e+00, 2.000000e+00, 1.100000e+01]> : tensor<5x4xf64>
    %0 = sparse_tensor.convert %cst : tensor<4x5xf64> to tensor<?x?xf64, #sparse>
    %1 = sparse_tensor.convert %cst_0 : tensor<5x4xf64> to tensor<?x?xf64, #sparse>
    %2 = sparse_tensor.convert %cst_0 : tensor<5x4xf64> to tensor<?x?xf64, #sparse1>
    %3 = call @min_plus_csrcsr(%0, %1) : (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    %4 = call @min_plus_csrcsc(%0, %2) : (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse>
    sparse_tensor.print %0 : tensor<?x?xf64, #sparse>
    sparse_tensor.print %1 : tensor<?x?xf64, #sparse>
    sparse_tensor.print %3 : tensor<?x?xf64, #sparse>
    sparse_tensor.print %4 : tensor<?x?xf64, #sparse>
    bufferization.dealloc_tensor %0 : tensor<?x?xf64, #sparse>
    bufferization.dealloc_tensor %1 : tensor<?x?xf64, #sparse>
    bufferization.dealloc_tensor %2 : tensor<?x?xf64, #sparse1>
    bufferization.dealloc_tensor %3 : tensor<?x?xf64, #sparse>
    bufferization.dealloc_tensor %4 : tensor<?x?xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>, sym_name = "min_plus_csrcsr"}> ({
  ^bb0(%arg9: tensor<?x?xf64, #sparse>, %arg10: tensor<?x?xf64, #sparse>):
    %20 = "arith.constant"() <{value = 0 : index}> : () -> index
    %21 = "arith.constant"() <{value = 1 : index}> : () -> index
    %22 = "arith.constant"() <{value = 0x7FF0000000000000 : f64}> : () -> f64
    %23 = "tensor.dim"(%arg9, %20) : (tensor<?x?xf64, #sparse>, index) -> index
    %24 = "tensor.dim"(%arg10, %21) : (tensor<?x?xf64, #sparse>, index) -> index
    %25 = "tensor.empty"(%23, %24) : (index, index) -> tensor<?x?xf64, #sparse>
    %26 = "linalg.generic"(%arg9, %arg10, %25) <{doc = "C(i,j) = SUM_k A(i,k) * B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg11: f64, %arg12: f64, %arg13: f64):
      %27 = "sparse_tensor.binary"(%arg11, %arg12) ({
      ^bb0(%arg16: f64, %arg17: f64):
        %31 = "arith.addf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "sparse_tensor.yield"(%31) : (f64) -> ()
      }, {
      }, {
      }) : (f64, f64) -> f64
      %28 = "sparse_tensor.reduce"(%27, %arg13, %22) ({
      ^bb0(%arg14: f64, %arg15: f64):
        %29 = "arith.cmpf"(%arg14, %arg15) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f64, f64) -> i1
        %30 = "arith.select"(%29, %arg14, %arg15) : (i1, f64, f64) -> f64
        "sparse_tensor.yield"(%30) : (f64) -> ()
      }) : (f64, f64, f64) -> f64
      "linalg.yield"(%28) : (f64) -> ()
    }) : (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    "func.return"(%26) : (tensor<?x?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse>, sym_name = "min_plus_csrcsc"}> ({
  ^bb0(%arg0: tensor<?x?xf64, #sparse>, %arg1: tensor<?x?xf64, #sparse1>):
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.constant"() <{value = 0x7FF0000000000000 : f64}> : () -> f64
    %11 = "tensor.dim"(%arg0, %8) : (tensor<?x?xf64, #sparse>, index) -> index
    %12 = "tensor.dim"(%arg1, %9) : (tensor<?x?xf64, #sparse1>, index) -> index
    %13 = "tensor.empty"(%11, %12) : (index, index) -> tensor<?x?xf64, #sparse>
    %14 = "linalg.generic"(%arg0, %arg1, %13) <{doc = "C(i,j) = SUM_k A(i,k) * B(k,j)", indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f64, %arg3: f64, %arg4: f64):
      %15 = "sparse_tensor.binary"(%arg2, %arg3) ({
      ^bb0(%arg7: f64, %arg8: f64):
        %19 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "sparse_tensor.yield"(%19) : (f64) -> ()
      }, {
      }, {
      }) : (f64, f64) -> f64
      %16 = "sparse_tensor.reduce"(%15, %arg4, %10) ({
      ^bb0(%arg5: f64, %arg6: f64):
        %17 = "arith.cmpf"(%arg5, %arg6) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f64, f64) -> i1
        %18 = "arith.select"(%17, %arg5, %arg6) : (i1, f64, f64) -> f64
        "sparse_tensor.yield"(%18) : (f64) -> ()
      }) : (f64, f64, f64) -> f64
      "linalg.yield"(%16) : (f64) -> ()
    }) : (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse1>, tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    "func.return"(%14) : (tensor<?x?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = sparse<[[0, 0], [0, 1], [1, 0], [2, 2], [2, 3], [2, 4], [3, 0], [3, 2], [3, 3]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00]> : tensor<4x5xf64>}> : () -> tensor<4x5xf64>
    %2 = "arith.constant"() <{value = sparse<[[0, 0], [1, 3], [2, 0], [2, 3], [3, 1], [4, 1]], [6.000000e+00, 5.000000e+00, 4.000000e+00, 3.000000e+00, 2.000000e+00, 1.100000e+01]> : tensor<5x4xf64>}> : () -> tensor<5x4xf64>
    %3 = "sparse_tensor.convert"(%1) : (tensor<4x5xf64>) -> tensor<?x?xf64, #sparse>
    %4 = "sparse_tensor.convert"(%2) : (tensor<5x4xf64>) -> tensor<?x?xf64, #sparse>
    %5 = "sparse_tensor.convert"(%2) : (tensor<5x4xf64>) -> tensor<?x?xf64, #sparse1>
    %6 = "func.call"(%3, %4) <{callee = @min_plus_csrcsr}> : (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    %7 = "func.call"(%3, %5) <{callee = @min_plus_csrcsc}> : (tensor<?x?xf64, #sparse>, tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse>
    "sparse_tensor.print"(%3) : (tensor<?x?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%4) : (tensor<?x?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%6) : (tensor<?x?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%7) : (tensor<?x?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%3) : (tensor<?x?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%4) : (tensor<?x?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%5) : (tensor<?x?xf64, #sparse1>) -> ()
    "bufferization.dealloc_tensor"(%6) : (tensor<?x?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%7) : (tensor<?x?xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_4 {
            input: r#"//--------------------------------------------------------------------------------------------------
// WHEN CREATING A NEW TEST, PLEASE JUST COPY & PASTE WITHOUT EDITS.
//
// Set-up that's shared across all tests in this directory. In principle, this
// config could be moved to lit.local.cfg. However, there are downstream users that
//  do not use these LIT config files. Hence why this is kept inline.
//
// DEFINE: %{sparsifier_opts} = enable-runtime-library=true
// DEFINE: %{sparsifier_opts_sve} = enable-arm-sve=true %{sparsifier_opts}
// DEFINE: %{compile} = mlir-opt %s --sparsifier="%{sparsifier_opts}"
// DEFINE: %{compile_sve} = mlir-opt %s --sparsifier="%{sparsifier_opts_sve}"
// DEFINE: %{run_libs} = -shared-libs=%mlir_c_runner_utils,%mlir_runner_utils
// DEFINE: %{run_libs_sve} = -shared-libs=%native_mlir_runner_utils,%native_mlir_c_runner_utils
// DEFINE: %{run_opts} = -e main -entry-point-result=void
// DEFINE: %{run} = mlir-runner %{run_opts} %{run_libs}
// DEFINE: %{run_sve} = %mcr_aarch64_cmd --march=aarch64 --mattr="+sve" %{run_opts} %{run_libs_sve}
//
// DEFINE: %{env} =
//--------------------------------------------------------------------------------------------------

//
// Do the same run, but now with direct IR generation.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false enable-buffer-initialization=true
//
// Do the same run, but now with vectorization.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false vl=4 enable-buffer-initialization=true
//
// Do the same run, but now with  VLA vectorization.

#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
#CSC = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : dense, d0 : compressed)
}>

//
// Traits for tensor operations.
//
#trait_vec_select = {
  indexing_maps = [
    affine_map<(i) -> (i)>, // A
    affine_map<(i) -> (i)>  // C (out)
  ],
  iterator_types = ["parallel"]
}

#trait_mat_select = {
  indexing_maps = [
    affine_map<(i,j) -> (i,j)>,  // A (in)
    affine_map<(i,j) -> (i,j)>   // X (out)
  ],
  iterator_types = ["parallel", "parallel"]
}

module {
  func.func @vecSelect(%arga: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector> {
    %c0 = arith.constant 0 : index
    %cf1 = arith.constant 1.0 : f64
    %d0 = tensor.dim %arga, %c0 : tensor<?xf64, #SparseVector>
    %xv = tensor.empty(%d0): tensor<?xf64, #SparseVector>
    %0 = linalg.generic #trait_vec_select
      ins(%arga: tensor<?xf64, #SparseVector>)
      outs(%xv: tensor<?xf64, #SparseVector>) {
        ^bb(%a: f64, %b: f64):
          %1 = sparse_tensor.select %a : f64 {
              ^bb0(%x: f64):
                %keep = arith.cmpf "oge", %x, %cf1 : f64
                sparse_tensor.yield %keep : i1
            }
          linalg.yield %1 : f64
    } -> tensor<?xf64, #SparseVector>
    return %0 : tensor<?xf64, #SparseVector>
  }

  func.func @matUpperTriangle(%arga: tensor<?x?xf64, #CSR>) -> tensor<?x?xf64, #CSR> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %d0 = tensor.dim %arga, %c0 : tensor<?x?xf64, #CSR>
    %d1 = tensor.dim %arga, %c1 : tensor<?x?xf64, #CSR>
    %xv = tensor.empty(%d0, %d1): tensor<?x?xf64, #CSR>
    %0 = linalg.generic #trait_mat_select
      ins(%arga: tensor<?x?xf64, #CSR>)
      outs(%xv: tensor<?x?xf64, #CSR>) {
        ^bb(%a: f64, %b: f64):
          %row = linalg.index 0 : index
          %col = linalg.index 1 : index
          %1 = sparse_tensor.select %a : f64 {
              ^bb0(%x: f64):
                %keep = arith.cmpi "ugt", %col, %row : index
                sparse_tensor.yield %keep : i1
            }
          linalg.yield %1 : f64
    } -> tensor<?x?xf64, #CSR>
    return %0 : tensor<?x?xf64, #CSR>
  }

  // Driver method to call and verify vector kernels.
  func.func @main() {
    %c0 = arith.constant 0 : index

    // Setup sparse matrices.
    %v1 = arith.constant sparse<
        [ [1], [3], [5], [7], [9] ],
        [ 1.0, 2.0, -4.0, 0.0, 5.0 ]
    > : tensor<10xf64>
    %m1 = arith.constant sparse<
        [ [0, 3], [1, 4], [2, 1], [2, 3], [3, 3], [3, 4], [4, 2] ],
        [ 1., 2., 3., 4., 5., 6., 7.]
    > : tensor<5x5xf64>
    %sv1 = sparse_tensor.convert %v1 : tensor<10xf64> to tensor<?xf64, #SparseVector>
    %sm1 = sparse_tensor.convert %m1 : tensor<5x5xf64> to tensor<?x?xf64, #CSR>

    // Call sparse matrix kernels.
    %1 = call @vecSelect(%sv1) : (tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector>
    %2 = call @matUpperTriangle(%sm1) : (tensor<?x?xf64, #CSR>) -> tensor<?x?xf64, #CSR>

    //
    // Verify the results.
    //
    //
    sparse_tensor.print %sv1 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %sm1 : tensor<?x?xf64, #CSR>
    sparse_tensor.print %1 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %2 : tensor<?x?xf64, #CSR>

    // Release the resources.
    bufferization.dealloc_tensor %sv1 : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %sm1 : tensor<?x?xf64, #CSR>
    bufferization.dealloc_tensor %1 : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %2 : tensor<?x?xf64, #CSR>
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @vecSelect(%arg0: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 1.000000e+00 : f64
    %dim = tensor.dim %arg0, %c0 : tensor<?xf64, #sparse>
    %0 = tensor.empty(%dim) : tensor<?xf64, #sparse>
    %1 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : tensor<?xf64, #sparse>) outs(%0 : tensor<?xf64, #sparse>) {
    ^bb0(%in: f64, %out: f64):
      %2 = sparse_tensor.select %in : f64 {
      ^bb0(%arg1: f64):
        %3 = arith.cmpf oge, %arg1, %cst : f64
        sparse_tensor.yield %3 : i1
      }
      linalg.yield %2 : f64
    } -> tensor<?xf64, #sparse>
    return %1 : tensor<?xf64, #sparse>
  }
  func.func @matUpperTriangle(%arg0: tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?x?xf64, #sparse1>
    %dim_0 = tensor.dim %arg0, %c1 : tensor<?x?xf64, #sparse1>
    %0 = tensor.empty(%dim, %dim_0) : tensor<?x?xf64, #sparse1>
    %1 = linalg.generic {indexing_maps = [#map1, #map1], iterator_types = ["parallel", "parallel"]} ins(%arg0 : tensor<?x?xf64, #sparse1>) outs(%0 : tensor<?x?xf64, #sparse1>) {
    ^bb0(%in: f64, %out: f64):
      %2 = linalg.index 0 : index
      %3 = linalg.index 1 : index
      %4 = sparse_tensor.select %in : f64 {
      ^bb0(%arg1: f64):
        %5 = arith.cmpi ugt, %3, %2 : index
        sparse_tensor.yield %5 : i1
      }
      linalg.yield %4 : f64
    } -> tensor<?x?xf64, #sparse1>
    return %1 : tensor<?x?xf64, #sparse1>
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant sparse<[[1], [3], [5], [7], [9]], [1.000000e+00, 2.000000e+00, -4.000000e+00, 0.000000e+00, 5.000000e+00]> : tensor<10xf64>
    %cst_0 = arith.constant sparse<[[0, 3], [1, 4], [2, 1], [2, 3], [3, 3], [3, 4], [4, 2]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00]> : tensor<5x5xf64>
    %0 = sparse_tensor.convert %cst : tensor<10xf64> to tensor<?xf64, #sparse>
    %1 = sparse_tensor.convert %cst_0 : tensor<5x5xf64> to tensor<?x?xf64, #sparse1>
    %2 = call @vecSelect(%0) : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %3 = call @matUpperTriangle(%1) : (tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1>
    sparse_tensor.print %0 : tensor<?xf64, #sparse>
    sparse_tensor.print %1 : tensor<?x?xf64, #sparse1>
    sparse_tensor.print %2 : tensor<?xf64, #sparse>
    sparse_tensor.print %3 : tensor<?x?xf64, #sparse1>
    bufferization.dealloc_tensor %0 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %1 : tensor<?x?xf64, #sparse1>
    bufferization.dealloc_tensor %2 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %3 : tensor<?x?xf64, #sparse1>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>, sym_name = "vecSelect"}> ({
  ^bb0(%arg4: tensor<?xf64, #sparse>):
    %17 = "arith.constant"() <{value = 0 : index}> : () -> index
    %18 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %19 = "tensor.dim"(%arg4, %17) : (tensor<?xf64, #sparse>, index) -> index
    %20 = "tensor.empty"(%19) : (index) -> tensor<?xf64, #sparse>
    %21 = "linalg.generic"(%arg4, %20) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f64, %arg6: f64):
      %22 = "sparse_tensor.select"(%arg5) ({
      ^bb0(%arg7: f64):
        %23 = "arith.cmpf"(%arg7, %18) <{fastmath = #arith.fastmath<none>, predicate = 3 : i64}> : (f64, f64) -> i1
        "sparse_tensor.yield"(%23) : (i1) -> ()
      }) : (f64) -> f64
      "linalg.yield"(%22) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    "func.return"(%21) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1>, sym_name = "matUpperTriangle"}> ({
  ^bb0(%arg0: tensor<?x?xf64, #sparse1>):
    %7 = "arith.constant"() <{value = 0 : index}> : () -> index
    %8 = "arith.constant"() <{value = 1 : index}> : () -> index
    %9 = "tensor.dim"(%arg0, %7) : (tensor<?x?xf64, #sparse1>, index) -> index
    %10 = "tensor.dim"(%arg0, %8) : (tensor<?x?xf64, #sparse1>, index) -> index
    %11 = "tensor.empty"(%9, %10) : (index, index) -> tensor<?x?xf64, #sparse1>
    %12 = "linalg.generic"(%arg0, %11) <{indexing_maps = [#map1, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg1: f64, %arg2: f64):
      %13 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %14 = "linalg.index"() <{dim = 1 : i64}> : () -> index
      %15 = "sparse_tensor.select"(%arg1) ({
      ^bb0(%arg3: f64):
        %16 = "arith.cmpi"(%14, %13) <{predicate = 8 : i64}> : (index, index) -> i1
        "sparse_tensor.yield"(%16) : (i1) -> ()
      }) : (f64) -> f64
      "linalg.yield"(%15) : (f64) -> ()
    }) : (tensor<?x?xf64, #sparse1>, tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1>
    "func.return"(%12) : (tensor<?x?xf64, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = sparse<[[1], [3], [5], [7], [9]], [1.000000e+00, 2.000000e+00, -4.000000e+00, 0.000000e+00, 5.000000e+00]> : tensor<10xf64>}> : () -> tensor<10xf64>
    %2 = "arith.constant"() <{value = sparse<[[0, 3], [1, 4], [2, 1], [2, 3], [3, 3], [3, 4], [4, 2]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00]> : tensor<5x5xf64>}> : () -> tensor<5x5xf64>
    %3 = "sparse_tensor.convert"(%1) : (tensor<10xf64>) -> tensor<?xf64, #sparse>
    %4 = "sparse_tensor.convert"(%2) : (tensor<5x5xf64>) -> tensor<?x?xf64, #sparse1>
    %5 = "func.call"(%3) <{callee = @vecSelect}> : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %6 = "func.call"(%4) <{callee = @matUpperTriangle}> : (tensor<?x?xf64, #sparse1>) -> tensor<?x?xf64, #sparse1>
    "sparse_tensor.print"(%3) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%4) : (tensor<?x?xf64, #sparse1>) -> ()
    "sparse_tensor.print"(%5) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%6) : (tensor<?x?xf64, #sparse1>) -> ()
    "bufferization.dealloc_tensor"(%3) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%4) : (tensor<?x?xf64, #sparse1>) -> ()
    "bufferization.dealloc_tensor"(%5) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%6) : (tensor<?x?xf64, #sparse1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_5 {
            input: r#"//--------------------------------------------------------------------------------------------------
// WHEN CREATING A NEW TEST, PLEASE JUST COPY & PASTE WITHOUT EDITS.
//
// Set-up that's shared across all tests in this directory. In principle, this
// config could be moved to lit.local.cfg. However, there are downstream users that
// do not use these LIT config files. Hence why this is kept inline.
//
// DEFINE: %{sparsifier_opts} = enable-runtime-library=true
// DEFINE: %{sparsifier_opts_sve} = enable-arm-sve=true %{sparsifier_opts}
// DEFINE: %{compile} = mlir-opt %s --sparsifier="%{sparsifier_opts}"
// DEFINE: %{compile_sve} = mlir-opt %s --sparsifier="%{sparsifier_opts_sve}"
// DEFINE: %{run_libs} = -shared-libs=%mlir_c_runner_utils,%mlir_runner_utils
// DEFINE: %{run_libs_sve} = -shared-libs=%native_mlir_runner_utils,%native_mlir_c_runner_utils
// DEFINE: %{run_opts} = -e main -entry-point-result=void
// DEFINE: %{run} = mlir-runner %{run_opts} %{run_libs}
// DEFINE: %{run_sve} = %mcr_aarch64_cmd --march=aarch64 --mattr="+sve" %{run_opts} %{run_libs_sve}
//
// DEFINE: %{env} =
//--------------------------------------------------------------------------------------------------

//
// Do the same run, but now with direct IR generation.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false
//
// Do the same run, but now with direct IR generation and vectorization.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false vl=2 reassociate-fp-reductions=true enable-index-optimizations=true
//
// Do the same run, but now with direct IR generation and VLA vectorization.

#SortedCOO = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)
}>

#SortedCOOI32 = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton),
  posWidth = 32,
  crdWidth = 32
}>

#CSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed),
  posWidth = 32,
  crdWidth = 32
}>

#BCOO = #sparse_tensor.encoding<{
  map = (d0, d1, d2) -> (d0 : dense, d1 : loose_compressed(nonunique), d2 : singleton)
}>

module {
  //
  // Main driver.
  //
  func.func @main() {
    %c0 = arith.constant 0 : index
    %f0 = arith.constant 0.0 : f64
    %i0 = arith.constant 0 : i32

    //
    // Setup COO.
    //

    %data = arith.constant dense<
       [ 1.0,  2.0,  3.0 ]
    > : tensor<3xf64>

    %pos = arith.constant dense<
       [0, 3]
    > : tensor<2xindex>

    %index = arith.constant dense<
       [[  1,  2],
        [  5,  6],
        [  7,  8]]
    > : tensor<3x2xindex>

    %pos32 = arith.constant dense<
       [0, 3]
    > : tensor<2xi32>

    %index32 = arith.constant dense<
       [[  1,  2],
        [  5,  6],
        [  7,  8]]
    > : tensor<3x2xi32>

    %s4 = sparse_tensor.assemble (%pos, %index), %data : (tensor<2xindex>, tensor<3x2xindex>), tensor<3xf64>
                                          to tensor<10x10xf64, #SortedCOO>
    %s5 = sparse_tensor.assemble (%pos32, %index32), %data : (tensor<2xi32>, tensor<3x2xi32>), tensor<3xf64>
                                          to tensor<10x10xf64, #SortedCOOI32>

    //
    // Setup CSR.
    //

    %csr_data = arith.constant dense<
       [ 1.0,  2.0,  3.0 ]
    > : tensor<3xf64>

    %csr_pos32 = arith.constant dense<
       [0, 1, 3]
    > : tensor<3xi32>

    %csr_index32 = arith.constant dense<
       [1, 0, 1]
    > : tensor<3xi32>
    %csr = sparse_tensor.assemble (%csr_pos32, %csr_index32), %csr_data : (tensor<3xi32>, tensor<3xi32>), tensor<3xf64>
                                           to tensor<2x2xf64, #CSR>

    //
    // Setup BCOO.
    //

    %bdata = arith.constant dense<
       [ 1.0,  2.0,  3.0,  4.0,  5.0 ]
    > : tensor<5xf64>

    %bpos = arith.constant dense<
       [0, 3, 3, 5]
    > : tensor<4xindex>

    %bindex = arith.constant dense<
      [[  1,  2],
       [  5,  6],
       [  7,  8],
       [  2,  3],
       [  4,  2],
       [ 10, 10]]
    > : tensor<6x2xindex>

    %bs = sparse_tensor.assemble (%bpos, %bindex), %bdata :
          (tensor<4xindex>,  tensor<6x2xindex>), tensor<5xf64> to tensor<2x10x10xf64, #BCOO>

    //
    // Verify results.
    //

    //
    //
    sparse_tensor.foreach in %s4 : tensor<10x10xf64, #SortedCOO> do {
      ^bb0(%1: index, %2: index, %v: f64) :
        vector.print %1: index
        vector.print %2: index
        vector.print %v: f64
    }

    //
    //
    sparse_tensor.foreach in %s5 : tensor<10x10xf64, #SortedCOOI32> do {
      ^bb0(%1: index, %2: index, %v: f64) :
        vector.print %1: index
        vector.print %2: index
        vector.print %v: f64
    }

    //
    //
    sparse_tensor.foreach in %csr : tensor<2x2xf64, #CSR> do {
      ^bb0(%1: index, %2: index, %v: f64) :
        vector.print %1: index
        vector.print %2: index
        vector.print %v: f64
    }

    //
    //
    //
    //
    sparse_tensor.foreach in %bs : tensor<2x10x10xf64, #BCOO> do {
      ^bb0(%0: index, %1: index, %2: index, %v: f64) :
        vector.print %0: index
        vector.print %1: index
        vector.print %2: index
        vector.print %v: f64
    }

    //
    // Verify disassemble operations.
    //

    %od = tensor.empty() : tensor<3xf64>
    %op = tensor.empty() : tensor<2xi32>
    %oi = tensor.empty() : tensor<3x2xi32>
    %p, %i, %d, %pl, %il, %dl = sparse_tensor.disassemble %s5 : tensor<10x10xf64, #SortedCOOI32>
                 out_lvls(%op, %oi : tensor<2xi32>, tensor<3x2xi32>)
                 out_vals(%od : tensor<3xf64>)
                 -> (tensor<2xi32>, tensor<3x2xi32>), tensor<3xf64>, (i32, i64), index

    %vd = vector.transfer_read %d[%c0], %f0 : tensor<3xf64>, vector<3xf64>
    vector.print %vd : vector<3xf64>

    %vi = vector.transfer_read %i[%c0, %c0], %i0 : tensor<3x2xi32>, vector<3x2xi32>
    vector.print %vi : vector<3x2xi32>

    vector.print %dl : index

    %d_csr = tensor.empty() : tensor<4xf64>
    %p_csr = tensor.empty() : tensor<3xi32>
    %i_csr = tensor.empty() : tensor<3xi32>
    %rp_csr, %ri_csr, %rd_csr, %lp_csr, %li_csr, %ld_csr = sparse_tensor.disassemble %csr : tensor<2x2xf64, #CSR>
                 out_lvls(%p_csr, %i_csr : tensor<3xi32>, tensor<3xi32>)
                 out_vals(%d_csr : tensor<4xf64>)
                 -> (tensor<3xi32>, tensor<3xi32>), tensor<4xf64>, (i32, i64), index

    %vd_csr = vector.transfer_read %rd_csr[%c0], %f0 : tensor<4xf64>, vector<3xf64>
    vector.print %vd_csr : vector<3xf64>

    vector.print %ld_csr : index

    %bod = tensor.empty() : tensor<6xf64>
    %bop = tensor.empty() : tensor<4xindex>
    %boi = tensor.empty() : tensor<6x2xindex>
    %bp, %bi, %bd, %lp, %li, %ld = sparse_tensor.disassemble %bs : tensor<2x10x10xf64, #BCOO>
                    out_lvls(%bop, %boi : tensor<4xindex>, tensor<6x2xindex>)
                    out_vals(%bod : tensor<6xf64>)
                    -> (tensor<4xindex>, tensor<6x2xindex>), tensor<6xf64>, (i32, tensor<i64>), index

    %vbd = vector.transfer_read %bd[%c0], %f0 : tensor<6xf64>, vector<5xf64>
    vector.print %vbd : vector<5xf64>

    vector.print %ld : index

    %vbi = vector.transfer_read %bi[%c0, %c0], %c0 : tensor<6x2xindex>, vector<6x2xindex>
    vector.print %vbi : vector<6x2xindex>

    %si = tensor.extract %li[] : tensor<i64>
    vector.print %si : i64

    // TODO: This check is no longer needed once the codegen path uses the
    // buffer deallocation pass. "dealloc_tensor" turn into a no-op in the
    // codegen path.
    %has_runtime = sparse_tensor.has_runtime_library
    scf.if %has_runtime {
      // sparse_tensor.assemble copies buffers when running with the runtime
      // library. Deallocations are not needed when running in codegen mode.
      bufferization.dealloc_tensor %s4 : tensor<10x10xf64, #SortedCOO>
      bufferization.dealloc_tensor %s5 : tensor<10x10xf64, #SortedCOOI32>
      bufferization.dealloc_tensor %csr : tensor<2x2xf64, #CSR>
      bufferization.dealloc_tensor %bs : tensor<2x10x10xf64, #BCOO>
    }

    bufferization.dealloc_tensor %li : tensor<i64>
    bufferization.dealloc_tensor %od : tensor<3xf64>
    bufferization.dealloc_tensor %op : tensor<2xi32>
    bufferization.dealloc_tensor %oi : tensor<3x2xi32>
    bufferization.dealloc_tensor %d_csr : tensor<4xf64>
    bufferization.dealloc_tensor %p_csr : tensor<3xi32>
    bufferization.dealloc_tensor %i_csr : tensor<3xi32>
    bufferization.dealloc_tensor %bod : tensor<6xf64>
    bufferization.dealloc_tensor %bop : tensor<4xindex>
    bufferization.dealloc_tensor %boi : tensor<6x2xindex>

    return
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth = 32, crdWidth = 32 }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed), posWidth = 32, crdWidth = 32 }>
#sparse3 = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : dense, d1 : loose_compressed(nonunique), d2 : singleton) }>
module {
  func.func @main() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f64
    %c0_i32 = arith.constant 0 : i32
    %cst_0 = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00]> : tensor<3xf64>
    %cst_1 = arith.constant dense<[0, 3]> : tensor<2xindex>
    %cst_2 = arith.constant dense<[[1, 2], [5, 6], [7, 8]]> : tensor<3x2xindex>
    %cst_3 = arith.constant dense<[0, 3]> : tensor<2xi32>
    %cst_4 = arith.constant dense<[[1, 2], [5, 6], [7, 8]]> : tensor<3x2xi32>
    %0 = sparse_tensor.assemble (%cst_1, %cst_2), %cst_0 : (tensor<2xindex>, tensor<3x2xindex>), tensor<3xf64> to tensor<10x10xf64, #sparse>
    %1 = sparse_tensor.assemble (%cst_3, %cst_4), %cst_0 : (tensor<2xi32>, tensor<3x2xi32>), tensor<3xf64> to tensor<10x10xf64, #sparse1>
    %cst_5 = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00]> : tensor<3xf64>
    %cst_6 = arith.constant dense<[0, 1, 3]> : tensor<3xi32>
    %cst_7 = arith.constant dense<[1, 0, 1]> : tensor<3xi32>
    %2 = sparse_tensor.assemble (%cst_6, %cst_7), %cst_5 : (tensor<3xi32>, tensor<3xi32>), tensor<3xf64> to tensor<2x2xf64, #sparse2>
    %cst_8 = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00]> : tensor<5xf64>
    %cst_9 = arith.constant dense<[0, 3, 3, 5]> : tensor<4xindex>
    %cst_10 = arith.constant dense<[[1, 2], [5, 6], [7, 8], [2, 3], [4, 2], [10, 10]]> : tensor<6x2xindex>
    %3 = sparse_tensor.assemble (%cst_9, %cst_10), %cst_8 : (tensor<4xindex>, tensor<6x2xindex>), tensor<5xf64> to tensor<2x10x10xf64, #sparse3>
    sparse_tensor.foreach in %0 : tensor<10x10xf64, #sparse> do {
    ^bb0(%arg0: index, %arg1: index, %arg2: f64):
      vector.print %arg0 : index
      vector.print %arg1 : index
      vector.print %arg2 : f64
    }
    sparse_tensor.foreach in %1 : tensor<10x10xf64, #sparse1> do {
    ^bb0(%arg0: index, %arg1: index, %arg2: f64):
      vector.print %arg0 : index
      vector.print %arg1 : index
      vector.print %arg2 : f64
    }
    sparse_tensor.foreach in %2 : tensor<2x2xf64, #sparse2> do {
    ^bb0(%arg0: index, %arg1: index, %arg2: f64):
      vector.print %arg0 : index
      vector.print %arg1 : index
      vector.print %arg2 : f64
    }
    sparse_tensor.foreach in %3 : tensor<2x10x10xf64, #sparse3> do {
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: f64):
      vector.print %arg0 : index
      vector.print %arg1 : index
      vector.print %arg2 : index
      vector.print %arg3 : f64
    }
    %4 = tensor.empty() : tensor<3xf64>
    %5 = tensor.empty() : tensor<2xi32>
    %6 = tensor.empty() : tensor<3x2xi32>
    %ret_levels:2, %ret_values, %lvl_lens:2, %val_len = sparse_tensor.disassemble %1 : tensor<10x10xf64, #sparse1> out_lvls(%5, %6 : tensor<2xi32>, tensor<3x2xi32>) out_vals(%4 : tensor<3xf64>) -> (tensor<2xi32>, tensor<3x2xi32>), tensor<3xf64>, (i32, i64), index
    %7 = vector.transfer_read %ret_values[%c0], %cst : tensor<3xf64>, vector<3xf64>
    vector.print %7 : vector<3xf64>
    %8 = vector.transfer_read %ret_levels#1[%c0, %c0], %c0_i32 : tensor<3x2xi32>, vector<3x2xi32>
    vector.print %8 : vector<3x2xi32>
    vector.print %val_len : index
    %9 = tensor.empty() : tensor<4xf64>
    %10 = tensor.empty() : tensor<3xi32>
    %11 = tensor.empty() : tensor<3xi32>
    %ret_levels_11:2, %ret_values_12, %lvl_lens_13:2, %val_len_14 = sparse_tensor.disassemble %2 : tensor<2x2xf64, #sparse2> out_lvls(%10, %11 : tensor<3xi32>, tensor<3xi32>) out_vals(%9 : tensor<4xf64>) -> (tensor<3xi32>, tensor<3xi32>), tensor<4xf64>, (i32, i64), index
    %12 = vector.transfer_read %ret_values_12[%c0], %cst : tensor<4xf64>, vector<3xf64>
    vector.print %12 : vector<3xf64>
    vector.print %val_len_14 : index
    %13 = tensor.empty() : tensor<6xf64>
    %14 = tensor.empty() : tensor<4xindex>
    %15 = tensor.empty() : tensor<6x2xindex>
    %ret_levels_15:2, %ret_values_16, %lvl_lens_17:2, %val_len_18 = sparse_tensor.disassemble %3 : tensor<2x10x10xf64, #sparse3> out_lvls(%14, %15 : tensor<4xindex>, tensor<6x2xindex>) out_vals(%13 : tensor<6xf64>) -> (tensor<4xindex>, tensor<6x2xindex>), tensor<6xf64>, (i32, tensor<i64>), index
    %16 = vector.transfer_read %ret_values_16[%c0], %cst : tensor<6xf64>, vector<5xf64>
    vector.print %16 : vector<5xf64>
    vector.print %val_len_18 : index
    %17 = vector.transfer_read %ret_levels_15#1[%c0, %c0], %c0 : tensor<6x2xindex>, vector<6x2xindex>
    vector.print %17 : vector<6x2xindex>
    %extracted = tensor.extract %lvl_lens_17#1[] : tensor<i64>
    vector.print %extracted : i64
    %18 = sparse_tensor.has_runtime_library
    scf.if %18 {
      bufferization.dealloc_tensor %0 : tensor<10x10xf64, #sparse>
      bufferization.dealloc_tensor %1 : tensor<10x10xf64, #sparse1>
      bufferization.dealloc_tensor %2 : tensor<2x2xf64, #sparse2>
      bufferization.dealloc_tensor %3 : tensor<2x10x10xf64, #sparse3>
    }
    bufferization.dealloc_tensor %lvl_lens_17#1 : tensor<i64>
    bufferization.dealloc_tensor %4 : tensor<3xf64>
    bufferization.dealloc_tensor %5 : tensor<2xi32>
    bufferization.dealloc_tensor %6 : tensor<3x2xi32>
    bufferization.dealloc_tensor %9 : tensor<4xf64>
    bufferization.dealloc_tensor %10 : tensor<3xi32>
    bufferization.dealloc_tensor %11 : tensor<3xi32>
    bufferization.dealloc_tensor %13 : tensor<6xf64>
    bufferization.dealloc_tensor %14 : tensor<4xindex>
    bufferization.dealloc_tensor %15 : tensor<6x2xindex>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth = 32, crdWidth = 32 }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed), posWidth = 32, crdWidth = 32 }>
#sparse3 = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : dense, d1 : loose_compressed(nonunique), d2 : singleton) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00]> : tensor<3xf64>}> : () -> tensor<3xf64>
    %4 = "arith.constant"() <{value = dense<[0, 3]> : tensor<2xindex>}> : () -> tensor<2xindex>
    %5 = "arith.constant"() <{value = dense<[[1, 2], [5, 6], [7, 8]]> : tensor<3x2xindex>}> : () -> tensor<3x2xindex>
    %6 = "arith.constant"() <{value = dense<[0, 3]> : tensor<2xi32>}> : () -> tensor<2xi32>
    %7 = "arith.constant"() <{value = dense<[[1, 2], [5, 6], [7, 8]]> : tensor<3x2xi32>}> : () -> tensor<3x2xi32>
    %8 = "sparse_tensor.assemble"(%4, %5, %3) : (tensor<2xindex>, tensor<3x2xindex>, tensor<3xf64>) -> tensor<10x10xf64, #sparse>
    %9 = "sparse_tensor.assemble"(%6, %7, %3) : (tensor<2xi32>, tensor<3x2xi32>, tensor<3xf64>) -> tensor<10x10xf64, #sparse1>
    %10 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00]> : tensor<3xf64>}> : () -> tensor<3xf64>
    %11 = "arith.constant"() <{value = dense<[0, 1, 3]> : tensor<3xi32>}> : () -> tensor<3xi32>
    %12 = "arith.constant"() <{value = dense<[1, 0, 1]> : tensor<3xi32>}> : () -> tensor<3xi32>
    %13 = "sparse_tensor.assemble"(%11, %12, %10) : (tensor<3xi32>, tensor<3xi32>, tensor<3xf64>) -> tensor<2x2xf64, #sparse2>
    %14 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00]> : tensor<5xf64>}> : () -> tensor<5xf64>
    %15 = "arith.constant"() <{value = dense<[0, 3, 3, 5]> : tensor<4xindex>}> : () -> tensor<4xindex>
    %16 = "arith.constant"() <{value = dense<[[1, 2], [5, 6], [7, 8], [2, 3], [4, 2], [10, 10]]> : tensor<6x2xindex>}> : () -> tensor<6x2xindex>
    %17 = "sparse_tensor.assemble"(%15, %16, %14) : (tensor<4xindex>, tensor<6x2xindex>, tensor<5xf64>) -> tensor<2x10x10xf64, #sparse3>
    "sparse_tensor.foreach"(%8) ({
    ^bb0(%arg10: index, %arg11: index, %arg12: f64):
      "vector.print"(%arg10) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg11) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg12) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<10x10xf64, #sparse>) -> ()
    "sparse_tensor.foreach"(%9) ({
    ^bb0(%arg7: index, %arg8: index, %arg9: f64):
      "vector.print"(%arg7) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg8) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg9) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<10x10xf64, #sparse1>) -> ()
    "sparse_tensor.foreach"(%13) ({
    ^bb0(%arg4: index, %arg5: index, %arg6: f64):
      "vector.print"(%arg4) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg5) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg6) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<2x2xf64, #sparse2>) -> ()
    "sparse_tensor.foreach"(%17) ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: f64):
      "vector.print"(%arg0) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg1) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg2) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "vector.print"(%arg3) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
      "sparse_tensor.yield"() : () -> ()
    }) : (tensor<2x10x10xf64, #sparse3>) -> ()
    %18 = "tensor.empty"() : () -> tensor<3xf64>
    %19 = "tensor.empty"() : () -> tensor<2xi32>
    %20 = "tensor.empty"() : () -> tensor<3x2xi32>
    %21:6 = "sparse_tensor.disassemble"(%9, %19, %20, %18) : (tensor<10x10xf64, #sparse1>, tensor<2xi32>, tensor<3x2xi32>, tensor<3xf64>) -> (tensor<2xi32>, tensor<3x2xi32>, tensor<3xf64>, i32, i64, index)
    %22 = "vector.transfer_read"(%21#2, %0, %1) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (tensor<3xf64>, index, f64) -> vector<3xf64>
    "vector.print"(%22) <{punctuation = #vector.punctuation<newline>}> : (vector<3xf64>) -> ()
    %23 = "vector.transfer_read"(%21#1, %0, %0, %2) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map1}> : (tensor<3x2xi32>, index, index, i32) -> vector<3x2xi32>
    "vector.print"(%23) <{punctuation = #vector.punctuation<newline>}> : (vector<3x2xi32>) -> ()
    "vector.print"(%21#5) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
    %24 = "tensor.empty"() : () -> tensor<4xf64>
    %25 = "tensor.empty"() : () -> tensor<3xi32>
    %26 = "tensor.empty"() : () -> tensor<3xi32>
    %27:6 = "sparse_tensor.disassemble"(%13, %25, %26, %24) : (tensor<2x2xf64, #sparse2>, tensor<3xi32>, tensor<3xi32>, tensor<4xf64>) -> (tensor<3xi32>, tensor<3xi32>, tensor<4xf64>, i32, i64, index)
    %28 = "vector.transfer_read"(%27#2, %0, %1) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (tensor<4xf64>, index, f64) -> vector<3xf64>
    "vector.print"(%28) <{punctuation = #vector.punctuation<newline>}> : (vector<3xf64>) -> ()
    "vector.print"(%27#5) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
    %29 = "tensor.empty"() : () -> tensor<6xf64>
    %30 = "tensor.empty"() : () -> tensor<4xindex>
    %31 = "tensor.empty"() : () -> tensor<6x2xindex>
    %32:6 = "sparse_tensor.disassemble"(%17, %30, %31, %29) : (tensor<2x10x10xf64, #sparse3>, tensor<4xindex>, tensor<6x2xindex>, tensor<6xf64>) -> (tensor<4xindex>, tensor<6x2xindex>, tensor<6xf64>, i32, tensor<i64>, index)
    %33 = "vector.transfer_read"(%32#2, %0, %1) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (tensor<6xf64>, index, f64) -> vector<5xf64>
    "vector.print"(%33) <{punctuation = #vector.punctuation<newline>}> : (vector<5xf64>) -> ()
    "vector.print"(%32#5) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
    %34 = "vector.transfer_read"(%32#1, %0, %0, %0) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map1}> : (tensor<6x2xindex>, index, index, index) -> vector<6x2xindex>
    "vector.print"(%34) <{punctuation = #vector.punctuation<newline>}> : (vector<6x2xindex>) -> ()
    %35 = "tensor.extract"(%32#4) : (tensor<i64>) -> i64
    "vector.print"(%35) <{punctuation = #vector.punctuation<newline>}> : (i64) -> ()
    %36 = "sparse_tensor.has_runtime_library"() : () -> i1
    "scf.if"(%36) ({
      "bufferization.dealloc_tensor"(%8) : (tensor<10x10xf64, #sparse>) -> ()
      "bufferization.dealloc_tensor"(%9) : (tensor<10x10xf64, #sparse1>) -> ()
      "bufferization.dealloc_tensor"(%13) : (tensor<2x2xf64, #sparse2>) -> ()
      "bufferization.dealloc_tensor"(%17) : (tensor<2x10x10xf64, #sparse3>) -> ()
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "bufferization.dealloc_tensor"(%32#4) : (tensor<i64>) -> ()
    "bufferization.dealloc_tensor"(%18) : (tensor<3xf64>) -> ()
    "bufferization.dealloc_tensor"(%19) : (tensor<2xi32>) -> ()
    "bufferization.dealloc_tensor"(%20) : (tensor<3x2xi32>) -> ()
    "bufferization.dealloc_tensor"(%24) : (tensor<4xf64>) -> ()
    "bufferization.dealloc_tensor"(%25) : (tensor<3xi32>) -> ()
    "bufferization.dealloc_tensor"(%26) : (tensor<3xi32>) -> ()
    "bufferization.dealloc_tensor"(%29) : (tensor<6xf64>) -> ()
    "bufferization.dealloc_tensor"(%30) : (tensor<4xindex>) -> ()
    "bufferization.dealloc_tensor"(%31) : (tensor<6x2xindex>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_6 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>


func.func @sparse_coiteration(%sp1 : !sparse_tensor.iter_space<#COO, lvls = 0>,
                              %sp2 : !sparse_tensor.iter_space<#COO, lvls = 1>) -> index {
  %init = arith.constant 0 : index
  %ret = sparse_tensor.coiterate (%sp1, %sp2) at (%coord) iter_args(%arg = %init)
       : (!sparse_tensor.iter_space<#COO, lvls = 0>, !sparse_tensor.iter_space<#COO, lvls = 1>)
       -> index
  case %it1, _ {
    sparse_tensor.yield %arg : index
  }
  return %ret : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_coiteration(%arg0: !sparse_tensor.iter_space<#sparse, lvls = 0>, %arg1: !sparse_tensor.iter_space<#sparse, lvls = 1>) -> index {
    %c0 = arith.constant 0 : index
    %0 = sparse_tensor.coiterate (%arg0, %arg1) at(%arg3) iter_args(%arg2 = %c0) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>) -> index
    case %arg4, _ {
      sparse_tensor.yield %arg2 : index
    }
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>) -> index, sym_name = "sparse_coiteration"}> ({
  ^bb0(%arg0: !sparse_tensor.iter_space<#sparse, lvls = 0>, %arg1: !sparse_tensor.iter_space<#sparse, lvls = 1>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "sparse_tensor.coiterate"(%arg0, %arg1, %0) <{cases = [1], crdUsedLvls = 1 : i64, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: index, %arg3: index, %arg4: !sparse_tensor.iterator<#sparse, lvls = 0>):
      "sparse_tensor.yield"(%arg2) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_7 {
            input: r#"#CSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed)
}>

#CSC = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : dense, d0 : compressed)
}>

#COO = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)
}>

func.func @sparse_new(%arg0: !llvm.ptr) -> tensor<?x?xf32, #CSR> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #CSR>
  return %0 : tensor<?x?xf32, #CSR>
}

func.func @sparse_new_csc(%arg0: !llvm.ptr) -> tensor<?x?xf32, #CSC> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #CSC>
  return %0 : tensor<?x?xf32, #CSC>
}

func.func @sparse_new_coo(%arg0: !llvm.ptr) -> tensor<?x?xf32, #COO> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #COO>
  return %0 : tensor<?x?xf32, #COO>
}

func.func @sparse_out( %arg0: tensor<10x20xf32, #CSR>, %arg1: !llvm.ptr) -> () {
  sparse_tensor.out %arg0, %arg1 : tensor<10x20xf32, #CSR>, !llvm.ptr
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
module {
  func.func @sparse_new(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse>
    return %0 : tensor<?x?xf32, #sparse>
  }
  func.func @sparse_new_csc(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse1> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse1>
    return %0 : tensor<?x?xf32, #sparse1>
  }
  func.func @sparse_new_coo(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse2> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse2>
    return %0 : tensor<?x?xf32, #sparse2>
  }
  func.func @sparse_out(%arg0: tensor<10x20xf32, #sparse>, %arg1: !llvm.ptr) {
    sparse_tensor.out %arg0, %arg1 : tensor<10x20xf32, #sparse>, !llvm.ptr
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse>, sym_name = "sparse_new"}> ({
  ^bb0(%arg4: !llvm.ptr):
    %2 = "sparse_tensor.new"(%arg4) : (!llvm.ptr) -> tensor<?x?xf32, #sparse>
    "func.return"(%2) : (tensor<?x?xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse1>, sym_name = "sparse_new_csc"}> ({
  ^bb0(%arg3: !llvm.ptr):
    %1 = "sparse_tensor.new"(%arg3) : (!llvm.ptr) -> tensor<?x?xf32, #sparse1>
    "func.return"(%1) : (tensor<?x?xf32, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse2>, sym_name = "sparse_new_coo"}> ({
  ^bb0(%arg2: !llvm.ptr):
    %0 = "sparse_tensor.new"(%arg2) : (!llvm.ptr) -> tensor<?x?xf32, #sparse2>
    "func.return"(%0) : (tensor<?x?xf32, #sparse2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<10x20xf32, #sparse>, !llvm.ptr) -> (), sym_name = "sparse_out"}> ({
  ^bb0(%arg0: tensor<10x20xf32, #sparse>, %arg1: !llvm.ptr):
    "sparse_tensor.out"(%arg0, %arg1) : (tensor<10x20xf32, #sparse>, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_8 {
            input: r#"func.func @sparse_push_back(%arg0: index, %arg1: memref<?xf64>, %arg2: f64) -> (memref<?xf64>, index) {
  %0:2 = sparse_tensor.push_back %arg0, %arg1, %arg2 : index, memref<?xf64>, f64
  return %0#0, %0#1 : memref<?xf64>, index
}
"#,
            custom: r#"module {
  func.func @sparse_push_back(%arg0: index, %arg1: memref<?xf64>, %arg2: f64) -> (memref<?xf64>, index) {
    %outBuffer, %newSize = sparse_tensor.push_back %arg0, %arg1, %arg2 : index, memref<?xf64>, f64
    return %outBuffer, %newSize : memref<?xf64>, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xf64>, f64) -> (memref<?xf64>, index), sym_name = "sparse_push_back"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xf64>, %arg2: f64):
    %0:2 = "sparse_tensor.push_back"(%arg0, %arg1, %arg2) : (index, memref<?xf64>, f64) -> (memref<?xf64>, index)
    "func.return"(%0#0, %0#1) : (memref<?xf64>, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_9 {
            input: r#"#ID_MAP = affine_map<(i,j) -> (i,j)>

func.func @sparse_sort_coo(%arg0: index, %arg1: memref<?xindex>) -> (memref<?xindex>) {
  sparse_tensor.sort hybrid_quick_sort %arg0, %arg1 {perm_map = #ID_MAP, ny = 1 : index}: memref<?xindex>
  return %arg1 : memref<?xindex>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @sparse_sort_coo(%arg0: index, %arg1: memref<?xindex>) -> memref<?xindex> {
    sparse_tensor.sort hybrid_quick_sort %arg0, %arg1 {ny = 1 : index, perm_map = #map} : memref<?xindex>
    return %arg1 : memref<?xindex>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xindex>) -> memref<?xindex>, sym_name = "sparse_sort_coo"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xindex>):
    "sparse_tensor.sort"(%arg0, %arg1) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm hybrid_quick_sort>, ny = 1 : index, perm_map = #map}> : (index, memref<?xindex>) -> ()
    "func.return"(%arg1) : (memref<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_10 {
            input: r#"#CSR_SLICE = #sparse_tensor.encoding<{
  map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed)
}>

func.func @sparse_slice_offset(%arg0: tensor<2x8xf64, #CSR_SLICE>) -> index {
  %0 = sparse_tensor.slice.offset %arg0 at 1 : tensor<2x8xf64, #CSR_SLICE>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_slice_offset(%arg0: tensor<2x8xf64, #sparse>) -> index {
    %0 = sparse_tensor.slice.offset %arg0 at 1 : tensor<2x8xf64, #sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x8xf64, #sparse>) -> index, sym_name = "sparse_slice_offset"}> ({
  ^bb0(%arg0: tensor<2x8xf64, #sparse>):
    %0 = "sparse_tensor.slice.offset"(%arg0) <{dim = 1 : index}> : (tensor<2x8xf64, #sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_11 {
            input: r#"#CSR_SLICE = #sparse_tensor.encoding<{
  map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed)
}>

func.func @sparse_slice_stride(%arg0: tensor<2x8xf64, #CSR_SLICE>) -> index {
  %0 = sparse_tensor.slice.stride %arg0 at 1 : tensor<2x8xf64, #CSR_SLICE>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_slice_stride(%arg0: tensor<2x8xf64, #sparse>) -> index {
    %0 = sparse_tensor.slice.stride %arg0 at 1 : tensor<2x8xf64, #sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x8xf64, #sparse>) -> index, sym_name = "sparse_slice_stride"}> ({
  ^bb0(%arg0: tensor<2x8xf64, #sparse>):
    %0 = "sparse_tensor.slice.stride"(%arg0) <{dim = 1 : index}> : (tensor<2x8xf64, #sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_tensor_dialect_cover_12 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>

func.func @sparse_extract_value(%sp : tensor<4x8xf32, #COO>, %it1 : !sparse_tensor.iterator<#COO, lvls = 1>) -> f32 {
  %f = sparse_tensor.extract_value %sp at %it1 : tensor<4x8xf32, #COO>, !sparse_tensor.iterator<#COO, lvls = 1>
  return %f : f32
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_extract_value(%arg0: tensor<4x8xf32, #sparse>, %arg1: !sparse_tensor.iterator<#sparse, lvls = 1>) -> f32 {
    %0 = sparse_tensor.extract_value %arg0 at %arg1 : tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 1>
    return %0 : f32
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 1>) -> f32, sym_name = "sparse_extract_value"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: !sparse_tensor.iterator<#sparse, lvls = 1>):
    %0 = "sparse_tensor.extract_value"(%arg0, %arg1) : (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 1>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify sparse_tensor_rule_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, index, index) -> index, sym_name = "sparse_iterate"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = "sparse_tensor.iterate"(%0, %arg1) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: !sparse_tensor.iterator<#sparse, lvls = 0>):
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'sparse_tensor.iterate' op expects a non-empty block"#,
        }
        reject_verify sparse_tensor_rule_cover_1 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, index, index) -> index, sym_name = "sparse_iterate"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    "sparse_tensor.yield"(%arg3) : (index) -> ()
    %1 = "sparse_tensor.iterate"(%0, %arg1) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: !sparse_tensor.iterator<#sparse, lvls = 0>):
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'sparse_tensor.yield' op expects parent op to be one of 'sparse_tensor.binary, sparse_tensor.unary, sparse_tensor.reduce, sparse_tensor.select, sparse_tensor.foreach, sparse_tensor.iterate, sparse_tensor.coiterate'"#,
        }
    }
}
