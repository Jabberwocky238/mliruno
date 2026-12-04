#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Attribute;
use alloc::string::ToString;

/// `llvm.mlir.addressof`: Creates a pointer pointing to a global, alias or a function
///
/// Creates an SSA value containing a pointer to a global value (function,
/// variable or alias). The global value can be defined after its first
/// referenced. If the global value is a constant, storing into it is not
/// allowed.
///
/// Examples:
///
/// ```mlir
/// func @foo() {
///   // Get the address of a global variable.
///   %0 = llvm.mlir.addressof @const : !llvm.ptr
///
///   // Use it as a regular pointer.
///   %1 = llvm.load %0 : !llvm.ptr -> i32
///
///   // Get the address of a function.
///   %2 = llvm.mlir.addressof @foo : !llvm.ptr
///
///   // The function address can be used for indirect calls.
///   llvm.call %2() : !llvm.ptr, () -> ()
///
///   // Get the address of an aliased global.
///   %3 = llvm.mlir.addressof @const_alias : !llvm.ptr
/// }
///
/// // Define the global.
/// llvm.mlir.global @const(42 : i32) : i32
///
/// // Define an alias.
/// llvm.mlir.alias @const_alias : i32 {
///   %0 = llvm.mlir.addressof @const : !llvm.ptr
///   llvm.return %0 : !llvm.ptr
/// }
/// ```
#[mlir::op(
    "llvm.mlir.addressof",
    format = "$global_name attr-dict `:` qualified(type($res))",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("global_name" = C::FlatSymbolRef),
    types("res" = Tp::Dialect("llvm.ptr")),
    verifier
)]
pub struct AddressOfOp<'a> {
    pub global_name: Attribute<'a>,
    pub res: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for AddressOfOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __global_name = crate::Op::prop(self, "global_name");

            let Some(Attribute::SymbolRef(r)) = __global_name.as_ref() else { return Ok(()) };
            if r.len() != 1 || Some(v.ssa()).is_none() {
                return Ok(());
            }
            let found = v.nearest_symbol(r[0].trim_matches('"')).filter(|g| matches!(v.ssa().name(*g), "llvm.mlir.global" | "llvm.mlir.alias" | "llvm.func" | "llvm.mlir.ifunc"));
            let Some(g) = found else {
                return Err("must reference a global defined by 'llvm.mlir.global', 'llvm.mlir.alias' or 'llvm.func' or 'llvm.mlir.ifunc'".into());
            };
            if matches!(v.ssa().name(g), "llvm.mlir.global" | "llvm.mlir.alias")
                && let Some(t) = __outputs.first()
            {
                let space = |text: &str| text.trim().strip_prefix("!llvm.ptr").map(|r| r.trim().trim_start_matches('<').trim_end_matches('>').trim().parse::<i64>().unwrap_or(0));
                let want = match v.ssa().op(g).prop("addr_space") {
                    Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().unwrap_or(0),
                    _ => 0,
                };
                if let Some(got) = space(&t.to_string())
                    && got != want
                {
                    return Err("pointer address space must match address space of the referenced global or alias".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_addressof_accept_0 {
            input: r#"llvm.mlir.global external @fp() : !llvm.ptr

llvm.func @addr_dce(%x : !llvm.ptr) {
  %0 = llvm.mlir.addressof @fp : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.mlir.global external @fp() {addr_space = 0 : i32} : !llvm.ptr
  llvm.func @addr_dce(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.addressof @fp : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "fp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "addr_dce", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.addressof"() <{global_name = @fp}> : () -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_addressof_accept_1 {
            input: r#"llvm.func @address_taken() {
  llvm.return
}

llvm.mlir.global internal constant @taker_of_address() : !llvm.ptr {
  %0 = llvm.mlir.addressof @address_taken : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @address_taken() {
    llvm.return
  }
  llvm.mlir.global internal constant @taker_of_address() {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @address_taken : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "address_taken", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = !llvm.ptr, linkage = #llvm.linkage<internal>, sym_name = "taker_of_address", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @address_taken}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_addressof_accept_2 {
            input: r#"llvm.mlir.global private @g30(0 : i32) {dso_local} : i32

llvm.mlir.alias private thread_local unnamed_addr @a30 {dso_local} : i32 {
  %0 = llvm.mlir.addressof @g30 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.mlir.global private @g30(0 : i32) {addr_space = 0 : i32, dso_local} : i32
  llvm.mlir.alias private thread_local unnamed_addr @a30 {dso_local} : i32 {
    %0 = llvm.mlir.addressof @g30 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, dso_local, global_type = i32, linkage = #llvm.linkage<private>, sym_name = "g30", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = i32, dso_local, linkage = #llvm.linkage<private>, sym_name = "a30", thread_local_, unnamed_addr = 2 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @g30}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mlir_addressof_reject_verify_3 {
            input: r#"func.func @foo() {
  llvm.mlir.addressof @foo : !llvm.ptr
  llvm.return
}
"#,
            error: r#"'llvm.mlir.addressof' op must reference a global defined by 'llvm.mlir.global', 'llvm.mlir.alias' or 'llvm.func' or 'llvm.mlir.ifunc'"#,
        }
        reject_verify mlir_addressof_reject_verify_4 {
            input: r#"llvm.mlir.global internal @g(32 : i64) {addr_space = 3: i32} : i64

func.func @mismatch_addr_space() {
  llvm.mlir.addressof @g : !llvm.ptr<4>
  llvm.return
}
"#,
            error: r#"'llvm.mlir.addressof' op pointer address space must match address space of the referenced global or alias"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for AddressOfOp<'a> {}
