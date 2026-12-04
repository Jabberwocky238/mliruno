#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.memfence`: Work-item's memory fence.
///
/// This operation ensures that all prior memory accesses of this
/// work-item to `addrspace` are visible to all other work-items in `scope`.
/// Parameters description:
///   * `scope` - specify the memory scope at which all other work-items should observe
///     memory operations prior to the fence.
///   * `addrspace` - specify the address space of work-item's memory accesses
///     to be affected by the fence.
#[mlir::op(
    "xevm.memfence",
    format = "prop-dict attr-dict",
    ods(
        "scope" = C::DialectCases(
            "xevm.mem_scope",
            Pick::OneOf(&[
                "lane",
                "subgroup",
                "workgroup",
                "cluster",
                "device",
                "system"
            ])
        ),
        "addrspace" = C::DialectCases(
            "xevm.addr_space",
            Pick::OneOf(&[
                "private",
                "global",
                "constant",
                "shared",
                "generic"
            ])
        )
    )
)]
pub struct MemfenceOp<'a> {
    #[attr(dialect = "xevm.mem_scope")]
    pub scope: Attribute<'a>,
    #[attr(dialect = "xevm.addr_space", default = "<generic>")]
    pub addrspace: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memfence_accept_0 {
            input: r#"func.func @memfence() {
  xevm.memfence <{addrspace=#xevm.addr_space<global>, scope=#xevm.mem_scope<workgroup>}>
  return
}
"#,
            custom: r#"module {
  func.func @memfence() {
    xevm.memfence <{addrspace = #xevm.addr_space<global>, scope = #xevm.mem_scope<workgroup>}>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memfence"}> ({
    "xevm.memfence"() <{addrspace = #xevm.addr_space<global>, scope = #xevm.mem_scope<workgroup>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memfence_accept_1 {
            input: r#"llvm.func @memfence() {
  xevm.memfence <{addrspace=#xevm.addr_space<global>, scope=#xevm.mem_scope<workgroup>}>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @memfence() {
    xevm.memfence <{addrspace = #xevm.addr_space<global>, scope = #xevm.mem_scope<workgroup>}>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "memfence", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "xevm.memfence"() <{addrspace = #xevm.addr_space<global>, scope = #xevm.mem_scope<workgroup>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
