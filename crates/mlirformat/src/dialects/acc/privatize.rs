#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.privatize`: Create a handle for privatized storage along parallel dimensions
///
/// Introduces a privatization handle for storage that varies across the active
/// parallel dimensions (for example OpenACC `private` / `firstprivate` after
/// recipe materialization). The handle type is `acc.private_type<T>` where
/// `T` is the logical storage type (commonly a `memref`).
///
/// Optional `index` operands supply dynamic sizes when the privatized shape
/// depends on SSA values (for example `memref<?xi32>` row lengths).
///
/// The optional `acc.par_dims` attribute records which GPU parallel dimensions
/// participate in the privatization.
#[mlir::op(
    "acc.privatize",
    format = "(`(` $dynamicSizes^ `)`)? (`[` qualified($par_dims)^ `]`)? attr-dict `:` functional-type($dynamicSizes, $result)",
    results(result),
    types(
        "dynamicSizes" = Tp::Index,
        "result" = Tp::Dialect("acc.private_type")
    )
)]
pub struct PrivatizeOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[attr(dialect = "acc.par_dims")]
    pub par_dims: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    #[dtype(strip = "acc.private_type")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept privatize_accept_0 {
            input: r#"func.func @unwrap_private_to_byte_memref() {
  %h = acc.privatize : () -> !acc.private_type<memref<f64>>
  %storage = acc.unwrap_private %h : !acc.private_type<memref<f64>> to memref<?xi8>
  return
}
"#,
            custom: r#"module {
  func.func @unwrap_private_to_byte_memref() {
    %0 = acc.privatize : () -> !acc.private_type<memref<f64>>
    %1 = acc.unwrap_private %0 : !acc.private_type<memref<f64>> to memref<?xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unwrap_private_to_byte_memref"}> ({
    %0 = "acc.privatize"() : () -> !acc.private_type<memref<f64>>
    %1 = "acc.unwrap_private"(%0) : (!acc.private_type<memref<f64>>) -> memref<?xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept privatize_accept_1 {
            input: r#"func.func @unwrap_private_to_memref() {
  %h = acc.privatize : () -> !acc.private_type<memref<i32>>
  %m = acc.unwrap_private %h : !acc.private_type<memref<i32>> to memref<i32>
  %z = arith.constant 0 : i32
  memref.store %z, %m[] : memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @unwrap_private_to_memref() {
    %0 = acc.privatize : () -> !acc.private_type<memref<i32>>
    %1 = acc.unwrap_private %0 : !acc.private_type<memref<i32>> to memref<i32>
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %1[] : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unwrap_private_to_memref"}> ({
    %0 = "acc.privatize"() : () -> !acc.private_type<memref<i32>>
    %1 = "acc.unwrap_private"(%0) : (!acc.private_type<memref<i32>>) -> memref<i32>
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "memref.store"(%2, %1) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept privatize_accept_2 {
            input: r#"func.func @privatize_static_scalar() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c128 = arith.constant 128 : index
  %h = acc.privatize : () -> !acc.private_type<memref<f32>>
  scf.parallel (%tx) = (%c0) to (%c128) step (%c1) {
    %loc = acc.private_local %h : (!acc.private_type<memref<f32>>) -> memref<f32>
    %z = arith.constant 0.0 : f32
    memref.store %z, %loc[] : memref<f32>
    scf.reduce
  } {acc.par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @privatize_static_scalar() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c128 = arith.constant 128 : index
    %0 = acc.privatize : () -> !acc.private_type<memref<f32>>
    scf.parallel (%arg0) = (%c0) to (%c128) step (%c1) {
      %1 = acc.private_local %0 : (!acc.private_type<memref<f32>>) -> memref<f32>
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %1[] : memref<f32>
      scf.reduce 
    } {acc.par_dims = #acc<par_dims[thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "privatize_static_scalar"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 128 : index}> : () -> index
    %3 = "acc.privatize"() : () -> !acc.private_type<memref<f32>>
    "scf.parallel"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg0: index):
      %4 = "acc.private_local"(%3) : (!acc.private_type<memref<f32>>) -> memref<f32>
      %5 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%5, %4) : (f32, memref<f32>) -> ()
      "scf.reduce"() : () -> ()
    }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept privatize_cover_0 {
            input: r#"func.func @privatize_dynamic_row(%n : index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c32 = arith.constant 32 : index
  %h = acc.privatize(%n) : (index) -> !acc.private_type<memref<?xf32>>
  scf.parallel (%tx) = (%c0) to (%c32) step (%c1) {
    %row = acc.private_local %h : (!acc.private_type<memref<?xf32>>) -> memref<?xf32>
    %c0_f32 = arith.constant 0.0 : f32
    memref.store %c0_f32, %row[%c0] : memref<?xf32>
    scf.reduce
  } {acc.par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @privatize_dynamic_row(%arg0: index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %0 = acc.privatize(%arg0) : (index) -> !acc.private_type<memref<?xf32>>
    scf.parallel (%arg1) = (%c0) to (%c32) step (%c1) {
      %1 = acc.private_local %0 : (!acc.private_type<memref<?xf32>>) -> memref<?xf32>
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %1[%c0] : memref<?xf32>
      scf.reduce 
    } {acc.par_dims = #acc<par_dims[thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "privatize_dynamic_row"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 32 : index}> : () -> index
    %3 = "acc.privatize"(%arg0) : (index) -> !acc.private_type<memref<?xf32>>
    "scf.parallel"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg1: index):
      %4 = "acc.private_local"(%3) : (!acc.private_type<memref<?xf32>>) -> memref<?xf32>
      %5 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%5, %4, %0) : (f32, memref<?xf32>, index) -> ()
      "scf.reduce"() : () -> ()
    }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept privatize_cover_1 {
            input: r#"func.func @privatize_with_par_dims_attr() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c8 = arith.constant 8 : index
  %c128 = arith.constant 128 : index
  %h = acc.privatize [#acc<par_dims[block_x, thread_x]>] : () -> !acc.private_type<memref<i32>>
  scf.parallel (%bx, %tx) = (%c0, %c0) to (%c8, %c128) step (%c1, %c1) {
    %loc = acc.private_local %h : (!acc.private_type<memref<i32>>) -> memref<i32>
    %z = arith.constant 0 : i32
    memref.store %z, %loc[] : memref<i32>
    scf.reduce
  } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @privatize_with_par_dims_attr() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c128 = arith.constant 128 : index
    %0 = acc.privatize [#acc<par_dims[block_x, thread_x]>] : () -> !acc.private_type<memref<i32>>
    scf.parallel (%arg0, %arg1) = (%c0, %c0) to (%c8, %c128) step (%c1, %c1) {
      %1 = acc.private_local %0 : (!acc.private_type<memref<i32>>) -> memref<i32>
      %c0_i32 = arith.constant 0 : i32
      memref.store %c0_i32, %1[] : memref<i32>
      scf.reduce 
    } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "privatize_with_par_dims_attr"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 128 : index}> : () -> index
    %4 = "acc.privatize"() <{par_dims = #acc<par_dims[block_x, thread_x]>}> : () -> !acc.private_type<memref<i32>>
    "scf.parallel"(%0, %0, %2, %3, %1, %1) <{operandSegmentSizes = array<i32: 2, 2, 2, 0>}> ({
    ^bb0(%arg0: index, %arg1: index):
      %5 = "acc.private_local"(%4) : (!acc.private_type<memref<i32>>) -> memref<i32>
      %6 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      "memref.store"(%6, %5) : (i32, memref<i32>) -> ()
      "scf.reduce"() : () -> ()
    }) {acc.par_dims = #acc<par_dims[block_x, thread_x]>} : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
