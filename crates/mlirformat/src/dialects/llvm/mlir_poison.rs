#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.poison`: Creates a poison value of LLVM dialect type.
///
/// Unlike LLVM IR, MLIR does not have first-class poison values. Such values
/// must be created as SSA values using `llvm.mlir.poison`. This operation has
/// no operands or attributes. It creates a poison value of the specified LLVM
/// IR dialect type.
///
/// Example:
///
/// ```mlir
/// // Create a poison value for a structure with a 32-bit integer followed
/// // by a float.
/// %0 = llvm.mlir.poison : !llvm.struct<(i32, f32)>
/// ```
#[mlir::op(
    "llvm.mlir.poison",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects()
)]
pub struct PoisonOp<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_poison_accept_0 {
            input: r#"llvm.func @poison() {
  %poison1 = llvm.mlir.poison : i32
  %poison2 = llvm.mlir.poison : i32
  llvm.call @foo(%poison1, %poison2) : (i32, i32) -> ()
  llvm.return
}

llvm.func @foo(i32, i32)
"#,
            custom: r#"module {
  llvm.func @poison() {
    %0 = llvm.mlir.poison : i32
    %1 = llvm.mlir.poison : i32
    llvm.call @foo(%0, %1) : (i32, i32) -> ()
    llvm.return
  }
  llvm.func @foo(i32, i32)
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "poison", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.poison"() : () -> i32
    %1 = "llvm.mlir.poison"() : () -> i32
    "llvm.call"(%0, %1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_poison_accept_1 {
            input: r#"llvm.func @use_array(!llvm.array<8 x f32>)

llvm.func @fold_poison() -> f32 {
  %0 = llvm.mlir.poison : !llvm.array<2 x !llvm.array<8 x f32>>

  %1 = llvm.extractvalue %0[1] : !llvm.array<2 x !llvm.array<8 x f32>>
  llvm.call @use_array(%1) : (!llvm.array<8 x f32>) -> ()

  %2 = llvm.extractvalue %0[1, 1] : !llvm.array<2 x !llvm.array<8 x f32>>
  llvm.return %2 : f32
}
"#,
            custom: r#"module {
  llvm.func @use_array(!llvm.array<8 x f32>)
  llvm.func @fold_poison() -> f32 {
    %0 = llvm.mlir.poison : !llvm.array<2 x array<8 x f32>>
    %1 = llvm.extractvalue %0[1] : !llvm.array<2 x array<8 x f32>> 
    llvm.call @use_array(%1) : (!llvm.array<8 x f32>) -> ()
    %2 = llvm.extractvalue %0[1, 1] : !llvm.array<2 x array<8 x f32>> 
    llvm.return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (array<8 x f32>)>, linkage = #llvm.linkage<external>, sym_name = "use_array", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_poison", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.poison"() : () -> !llvm.array<2 x array<8 x f32>>
    %1 = "llvm.extractvalue"(%0) <{position = array<i64: 1>}> : (!llvm.array<2 x array<8 x f32>>) -> !llvm.array<8 x f32>
    "llvm.call"(%1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @use_array, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.array<8 x f32>) -> ()
    %2 = "llvm.extractvalue"(%0) <{position = array<i64: 1, 1>}> : (!llvm.array<2 x array<8 x f32>>) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_poison_accept_2 {
            input: r#"gpu.module @xevm_module{
  gpu.func @scatter_ops_scf_non_yield(%src: memref<256xf16>) {
    %pred = llvm.mlir.poison : i1
    %1 = arith.constant dense<1>: vector<16xi1>
    %offset = arith.constant dense<12> : vector<16xindex>
    scf.if %pred  {
      %3 = xegpu.load %src[%offset], %1 <{chunk_size=8}> {
        layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2]>
      } : memref<256xf16>, vector<16xindex>, vector<16xi1> -> vector<16x8xf16>
      xegpu.store %3, %src[%offset], %1 <{chunk_size=8}> {layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2]>} : vector<16x8xf16>, memref<256xf16>, vector<16xindex>, vector<16xi1>
    }
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @xevm_module {
    gpu.func @scatter_ops_scf_non_yield(%arg0: memref<256xf16>) {
      %0 = llvm.mlir.poison : i1
      %cst = arith.constant dense<true> : vector<16xi1>
      %cst_0 = arith.constant dense<12> : vector<16xindex>
      scf.if %0 {
        %1 = xegpu.load %arg0[%cst_0], %cst <{chunk_size = 8 : i64, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2]>}> : memref<256xf16>, vector<16xindex>, vector<16xi1> -> vector<16x8xf16>
        xegpu.store %1, %arg0[%cst_0], %cst <{chunk_size = 8 : i64, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2]>}> : vector<16x8xf16>, memref<256xf16>, vector<16xindex>, vector<16xi1>
      }
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (memref<256xf16>) -> ()}> ({
    ^bb0(%arg0: memref<256xf16>):
      %0 = "llvm.mlir.poison"() : () -> i1
      %1 = "arith.constant"() <{value = dense<true> : vector<16xi1>}> : () -> vector<16xi1>
      %2 = "arith.constant"() <{value = dense<12> : vector<16xindex>}> : () -> vector<16xindex>
      "scf.if"(%0) ({
        %3 = "xegpu.load"(%arg0, %2, %1) <{chunk_size = 8 : i64, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2]>}> : (memref<256xf16>, vector<16xindex>, vector<16xi1>) -> vector<16x8xf16>
        "xegpu.store"(%3, %arg0, %2, %1) <{chunk_size = 8 : i64, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2]>}> : (vector<16x8xf16>, memref<256xf16>, vector<16xindex>, vector<16xi1>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scatter_ops_scf_non_yield"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
