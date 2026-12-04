#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.globaltimer",
    format = "attr-dict `:` type($res)",
    results(res),
    kinds(results = [K::Integer]),
    types("res" = Tp::Int(
        Some(64),
        Some(Sign::Signless)
    ))
)]
pub struct GlobalTimerOp<'a> {
    #[dtype(is = i64)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept read_ptx_sreg_globaltimer_accept_0 {
            input: r#"llvm.func @nvvm_special_regs_clock() -> !llvm.struct<(i32, i32)> {
  %0 = llvm.mlir.zero: !llvm.struct<(i32, i32)>
  %1 = nvvm.read.ptx.sreg.clock : i32
  %2 = nvvm.read.ptx.sreg.clock : i32
  %4 = llvm.insertvalue %1, %0[0]: !llvm.struct<(i32, i32)>
  %5 = llvm.insertvalue %2, %4[1]: !llvm.struct<(i32, i32)>
  llvm.return %5: !llvm.struct<(i32, i32)>
}

llvm.func @nvvm_special_regs_clock64() -> !llvm.struct<(i64, i64)> {
  %0 = llvm.mlir.zero: !llvm.struct<(i64, i64)>
  %1 = nvvm.read.ptx.sreg.clock64 : i64
  %2 = nvvm.read.ptx.sreg.clock64 : i64
  %4 = llvm.insertvalue %1, %0[0]: !llvm.struct<(i64, i64)>
  %5 = llvm.insertvalue %2, %4[1]: !llvm.struct<(i64, i64)>
  llvm.return %5: !llvm.struct<(i64, i64)>
}

llvm.func @nvvm_special_regs_globaltimer() -> !llvm.struct<(i64, i64)> {
  %0 = llvm.mlir.zero: !llvm.struct<(i64, i64)>
  %1 = nvvm.read.ptx.sreg.globaltimer : i64
  %2 = nvvm.read.ptx.sreg.globaltimer : i64
  %4 = llvm.insertvalue %1, %0[0]: !llvm.struct<(i64, i64)>
  %5 = llvm.insertvalue %2, %4[1]: !llvm.struct<(i64, i64)>
  llvm.return %5: !llvm.struct<(i64, i64)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_special_regs_clock() -> !llvm.struct<(i32, i32)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i32, i32)>
    %1 = nvvm.read.ptx.sreg.clock : i32
    %2 = nvvm.read.ptx.sreg.clock : i32
    %3 = llvm.insertvalue %1, %0[0] : !llvm.struct<(i32, i32)> 
    %4 = llvm.insertvalue %2, %3[1] : !llvm.struct<(i32, i32)> 
    llvm.return %4 : !llvm.struct<(i32, i32)>
  }
  llvm.func @nvvm_special_regs_clock64() -> !llvm.struct<(i64, i64)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i64, i64)>
    %1 = nvvm.read.ptx.sreg.clock64 : i64
    %2 = nvvm.read.ptx.sreg.clock64 : i64
    %3 = llvm.insertvalue %1, %0[0] : !llvm.struct<(i64, i64)> 
    %4 = llvm.insertvalue %2, %3[1] : !llvm.struct<(i64, i64)> 
    llvm.return %4 : !llvm.struct<(i64, i64)>
  }
  llvm.func @nvvm_special_regs_globaltimer() -> !llvm.struct<(i64, i64)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i64, i64)>
    %1 = nvvm.read.ptx.sreg.globaltimer : i64
    %2 = nvvm.read.ptx.sreg.globaltimer : i64
    %3 = llvm.insertvalue %1, %0[0] : !llvm.struct<(i64, i64)> 
    %4 = llvm.insertvalue %2, %3[1] : !llvm.struct<(i64, i64)> 
    llvm.return %4 : !llvm.struct<(i64, i64)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, i32)> ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs_clock", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %10 = "llvm.mlir.zero"() : () -> !llvm.struct<(i32, i32)>
    %11 = "nvvm.read.ptx.sreg.clock"() : () -> i32
    %12 = "nvvm.read.ptx.sreg.clock"() : () -> i32
    %13 = "llvm.insertvalue"(%10, %11) <{position = array<i64: 0>}> : (!llvm.struct<(i32, i32)>, i32) -> !llvm.struct<(i32, i32)>
    %14 = "llvm.insertvalue"(%13, %12) <{position = array<i64: 1>}> : (!llvm.struct<(i32, i32)>, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%14) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i64, i64)> ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs_clock64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.zero"() : () -> !llvm.struct<(i64, i64)>
    %6 = "nvvm.read.ptx.sreg.clock64"() : () -> i64
    %7 = "nvvm.read.ptx.sreg.clock64"() : () -> i64
    %8 = "llvm.insertvalue"(%5, %6) <{position = array<i64: 0>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    %9 = "llvm.insertvalue"(%8, %7) <{position = array<i64: 1>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    "llvm.return"(%9) : (!llvm.struct<(i64, i64)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i64, i64)> ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs_globaltimer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.struct<(i64, i64)>
    %1 = "nvvm.read.ptx.sreg.globaltimer"() : () -> i64
    %2 = "nvvm.read.ptx.sreg.globaltimer"() : () -> i64
    %3 = "llvm.insertvalue"(%0, %1) <{position = array<i64: 0>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    %4 = "llvm.insertvalue"(%3, %2) <{position = array<i64: 1>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    "llvm.return"(%4) : (!llvm.struct<(i64, i64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
