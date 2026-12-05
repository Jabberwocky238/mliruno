#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.groupprivate`: groupprivate directive
///
/// The groupprivate directive specifies that variables are replicated, with
/// each group having its own copy.
///
/// This operation takes a symbol reference to a global variable and returns
/// the address of its groupprivate copy. The referenced symbol must exist and
/// must not be a function.
///
/// The optional `device_type` attribute specifies where the groupprivate
/// storage should be allocated (host, nohost, or any).
#[mlir::op(
    "omp.groupprivate",
    format = "$sym_name (`device_type` $device_type^)? `:` type($gp_addr) attr-dict",
    results(gp_addr),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "sym_name" = C::FlatSymbolRef,
        "device_type" = C::DialectCases(
            "omp.device_type",
            Pick::OneOf(&[
                "any",
                "host",
                "nohost"
            ])
        )
    ),
    types("gp_addr" = Tp::Or(&[
        Tp::MemRef,
        Tp::Dialect("llvm.ptr")
    ]))
)]
pub struct GroupprivateOp<'a> {
    pub sym_name: Attribute<'a>,
    #[attr(dialect = "omp<device_type")]
    pub device_type: Option<Attribute<'a>>,
    pub gp_addr: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupprivate_accept_0 {
            input: r#"module attributes {omp.is_target_device = false} {
llvm.mlir.global internal @any1() : i32
llvm.mlir.global internal @host1() : i32
llvm.mlir.global internal @nohost1() : i32
llvm.func @omp_groupprivate_host() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %2 = omp.groupprivate @any1 device_type(any) : !llvm.ptr
  llvm.store %0, %2 : i32, !llvm.ptr

  %4 = omp.groupprivate @host1 device_type(host) : !llvm.ptr
  llvm.store %0, %4 : i32, !llvm.ptr

  %6 = omp.groupprivate @nohost1 device_type(nohost) : !llvm.ptr
  llvm.store %0, %6 : i32, !llvm.ptr
  llvm.return
}
}
"#,
            custom: r#"module attributes {omp.is_target_device = false} {
  llvm.mlir.global internal @any1() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @host1() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @nohost1() {addr_space = 0 : i32} : i32
  llvm.func @omp_groupprivate_host() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = omp.groupprivate @any1 device_type (any) : !llvm.ptr
    llvm.store %0, %1 : i32, !llvm.ptr
    %2 = omp.groupprivate @host1 device_type (host) : !llvm.ptr
    llvm.store %0, %2 : i32, !llvm.ptr
    %3 = omp.groupprivate @nohost1 device_type (nohost) : !llvm.ptr
    llvm.store %0, %3 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "any1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "host1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "nohost1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_groupprivate_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "omp.groupprivate"() <{device_type = #omp<device_type(any)>, sym_name = @any1}> : () -> !llvm.ptr
    "llvm.store"(%0, %1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %2 = "omp.groupprivate"() <{device_type = #omp<device_type(host)>, sym_name = @host1}> : () -> !llvm.ptr
    "llvm.store"(%0, %2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %3 = "omp.groupprivate"() <{device_type = #omp<device_type(nohost)>, sym_name = @nohost1}> : () -> !llvm.ptr
    "llvm.store"(%0, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.is_target_device = false} : () -> ()

"#,
        }
        accept groupprivate_accept_1 {
            input: r#"module attributes {omp.is_target_device = true, llvm.target_triple = "nvptx64-nvidia-cuda"} {
llvm.mlir.global internal @any() : i32
llvm.mlir.global internal @host() : i32
llvm.mlir.global internal @nohost() : i32
llvm.func @omp_groupprivate_device() attributes {
    omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (to)>} {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %2 = omp.groupprivate @any device_type(any) : !llvm.ptr
  llvm.store %0, %2 : i32, !llvm.ptr

  %4 = omp.groupprivate @host device_type(host) : !llvm.ptr
  llvm.store %0, %4 : i32, !llvm.ptr

  %6 = omp.groupprivate @nohost device_type(nohost) : !llvm.ptr
  llvm.store %0, %6 : i32, !llvm.ptr
  llvm.return
}
}
"#,
            custom: r#"module attributes {llvm.target_triple = "nvptx64-nvidia-cuda", omp.is_target_device = true} {
  llvm.mlir.global internal @any() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @host() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @nohost() {addr_space = 0 : i32} : i32
  llvm.func @omp_groupprivate_device() attributes {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (to)>} {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = omp.groupprivate @any device_type (any) : !llvm.ptr
    llvm.store %0, %1 : i32, !llvm.ptr
    %2 = omp.groupprivate @host device_type (host) : !llvm.ptr
    llvm.store %0, %2 : i32, !llvm.ptr
    %3 = omp.groupprivate @nohost device_type (nohost) : !llvm.ptr
    llvm.store %0, %3 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_groupprivate_device", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "omp.groupprivate"() <{device_type = #omp<device_type(any)>, sym_name = @any}> : () -> !llvm.ptr
    "llvm.store"(%0, %1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %2 = "omp.groupprivate"() <{device_type = #omp<device_type(host)>, sym_name = @host}> : () -> !llvm.ptr
    "llvm.store"(%0, %2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %3 = "omp.groupprivate"() <{device_type = #omp<device_type(nohost)>, sym_name = @nohost}> : () -> !llvm.ptr
    "llvm.store"(%0, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (to)>} : () -> ()
}) {llvm.target_triple = "nvptx64-nvidia-cuda", omp.is_target_device = true} : () -> ()

"#,
        }
        accept groupprivate_accept_2 {
            input: r#"module attributes {omp.is_target_device = true, llvm.target_triple = "amdgcn-amd-amdhsa",
                    dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.alloca_memory_space", 5 : ui32>>} {
  llvm.func @_QQmain() attributes {fir.bindc_name = "main"} {

    %ga = llvm.mlir.addressof @global_a : !llvm.ptr
    %map_a = omp.map.info var_ptr(%ga : !llvm.ptr, i32) map_clauses(tofrom) capture(ByCopy) -> !llvm.ptr {name = "i"}
    omp.target kernel_type(generic) map_entries(%map_a -> %arg1 : !llvm.ptr) {
      %loaded = llvm.load %arg1 : !llvm.ptr -> i32

      %any_gp = omp.groupprivate @global_any device_type(any) : !llvm.ptr
      llvm.store %loaded, %any_gp : i32, !llvm.ptr

      %host_gp = omp.groupprivate @global_host device_type(host) : !llvm.ptr
      llvm.store %loaded, %host_gp : i32, !llvm.ptr

      %nohost_gp = omp.groupprivate @global_nohost device_type(nohost) : !llvm.ptr
      llvm.store %loaded, %nohost_gp : i32, !llvm.ptr

      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global internal @global_a() : i32
  llvm.mlir.global internal @global_any() : i32
  llvm.mlir.global internal @global_host() : i32
  llvm.mlir.global internal @global_nohost() : i32
}
"#,
            custom: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_target_device = true} {
  llvm.func @_QQmain() attributes {fir.bindc_name = "main"} {
    %0 = llvm.mlir.addressof @global_a : !llvm.ptr
    %1 = omp.map.info var_ptr(%0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByCopy) -> !llvm.ptr {name = "i"}
    omp.target kernel_type(generic) map_entries(%1 -> %arg0 : !llvm.ptr) {
      %2 = llvm.load %arg0 : !llvm.ptr -> i32
      %3 = omp.groupprivate @global_any device_type (any) : !llvm.ptr
      llvm.store %2, %3 : i32, !llvm.ptr
      %4 = omp.groupprivate @global_host device_type (host) : !llvm.ptr
      llvm.store %2, %4 : i32, !llvm.ptr
      %5 = omp.groupprivate @global_nohost device_type (nohost) : !llvm.ptr
      llvm.store %2, %5 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global internal @global_a() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @global_any() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @global_host() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @global_nohost() {addr_space = 0 : i32} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @global_a}> : () -> !llvm.ptr
    %1 = "omp.map.info"(%0) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags to|from>, name = "i", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %2 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %3 = "omp.groupprivate"() <{device_type = #omp<device_type(any)>, sym_name = @global_any}> : () -> !llvm.ptr
      "llvm.store"(%2, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %4 = "omp.groupprivate"() <{device_type = #omp<device_type(host)>, sym_name = @global_host}> : () -> !llvm.ptr
      "llvm.store"(%2, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %5 = "omp.groupprivate"() <{device_type = #omp<device_type(nohost)>, sym_name = @global_nohost}> : () -> !llvm.ptr
      "llvm.store"(%2, %5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.bindc_name = "main"} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_a", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_target_device = true} : () -> ()

"#,
        }
        accept groupprivate_cover_0 {
            input: r#"llvm.mlir.global internal @gp() : i32
llvm.mlir.global internal @any() : i32
llvm.mlir.global internal @host() : i32
llvm.mlir.global internal @nohost() : i32
func.func @omp_groupprivate_device_type() {
  %1 = arith.constant 2 : i32

  %group_private_addr = omp.groupprivate @gp : !llvm.ptr

  %group_private_any = omp.groupprivate @any device_type(any) : !llvm.ptr
  llvm.store %1, %group_private_any : i32, !llvm.ptr

  %group_private_host = omp.groupprivate @host device_type(host) : !llvm.ptr
  llvm.store %1, %group_private_host : i32, !llvm.ptr

  %group_private_nohost = omp.groupprivate @nohost device_type(nohost) : !llvm.ptr
  llvm.store %1, %group_private_nohost : i32, !llvm.ptr

  return
}
"#,
            custom: r#"module {
  llvm.mlir.global internal @gp() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @any() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @host() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @nohost() {addr_space = 0 : i32} : i32
  func.func @omp_groupprivate_device_type() {
    %c2_i32 = arith.constant 2 : i32
    %0 = omp.groupprivate @gp : !llvm.ptr
    %1 = omp.groupprivate @any device_type (any) : !llvm.ptr
    llvm.store %c2_i32, %1 : i32, !llvm.ptr
    %2 = omp.groupprivate @host device_type (host) : !llvm.ptr
    llvm.store %c2_i32, %2 : i32, !llvm.ptr
    %3 = omp.groupprivate @nohost device_type (nohost) : !llvm.ptr
    llvm.store %c2_i32, %3 : i32, !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "gp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "omp_groupprivate_device_type"}> ({
    %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %1 = "omp.groupprivate"() <{sym_name = @gp}> : () -> !llvm.ptr
    %2 = "omp.groupprivate"() <{device_type = #omp<device_type(any)>, sym_name = @any}> : () -> !llvm.ptr
    "llvm.store"(%0, %2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %3 = "omp.groupprivate"() <{device_type = #omp<device_type(host)>, sym_name = @host}> : () -> !llvm.ptr
    "llvm.store"(%0, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %4 = "omp.groupprivate"() <{device_type = #omp<device_type(nohost)>, sym_name = @nohost}> : () -> !llvm.ptr
    "llvm.store"(%0, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GroupprivateOp<'a> {}
