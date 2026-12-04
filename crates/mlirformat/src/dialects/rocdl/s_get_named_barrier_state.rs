#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Query named barrier state by pointer.
/// %0 = rocdl.s.get.named.barrier.state %ptr : !llvm.ptr<3> -> i32
/// ```
#[mlir::op(
    "rocdl.s.get.named.barrier.state",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    results(res),
    kinds(results = [K::Integer]),
    types(
        "ptr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct GetNamedBarrierStateOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_get_named_barrier_state_written {
            input: r#"func.func @f(%a0: !llvm.ptr<3>) {
  %r = "rocdl.s.get.named.barrier.state"(%a0) : (!llvm.ptr<3>) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    %0 = rocdl.s.get.named.barrier.state %arg0 : !llvm.ptr<3> -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.s.get.named.barrier.state"(%arg0) : (!llvm.ptr<3>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
