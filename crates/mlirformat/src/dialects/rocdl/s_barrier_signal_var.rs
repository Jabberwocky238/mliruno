#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// If `memberCnt` is 0, the member count is retained from a previous initialization.
///
/// Example:
/// ```mlir
/// // Signal a named barrier with variable ID.
/// rocdl.s.barrier.signal.var %ptr member_cnt = 1 : !llvm.ptr<3>
/// ```
#[mlir::op(
    "rocdl.s.barrier.signal.var",
    format = "$ptr `member_cnt` `=` $memberCnt attr-dict `:` qualified(type($ptr))",
    ods("memberCnt" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types("ptr" = Tp::And(&[
        Tp::Dialect("llvm.ptr"),
        Tp::AddressSpace(3)
    ]))
)]
pub struct BarrierSignalVarOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(name = "memberCnt", int = "i32")]
    pub member_cnt: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_barrier_signal_var_written {
            input: r#"func.func @f(%a0: !llvm.ptr<3>) {
  "rocdl.s.barrier.signal.var"(%a0) <{memberCnt = 0 : i32}> : (!llvm.ptr<3>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    rocdl.s.barrier.signal.var %arg0 member_cnt = 0 : !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.s.barrier.signal.var"(%arg0) <{memberCnt = 0 : i32}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
