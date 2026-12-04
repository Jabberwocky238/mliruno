#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.fma",
    format = "`(` $a `,` $b `,` $c `)` attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct FMAOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[slot(res)]
    pub c: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_fma_accept_0 {
            input: r#"gpu.module @bar {
  llvm.func @kernel_a()
    attributes  { gpu.kernel } {
    llvm.return
  }
}


gpu.module @foo {
  llvm.func @fma(%arg0: f32, %arg1: f32) -> f32
    attributes { gpu.kernel } {
    %res = llvm.intr.fma (%arg0, %arg1, %arg1) : (f32, f32, f32) -> f32
    llvm.return %res : f32
  }
}
"#,
            custom: r#"module {
  gpu.module @bar {
    llvm.func @kernel_a() attributes {gpu.kernel} {
      llvm.return
    }
  }
  gpu.module @foo {
    llvm.func @fma(%arg0: f32, %arg1: f32) -> f32 attributes {gpu.kernel} {
      %0 = llvm.intr.fma(%arg0, %arg1, %arg1) : (f32, f32, f32) -> f32
      llvm.return %0 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "bar"}> ({
    "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "kernel_a", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
      "llvm.return"() : () -> ()
    }) {gpu.kernel} : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "foo"}> ({
    "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    ^bb0(%arg0: f32, %arg1: f32):
      %0 = "llvm.intr.fma"(%arg0, %arg1, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32, f32) -> f32
      "llvm.return"(%0) : (f32) -> ()
    }) {gpu.kernel} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
