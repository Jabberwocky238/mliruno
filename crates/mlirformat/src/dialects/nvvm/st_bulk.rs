#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.st.bulk`: Bulk Store Op
///
/// Initializes a region of shared memory at the address given by `addr`.
/// The `size` operand specifies the number of bytes to initialize and must be
/// a multiple of 8.
/// The `initVal` operand specifies the value to initialize the memory to. The
/// only supported value is 0.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-st-bulk)
#[mlir::op(
    "nvvm.st.bulk",
    format = "$addr `,` `size` `=` $size (`,` `init` `=` $initVal^)? attr-dict `:` type($addr)",
    ods("initVal" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "addr" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(0)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(3)
            ])
        ]),
        "size" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct BulkStoreOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[attr(name = "initVal", int = "i64", default = "0")]
    pub init_val: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i64)]
    pub size_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept st_bulk_accept_0 {
            input: r#"llvm.func @nvvm_st_bulk(%addr_gen: !llvm.ptr, %addr_shared: !llvm.ptr<3>, %size: i64) {
  nvvm.st.bulk %addr_gen, size = %size : !llvm.ptr
  nvvm.st.bulk %addr_shared, size = %size: !llvm.ptr<3>
  nvvm.st.bulk %addr_gen, size = %size, init = 0 : !llvm.ptr
  nvvm.st.bulk %addr_shared, size = %size, init = 0: !llvm.ptr<3>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_st_bulk(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i64) {
    nvvm.st.bulk %arg0, size = %arg2 : !llvm.ptr
    nvvm.st.bulk %arg1, size = %arg2 : !llvm.ptr<3>
    nvvm.st.bulk %arg0, size = %arg2 : !llvm.ptr
    nvvm.st.bulk %arg1, size = %arg2 : !llvm.ptr<3>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<3>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_st_bulk", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i64):
    "nvvm.st.bulk"(%arg0, %arg2) <{initVal = 0 : i64}> : (!llvm.ptr, i64) -> ()
    "nvvm.st.bulk"(%arg1, %arg2) <{initVal = 0 : i64}> : (!llvm.ptr<3>, i64) -> ()
    "nvvm.st.bulk"(%arg0, %arg2) <{initVal = 0 : i64}> : (!llvm.ptr, i64) -> ()
    "nvvm.st.bulk"(%arg1, %arg2) <{initVal = 0 : i64}> : (!llvm.ptr<3>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
