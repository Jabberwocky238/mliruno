#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.prefetch`: Prefetch data into a cache subsystem.
///
/// Work-item issues a prefetch from global memory to cache:
/// * `ptr` - LLVM pointer with address space. Address space must be 1 (global)
///   or 4 (generic)
/// * `cache_control` - specify caching options
#[mlir::op(
    "xevm.prefetch",
    format = "$ptr prop-dict attr-dict `:` `(` qualified(type($ptr)) `)`",
    ods("cache_control" = C::DialectCases(
        "xevm.load_cache_control",
        Pick::OneOf(&[
            "Use_Default",
            "L1uc_L2uc_L3uc",
            "L1uc_L2uc_L3c",
            "L1uc_L2c_L3uc",
            "L1uc_L2c_L3c",
            "L1c_L2uc_L3uc",
            "L1c_L2uc_L3c",
            "L1c_L2c_L3uc",
            "L1c_L2c_L3c",
            "L1s_L2uc_L3uc",
            "L1s_L2uc_L3c",
            "L1s_L2c_L3uc",
            "L1s_L2c_L3c",
            "ir"
        ])
    )),
    types("ptr" = Tp::Or(&[
        Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(1)
        ]),
        Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(4)
        ])
    ]))
)]
pub struct PrefetchOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    pub ptr_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept prefetch_accept_0 {
            input: r#"func.func @prefetch(%ptr: !llvm.ptr<1>) {
  xevm.prefetch %ptr <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>)
  return
}
"#,
            custom: r#"module {
  func.func @prefetch(%arg0: !llvm.ptr<1>) {
    xevm.prefetch %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "prefetch"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "xevm.prefetch"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_1 {
            input: r#"llvm.func @prefetch(%ptr: !llvm.ptr<1>) {
  xevm.prefetch %ptr <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @prefetch(%arg0: !llvm.ptr<1>) {
    xevm.prefetch %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "prefetch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "xevm.prefetch"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "prefetch"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "xevm.prefetch"(%arg0) : (!llvm.ptr<1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @prefetch(%arg0: !llvm.ptr<1>) {
    xevm.prefetch %arg0  : (!llvm.ptr<1>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "prefetch"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "xevm.prefetch"(%arg0) : (!llvm.ptr<1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
