#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.constant`: Defines a constant of LLVM type.
///
/// Unlike LLVM IR, MLIR does not have first-class constant values. Therefore,
/// all constants must be created as SSA values before being used in other
/// operations. `llvm.mlir.constant` creates such values for scalars, vectors,
/// strings, structs, and array of structs. It has a mandatory `value` attribute
/// whose type depends on the type of the constant value. The type of the constant
/// value must correspond to the attribute type converted to LLVM IR type.
///
/// When creating constant scalars, the `value` attribute must be either an
/// integer attribute or a floating point attribute. The type of the attribute
/// may be omitted for `i64` and `f64` types that are implied.
///
/// When creating constant vectors, the `value` attribute must be either an
/// array attribute, a dense attribute, or a sparse attribute that contains
/// integers or floats. The number of elements in the result vector must match
/// the number of elements in the attribute.
///
/// When creating constant strings, the `value` attribute must be a string
/// attribute. The type of the constant must be an LLVM array of `i8`s, and the
/// length of the array must match the length of the attribute.
///
/// When creating constant structs, the `value` attribute must be an array
/// attribute that contains integers or floats. The type of the constant must be
/// an LLVM struct type. The number of fields in the struct must match the
/// number of elements in the attribute, and the type of each LLVM struct field
/// must correspond to the type of the corresponding attribute element converted
/// to LLVM IR.
///
/// When creating an array of structs, the `value` attribute must be an array
/// attribute, itself containing zero, or undef, or array attributes for each
/// potential nested array type, and the elements of the leaf array attributes
/// for must match the struct element types or be zero or undef attributes.
///
/// Examples:
///
/// ```mlir
/// // Integer constant, internal i32 is mandatory
/// %0 = llvm.mlir.constant(42 : i32) : i32
///
/// // It's okay to omit i64.
/// %1 = llvm.mlir.constant(42) : i64
///
/// // Floating point constant.
/// %2 = llvm.mlir.constant(42.0 : f32) : f32
///
/// // Splat dense vector constant.
/// %3 = llvm.mlir.constant(dense<1.0> : vector<4xf32>) : vector<4xf32>
/// ```
#[mlir::op(
    "llvm.mlir.constant",
    format = "`(` $value `)` attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects()
)]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_constant_accept_0 {
            input: r#"llvm.func @constant_bf16() -> bf16 {
  %0 = llvm.mlir.constant(1.000000e+01 : bf16) : bf16
  llvm.return %0 : bf16
}
"#,
            custom: r#"module {
  llvm.func @constant_bf16() -> bf16 {
    %0 = llvm.mlir.constant(1.000000e+01 : bf16) : bf16
    llvm.return %0 : bf16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<bf16 ()>, linkage = #llvm.linkage<external>, sym_name = "constant_bf16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+01 : bf16}> : () -> bf16
    "llvm.return"(%0) : (bf16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_constant_accept_1 {
            input: r#"llvm.func @or_basic() -> i32 {
  %0 = llvm.mlir.constant(5 : i32) : i32
  %1 = llvm.mlir.constant(9 : i32) : i32
  %2 = llvm.or %0, %1 : i32
  llvm.return %2 : i32
}
"#,
            custom: r#"module {
  llvm.func @or_basic() -> i32 {
    %0 = llvm.mlir.constant(5 : i32) : i32
    %1 = llvm.mlir.constant(9 : i32) : i32
    %2 = llvm.or %0, %1 : i32
    llvm.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "or_basic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 9 : i32}> : () -> i32
    %2 = "llvm.or"(%0, %1) : (i32, i32) -> i32
    "llvm.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_constant_accept_2 {
            input: r#"llvm.func @llvm_constant() -> i32 {
  %0 = llvm.mlir.constant(40 : i32) : i32
  %1 = llvm.mlir.constant(42 : i32) : i32
  %2 = arith.addi %0, %1 : i32
  llvm.return %2 : i32
}
"#,
            custom: r#"module {
  llvm.func @llvm_constant() -> i32 {
    %0 = llvm.mlir.constant(40 : i32) : i32
    %1 = llvm.mlir.constant(42 : i32) : i32
    %2 = arith.addi %0, %1 : i32
    llvm.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_constant", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 40 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %2 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "llvm.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
