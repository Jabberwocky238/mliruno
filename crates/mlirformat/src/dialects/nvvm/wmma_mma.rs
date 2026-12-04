#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.mma`: Warp synchronous matrix-multiply accumulate using tensor cores.
#[mlir::op(
    "nvvm.wmma.mma",
    format = "$args attr-dict `:` functional-type($args, $res)",
    results(res),
    ods(
        "m" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "n" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "k" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "layoutA" = C::DialectCases(
            "nvvm.mma_layout",
            Pick::OneOf(&[
                "row",
                "col"
            ])
        ),
        "layoutB" = C::DialectCases(
            "nvvm.mma_layout",
            Pick::OneOf(&[
                "row",
                "col"
            ])
        ),
        "eltypeA" = C::DialectCases(
            "nvvm.mma_type",
            Pick::OneOf(&[
                "f16",
                "f32",
                "tf32",
                "bf16",
                "s8",
                "u8",
                "s32",
                "s4",
                "u4",
                "b1",
                "f64",
                "e4m3",
                "e5m2",
                "e3m2",
                "e2m3",
                "e2m1"
            ])
        ),
        "eltypeB" = C::DialectCases(
            "nvvm.mma_type",
            Pick::OneOf(&[
                "f16",
                "f32",
                "tf32",
                "bf16",
                "s8",
                "u8",
                "s32",
                "s4",
                "u4",
                "b1",
                "f64",
                "e4m3",
                "e5m2",
                "e3m2",
                "e2m3",
                "e2m1"
            ])
        )
    ),
    types("res" = Tp::Dialect("llvm.struct"))
)]
pub struct WMMAMmaOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "layoutA", dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'a>,
    #[attr(name = "layoutB", dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'a>,
    #[attr(name = "eltypeA", dialect = "nvvm.mma_type")]
    pub eltype_a: Attribute<'a>,
    #[attr(name = "eltypeB", dialect = "nvvm.mma_type")]
    pub eltype_b: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_mma_upstream {
            input: r#"llvm.func @nvvm_wmma_mma_f64(%0 : f64, %1 : f64, %2 : f64, %3 : f64) {
  %r = nvvm.wmma.mma %0, %1, %2, %3
    {eltypeA = #nvvm.mma_type<f64>, eltypeB = #nvvm.mma_type<f64>, k = 4 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, m = 8 : i32, n = 8 : i32}
    : (f64, f64, f64, f64)
    -> !llvm.struct<(f64, f64)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_wmma_mma_f64(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64) {
    %0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3 {eltypeA = #nvvm.mma_type<f64>, eltypeB = #nvvm.mma_type<f64>, k = 4 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, m = 8 : i32, n = 8 : i32} : (f64, f64, f64, f64) -> !llvm.struct<(f64, f64)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wmma_mma_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.wmma.mma"(%arg0, %arg1, %arg2, %arg3) <{eltypeA = #nvvm.mma_type<f64>, eltypeB = #nvvm.mma_type<f64>, k = 4 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, m = 8 : i32, n = 8 : i32}> : (f64, f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify wmma_mma_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wmma_mma_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.wmma.mma"() <{eltypeA = #nvvm.mma_type<f64>, eltypeB = #nvvm.mma_type<f64>, k = 4 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, m = 8 : i32, n = 8 : i32}> : () -> !llvm.struct<(f64, f64)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.wmma.mma' op expected 4 arguments"#,
        }
    }
}
