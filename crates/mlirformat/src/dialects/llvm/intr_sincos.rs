#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.sincos",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct SincosOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_sincos_upstream {
            input: r#"llvm.func @trig_test(%arg0: f32, %arg1: vector<8xf32>) {
  llvm.intr.sin(%arg0) : (f32) -> f32
  llvm.intr.sin(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.cos(%arg0) : (f32) -> f32
  llvm.intr.cos(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.tan(%arg0) : (f32) -> f32
  llvm.intr.tan(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.sincos(%arg0) : (f32) -> !llvm.struct<(f32, f32)>
  llvm.intr.sincos(%arg1) : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, vector<8xf32>)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @trig_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.sin(%arg0) : (f32) -> f32
    %1 = llvm.intr.sin(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %2 = llvm.intr.cos(%arg0) : (f32) -> f32
    %3 = llvm.intr.cos(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %4 = llvm.intr.tan(%arg0) : (f32) -> f32
    %5 = llvm.intr.tan(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %6 = llvm.intr.sincos(%arg0) : (f32) -> !llvm.struct<(f32, f32)>
    %7 = llvm.intr.sincos(%arg1) : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, vector<8xf32>)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "trig_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: vector<8xf32>):
    %0 = "llvm.intr.sin"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %1 = "llvm.intr.sin"(%arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %2 = "llvm.intr.cos"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %3 = "llvm.intr.cos"(%arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %4 = "llvm.intr.tan"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %5 = "llvm.intr.tan"(%arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %6 = "llvm.intr.sincos"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> !llvm.struct<(f32, f32)>
    %7 = "llvm.intr.sincos"(%arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, vector<8xf32>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
