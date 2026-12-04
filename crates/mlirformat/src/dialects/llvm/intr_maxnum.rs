#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.maxnum",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct MaxNumOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_maxnum_accept_0 {
            input: r#"llvm.func @atomic_update_float_intrinsic(%x: !llvm.ptr, %expr: f32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: f32):
    %newval = "llvm.intr.maxnum"(%xval, %expr) : (f32, f32) -> f32
    omp.yield(%newval : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomic_update_float_intrinsic(%arg0: !llvm.ptr, %arg1: f32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: f32):
      %0 = llvm.intr.maxnum(%arg2, %arg1) : (f32, f32) -> f32
      omp.yield(%0 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32)>, linkage = #llvm.linkage<external>, sym_name = "atomic_update_float_intrinsic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg2: f32):
      %0 = "llvm.intr.maxnum"(%arg2, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      "omp.yield"(%0) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
