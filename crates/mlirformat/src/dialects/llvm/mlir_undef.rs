#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.undef`: Creates an undefined value of LLVM dialect type.
///
/// Unlike LLVM IR, MLIR does not have first-class undefined values. Such values
/// must be created as SSA values using `llvm.mlir.undef`. This operation has no
/// operands or attributes. It creates an undefined value of the specified LLVM
/// IR dialect type.
///
/// Example:
///
/// ```mlir
/// // Create a structure with a 32-bit integer followed by a float.
/// %0 = llvm.mlir.undef : !llvm.struct<(i32, f32)>
/// ```
#[mlir::op(
    "llvm.mlir.undef",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects()
)]
pub struct UndefOp<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_undef_accept_0 {
            input: r#"llvm.func @undef() {
  %undef1 = llvm.mlir.undef : i32
  %undef2 = llvm.mlir.undef : i32
  llvm.call @foo(%undef1, %undef2) : (i32, i32) -> ()
  llvm.return
}

llvm.func @foo(i32, i32)
"#,
            custom: r#"module {
  llvm.func @undef() {
    %0 = llvm.mlir.undef : i32
    %1 = llvm.mlir.undef : i32
    llvm.call @foo(%0, %1) : (i32, i32) -> ()
    llvm.return
  }
  llvm.func @foo(i32, i32)
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "undef", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.undef"() : () -> i32
    %1 = "llvm.mlir.undef"() : () -> i32
    "llvm.call"(%0, %1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_undef_accept_1 {
            input: r#"func.func @negative_insert_llvm_undef(%arg0: i8) -> vector<4xi8> {
  %0 = llvm.mlir.undef : vector<4xi8>
  %1 = vector.insert %arg0, %0 [0] : i8 into vector<4xi8>
  return %1 : vector<4xi8>
}
"#,
            custom: r#"module {
  func.func @negative_insert_llvm_undef(%arg0: i8) -> vector<4xi8> {
    %0 = llvm.mlir.undef : vector<4xi8>
    %1 = vector.insert %arg0, %0 [0] : i8 into vector<4xi8>
    return %1 : vector<4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> vector<4xi8>, sym_name = "negative_insert_llvm_undef"}> ({
  ^bb0(%arg0: i8):
    %0 = "llvm.mlir.undef"() : () -> vector<4xi8>
    %1 = "vector.insert"(%arg0, %0) <{static_position = array<i64: 0>}> : (i8, vector<4xi8>) -> vector<4xi8>
    "func.return"(%1) : (vector<4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_undef_accept_2 {
            input: r#"llvm.func @fold_zero() -> i32 {
  %0 = llvm.mlir.zero : !llvm.struct<(i16, i32)>

  %1 = llvm.mlir.undef : !llvm.array<2 x !llvm.struct<(i16, i32)>>
  %2 = llvm.insertvalue %0, %1[0] : !llvm.array<2 x !llvm.struct<(i16, i32)>>
  %3 = llvm.extractvalue %2[0, 1] : !llvm.array<2 x !llvm.struct<(i16, i32)>>
  llvm.return %3 : i32
}
"#,
            custom: r#"module {
  llvm.func @fold_zero() -> i32 {
    %0 = llvm.mlir.zero : !llvm.struct<(i16, i32)>
    %1 = llvm.mlir.undef : !llvm.array<2 x struct<(i16, i32)>>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.array<2 x struct<(i16, i32)>> 
    %3 = llvm.extractvalue %2[0, 1] : !llvm.array<2 x struct<(i16, i32)>> 
    llvm.return %3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_zero", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.struct<(i16, i32)>
    %1 = "llvm.mlir.undef"() : () -> !llvm.array<2 x struct<(i16, i32)>>
    %2 = "llvm.insertvalue"(%1, %0) <{position = array<i64: 0>}> : (!llvm.array<2 x struct<(i16, i32)>>, !llvm.struct<(i16, i32)>) -> !llvm.array<2 x struct<(i16, i32)>>
    %3 = "llvm.extractvalue"(%2) <{position = array<i64: 0, 1>}> : (!llvm.array<2 x struct<(i16, i32)>>) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
