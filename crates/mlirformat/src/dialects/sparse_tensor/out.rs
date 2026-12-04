#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.out`: Outputs a sparse tensor to the given destination
///
/// Outputs the contents of a sparse tensor to the destination defined by an
/// opaque pointer provided by `dest`. For targets that have access to a file
/// system, for example, this pointer may specify a filename (or file) for output.
/// The form of the operation is kept deliberately very general to allow for
/// alternative implementations in the future, such as sending the contents to
/// a buffer defined by a pointer.
///
/// Note that this operation is "impure" in the sense that its behavior
/// is solely defined by side-effects and not SSA values.
///
/// Example:
///
/// ```mlir
/// sparse_tensor.out %t, %dest : tensor<1024x1024xf64, #CSR>, !Dest
/// ```
#[mlir::op(
    "sparse_tensor.out",
    format = "$tensor `,` $dest attr-dict `:` type($tensor) `,` type($dest)",
    kinds(operands = [
        K::Tensor,
        K::Any
    ]),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::Not(&Tp::Token)
    )
)]
pub struct OutOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    pub tensor_ty: Type<'a>,
    pub dest_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept out_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_out(%arg0: tensor<?x?xf64, #SparseMatrix>, %arg1: !llvm.ptr) {
  sparse_tensor.out %arg0, %arg1 : tensor<?x?xf64, #SparseMatrix>, !llvm.ptr
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @sparse_out(%arg0: tensor<?x?xf64, #sparse>, %arg1: !llvm.ptr) {
    sparse_tensor.out %arg0, %arg1 : tensor<?x?xf64, #sparse>, !llvm.ptr
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse>, !llvm.ptr) -> (), sym_name = "sparse_out"}> ({
  ^bb0(%arg0: tensor<?x?xf64, #sparse>, %arg1: !llvm.ptr):
    "sparse_tensor.out"(%arg0, %arg1) : (tensor<?x?xf64, #sparse>, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept out_accept_1 {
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
    }
}
