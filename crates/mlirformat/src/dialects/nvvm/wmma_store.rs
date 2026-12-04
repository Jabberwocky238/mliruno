#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.store`: Warp synchronous matrix store
#[mlir::op(
    "nvvm.wmma.store",
    format = "$ptr `,` $stride `,` $args attr-dict `:` qualified(type($ptr)) `,` type($args)",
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
        "layout" = C::DialectCases(
            "nvvm.mma_layout",
            Pick::OneOf(&[
                "row",
                "col"
            ])
        ),
        "eltype" = C::DialectCases(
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
    types(
        "ptr" = Tp::Dialect("llvm.ptr"),
        "stride" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct WMMAStoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype: Attribute<'a>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub stride_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_store_upstream {
            input: r#"llvm.func @nvvm_wmma_store_d_f64(%arg0: !llvm.ptr, %arg1 : i32, %arg2 : f64, %arg3 : f64) {
  nvvm.wmma.store %arg0, %arg1, %arg2, %arg3
    {eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32}
    : !llvm.ptr, f64, f64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_wmma_store_d_f64(%arg0: !llvm.ptr, %arg1: i32, %arg2: f64, %arg3: f64) {
    nvvm.wmma.store %arg0, %arg1, %arg2, %arg3 {eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32} : !llvm.ptr, f64, f64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wmma_store_d_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: f64, %arg3: f64):
    "nvvm.wmma.store"(%arg0, %arg2, %arg3, %arg1) <{eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32}> : (!llvm.ptr, f64, f64, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify wmma_store_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wmma_store_d_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: f64, %arg3: f64):
    "nvvm.wmma.store"(%arg0, %arg1) <{eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32}> : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.wmma.store' op expected 2 data operands"#,
        }
    }
}
