#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.extractvalue`: Extract a value from an LLVM struct.
#[mlir::op(
    "llvm.extractvalue",
    format = "$container `` $position attr-dict `:` type($container) custom<InsertExtractValueElementType>(type($res), ref(type($container)), ref($position))",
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
    types("container" = Tp::Or(&[
        Tp::Dialect("llvm.struct"),
        Tp::Dialect("llvm.array")
    ]))
)]
pub struct ExtractValueOp<'a> {
    #[slot(container_ty)]
    pub container: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'a>,
    pub container_ty: Type<'a>,
    #[dtype(field = container_ty)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extractvalue_accept_0 {
            input: r#"llvm.func @fold_extract_const_struct() -> i32 {
  %a = llvm.mlir.constant([1 : i16, 2 : i32]) : !llvm.struct<(i16, i32)>
  %b = llvm.extractvalue %a[1] : !llvm.struct<(i16, i32)>
  llvm.return %b : i32
}
"#,
            custom: r#"module {
  llvm.func @fold_extract_const_struct() -> i32 {
    %0 = llvm.mlir.constant([1 : i16, 2 : i32]) : !llvm.struct<(i16, i32)>
    %1 = llvm.extractvalue %0[1] : !llvm.struct<(i16, i32)> 
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_extract_const_struct", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = [1 : i16, 2 : i32]}> : () -> !llvm.struct<(i16, i32)>
    %1 = "llvm.extractvalue"(%0) <{position = array<i64: 1>}> : (!llvm.struct<(i16, i32)>) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extractvalue_accept_1 {
            input: r#"llvm.func @fold_extract_splat() -> f64 {
  %a = llvm.mlir.constant(dense<-8.900000e+01> : tensor<2xf64>) : !llvm.array<2 x f64>
  %b = llvm.extractvalue %a[1] : !llvm.array<2 x f64>
  llvm.return %b : f64
}
"#,
            custom: r#"module {
  llvm.func @fold_extract_splat() -> f64 {
    %0 = llvm.mlir.constant(dense<-8.900000e+01> : tensor<2xf64>) : !llvm.array<2 x f64>
    %1 = llvm.extractvalue %0[1] : !llvm.array<2 x f64> 
    llvm.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_extract_splat", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = dense<-8.900000e+01> : tensor<2xf64>}> : () -> !llvm.array<2 x f64>
    %1 = "llvm.extractvalue"(%0) <{position = array<i64: 1>}> : (!llvm.array<2 x f64>) -> f64
    "llvm.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extractvalue_accept_2 {
            input: r#"llvm.func @fold_extract_const_array() -> f64 {
  %a = llvm.mlir.constant(dense<[-8.900000e+01, 5.000000e-01]> : tensor<2xf64>) : !llvm.array<2 x f64>
  %b = llvm.extractvalue %a[1] : !llvm.array<2 x f64>
  llvm.return %b : f64
}
"#,
            custom: r#"module {
  llvm.func @fold_extract_const_array() -> f64 {
    %0 = llvm.mlir.constant(dense<[-8.900000e+01, 5.000000e-01]> : tensor<2xf64>) : !llvm.array<2 x f64>
    %1 = llvm.extractvalue %0[1] : !llvm.array<2 x f64> 
    llvm.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_extract_const_array", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = dense<[-8.900000e+01, 5.000000e-01]> : tensor<2xf64>}> : () -> !llvm.array<2 x f64>
    %1 = "llvm.extractvalue"(%0) <{position = array<i64: 1>}> : (!llvm.array<2 x f64>) -> f64
    "llvm.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
