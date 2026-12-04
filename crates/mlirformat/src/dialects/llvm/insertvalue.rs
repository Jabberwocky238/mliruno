#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.insertvalue`: Insert a value into an LLVM struct.
#[mlir::op(
    "llvm.insertvalue",
    format = "$value `,` $container `` $position attr-dict `:` type($container) custom<InsertExtractValueElementType>(type($value), ref(type($container)), ref($position))",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("position" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    types(
        "container" = Tp::Or(&[
            Tp::Dialect("llvm.struct"),
            Tp::Dialect("llvm.array")
        ]),
        "res" = Tp::Or(&[
            Tp::Dialect("llvm.struct"),
            Tp::Dialect("llvm.array")
        ])
    ),
    matches("all of {container, res} have same type" = Same(
        What::Type,
        &[
            "container",
            "res"
        ]
    ))
)]
pub struct InsertValueOp<'a> {
    #[slot(res)]
    pub container: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'a>,
    #[dtype(field = res)]
    pub value_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insertvalue_accept_0 {
            input: r#"llvm.func @fold_unrelated_extractvalue(%arr: !llvm.array<4 x f32>) -> f32 {
  %f0 = arith.constant 0.0 : f32
  %2 = llvm.insertvalue %f0, %arr[0] : !llvm.array<4 x f32>
  %3 = llvm.extractvalue %2[1] : !llvm.array<4 x f32>
  llvm.return %3 : f32
}
"#,
            custom: r#"module {
  llvm.func @fold_unrelated_extractvalue(%arg0: !llvm.array<4 x f32>) -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = llvm.insertvalue %cst, %arg0[0] : !llvm.array<4 x f32> 
    %1 = llvm.extractvalue %0[1] : !llvm.array<4 x f32> 
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (array<4 x f32>)>, linkage = #llvm.linkage<external>, sym_name = "fold_unrelated_extractvalue", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.array<4 x f32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "llvm.insertvalue"(%arg0, %0) <{position = array<i64: 0>}> : (!llvm.array<4 x f32>, f32) -> !llvm.array<4 x f32>
    %2 = "llvm.extractvalue"(%1) <{position = array<i64: 1>}> : (!llvm.array<4 x f32>) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insertvalue_accept_1 {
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
        accept insertvalue_accept_2 {
            input: r#"llvm.func @fold_nested_extractvalue(%arg1: i32, %arg2: i32) -> i32 {
  %0 = llvm.mlir.undef : !llvm.struct<(struct<(i32, i32)>, i32)>
  %1 = llvm.insertvalue %arg1, %0[0, 0] : !llvm.struct<(struct<(i32, i32)>, i32)>
  %2 = llvm.insertvalue %arg2, %1[0, 1] : !llvm.struct<(struct<(i32, i32)>, i32)>
  %3 = llvm.extractvalue %2[0, 0] : !llvm.struct<(struct<(i32, i32)>, i32)>
  llvm.return %3 : i32
}
"#,
            custom: r#"module {
  llvm.func @fold_nested_extractvalue(%arg0: i32, %arg1: i32) -> i32 {
    %0 = llvm.mlir.undef : !llvm.struct<(struct<(i32, i32)>, i32)>
    %1 = llvm.insertvalue %arg0, %0[0, 0] : !llvm.struct<(struct<(i32, i32)>, i32)> 
    %2 = llvm.insertvalue %arg1, %1[0, 1] : !llvm.struct<(struct<(i32, i32)>, i32)> 
    %3 = llvm.extractvalue %2[0, 0] : !llvm.struct<(struct<(i32, i32)>, i32)> 
    llvm.return %3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "fold_nested_extractvalue", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.mlir.undef"() : () -> !llvm.struct<(struct<(i32, i32)>, i32)>
    %1 = "llvm.insertvalue"(%0, %arg0) <{position = array<i64: 0, 0>}> : (!llvm.struct<(struct<(i32, i32)>, i32)>, i32) -> !llvm.struct<(struct<(i32, i32)>, i32)>
    %2 = "llvm.insertvalue"(%1, %arg1) <{position = array<i64: 0, 1>}> : (!llvm.struct<(struct<(i32, i32)>, i32)>, i32) -> !llvm.struct<(struct<(i32, i32)>, i32)>
    %3 = "llvm.extractvalue"(%2) <{position = array<i64: 0, 0>}> : (!llvm.struct<(struct<(i32, i32)>, i32)>) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
