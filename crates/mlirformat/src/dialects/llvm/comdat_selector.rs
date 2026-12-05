#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.comdat_selector`: LLVM dialect comdat selector declaration
///
/// Provides access to object file COMDAT section/group functionality.
///
/// Examples:
/// ```mlir
/// llvm.comdat @__llvm_comdat {
///   llvm.comdat_selector @any any
/// }
/// llvm.mlir.global internal constant @has_any_comdat(1 : i64) comdat(@__llvm_comdat::@any) : i64
/// ```
#[mlir::op(
    "llvm.comdat_selector",
    format = "$sym_name $comdat attr-dict",
    ods(
        "sym_name" = C::Str,
        "comdat" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2,
                3,
                4
            ])
        }
    )
)]
pub struct ComdatSelectorOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(int = "i64")]
    pub comdat: Comdat,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept comdat_selector_accept_0 {
            input: r#"llvm.comdat @__llvm_comdat {
  llvm.comdat_selector @any_comdat any
  llvm.comdat_selector @exactmatch_comdat exactmatch
  llvm.comdat_selector @largest_comdat largest
  llvm.comdat_selector @nodeduplicate_comdat nodeduplicate
  llvm.comdat_selector @samesize_comdat samesize
}
"#,
            custom: r#"module {
  llvm.comdat @__llvm_comdat {
    llvm.comdat_selector @any_comdat any
    llvm.comdat_selector @exactmatch_comdat exactmatch
    llvm.comdat_selector @largest_comdat largest
    llvm.comdat_selector @nodeduplicate_comdat nodeduplicate
    llvm.comdat_selector @samesize_comdat samesize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "__llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "any_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 1 : i64, sym_name = "exactmatch_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 2 : i64, sym_name = "largest_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 3 : i64, sym_name = "nodeduplicate_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 4 : i64, sym_name = "samesize_comdat"}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept comdat_selector_accept_1 {
            input: r#"llvm.comdat @__llvm_comdat {
  llvm.comdat_selector @any any
  llvm.comdat_selector @exactmatch exactmatch
  llvm.comdat_selector @largest largest
  llvm.comdat_selector @nodeduplicate nodeduplicate
  llvm.comdat_selector @samesize samesize
}

llvm.mlir.global internal constant @any(1 : i64) comdat(@__llvm_comdat::@any) : i64
llvm.mlir.global internal constant @any_global(1 : i64) comdat(@__llvm_comdat::@any) : i64
llvm.mlir.global internal constant @exact_global(1 : i64) comdat(@__llvm_comdat::@exactmatch) : i64
llvm.mlir.global internal constant @largest_global(1 : i64) comdat(@__llvm_comdat::@largest) : i64

llvm.func @nodeduplicate() comdat(@__llvm_comdat::@nodeduplicate) { llvm.return }
llvm.func @nodeduplicate_func() comdat(@__llvm_comdat::@nodeduplicate) { llvm.return }
llvm.func @samesize_func() comdat(@__llvm_comdat::@samesize) { llvm.return }
"#,
            custom: r#"module {
  llvm.comdat @__llvm_comdat {
    llvm.comdat_selector @any any
    llvm.comdat_selector @exactmatch exactmatch
    llvm.comdat_selector @largest largest
    llvm.comdat_selector @nodeduplicate nodeduplicate
    llvm.comdat_selector @samesize samesize
  }
  llvm.mlir.global internal constant @any(1 : i64) comdat(@__llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.global internal constant @any_global(1 : i64) comdat(@__llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.global internal constant @exact_global(1 : i64) comdat(@__llvm_comdat::@exactmatch) {addr_space = 0 : i32} : i64
  llvm.mlir.global internal constant @largest_global(1 : i64) comdat(@__llvm_comdat::@largest) {addr_space = 0 : i32} : i64
  llvm.func @nodeduplicate() comdat(@__llvm_comdat::@nodeduplicate) {
    llvm.return
  }
  llvm.func @nodeduplicate_func() comdat(@__llvm_comdat::@nodeduplicate) {
    llvm.return
  }
  llvm.func @samesize_func() comdat(@__llvm_comdat::@samesize) {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "__llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "any"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 1 : i64, sym_name = "exactmatch"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 2 : i64, sym_name = "largest"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 3 : i64, sym_name = "nodeduplicate"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 4 : i64, sym_name = "samesize"}> : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "any", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "any_global", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@exactmatch, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "exact_global", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@largest, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "largest_global", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, comdat = @__llvm_comdat::@nodeduplicate, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nodeduplicate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, comdat = @__llvm_comdat::@nodeduplicate, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nodeduplicate_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, comdat = @__llvm_comdat::@samesize, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "samesize_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for ComdatSelectorOp<'a> {}
