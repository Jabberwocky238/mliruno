#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.tid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Integer]),
    types("res" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct ThreadIdZOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept read_ptx_sreg_tid_z_accept_0 {
            input: r#"gpu.module @module{
    gpu.func @kernel_1() kernel {
        %tidx = nvvm.read.ptx.sreg.tid.x range <i32, 0, 32> : i32
        %tidy = nvvm.read.ptx.sreg.tid.y range <i32, 0, 128> : i32
        %tidz = nvvm.read.ptx.sreg.tid.z range <i32, 0, 4> : i32
        %cidx = nvvm.read.ptx.sreg.cluster.ctaid.x : i32 // unspecified range
        %cond = ub.poison : i1
        %c64 = arith.constant 64 : i32
        
        %1 = arith.cmpi sgt, %tidx, %c64 : i32
        scf.if %1 {
            gpu.printf "threadidx"
        }
        %2 = arith.cmpi sgt, %tidy, %c64 : i32
        scf.if %2 {
            gpu.printf "threadidy"
        }
        %3 = arith.cmpi sgt, %tidz, %c64 : i32
        scf.if %3 {
            gpu.printf "threadidz"
        }
        %4 = arith.select %cond, %cidx, %c64 : i32
        gpu.printf "ctaidx", %4 : i32

        gpu.return
    }
}
"#,
            custom: r#"module {
  gpu.module @module {
    gpu.func @kernel_1() kernel {
      %0 = nvvm.read.ptx.sreg.tid.x range <i32, 0, 32> : i32
      %1 = nvvm.read.ptx.sreg.tid.y range <i32, 0, 128> : i32
      %2 = nvvm.read.ptx.sreg.tid.z range <i32, 0, 4> : i32
      %3 = nvvm.read.ptx.sreg.cluster.ctaid.x : i32
      %4 = ub.poison : i1
      %c64_i32 = arith.constant 64 : i32
      %5 = arith.cmpi sgt, %0, %c64_i32 : i32
      scf.if %5 {
        gpu.printf "threadidx"
      }
      %6 = arith.cmpi sgt, %1, %c64_i32 : i32
      scf.if %6 {
        gpu.printf "threadidy"
      }
      %7 = arith.cmpi sgt, %2, %c64_i32 : i32
      scf.if %7 {
        gpu.printf "threadidz"
      }
      %8 = arith.select %4, %3, %c64_i32 : i32
      gpu.printf "ctaidx", %8 : i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "module"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "nvvm.read.ptx.sreg.tid.x"() <{range = #llvm.constant_range<i32, 0, 32>}> : () -> i32
      %1 = "nvvm.read.ptx.sreg.tid.y"() <{range = #llvm.constant_range<i32, 0, 128>}> : () -> i32
      %2 = "nvvm.read.ptx.sreg.tid.z"() <{range = #llvm.constant_range<i32, 0, 4>}> : () -> i32
      %3 = "nvvm.read.ptx.sreg.cluster.ctaid.x"() : () -> i32
      %4 = "ub.poison"() <{value = #ub.poison}> : () -> i1
      %5 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %6 = "arith.cmpi"(%0, %5) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "scf.if"(%6) ({
        "gpu.printf"() <{format = "threadidx"}> : () -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %7 = "arith.cmpi"(%1, %5) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "scf.if"(%7) ({
        "gpu.printf"() <{format = "threadidy"}> : () -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %8 = "arith.cmpi"(%2, %5) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "scf.if"(%8) ({
        "gpu.printf"() <{format = "threadidz"}> : () -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %9 = "arith.select"(%4, %3, %5) : (i1, i32, i32) -> i32
      "gpu.printf"(%9) <{format = "ctaidx"}> : (i32) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_1"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept read_ptx_sreg_tid_z_cover_0 {
            input: r#"func.func @nvvm_special_regs() -> i32 {
  %0 = nvvm.read.ptx.sreg.tid.x : i32
  %1 = nvvm.read.ptx.sreg.tid.y : i32
  %2 = nvvm.read.ptx.sreg.tid.z : i32
  %3 = nvvm.read.ptx.sreg.ntid.x : i32
  %4 = nvvm.read.ptx.sreg.ntid.y : i32
  %5 = nvvm.read.ptx.sreg.ntid.z : i32
  %6 = nvvm.read.ptx.sreg.ctaid.x : i32
  %7 = nvvm.read.ptx.sreg.ctaid.y : i32
  %8 = nvvm.read.ptx.sreg.ctaid.z : i32
  %9 = nvvm.read.ptx.sreg.nctaid.x : i32
  %10 = nvvm.read.ptx.sreg.nctaid.y : i32
  %11 = nvvm.read.ptx.sreg.nctaid.z : i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  func.func @nvvm_special_regs() -> i32 {
    %0 = nvvm.read.ptx.sreg.tid.x : i32
    %1 = nvvm.read.ptx.sreg.tid.y : i32
    %2 = nvvm.read.ptx.sreg.tid.z : i32
    %3 = nvvm.read.ptx.sreg.ntid.x : i32
    %4 = nvvm.read.ptx.sreg.ntid.y : i32
    %5 = nvvm.read.ptx.sreg.ntid.z : i32
    %6 = nvvm.read.ptx.sreg.ctaid.x : i32
    %7 = nvvm.read.ptx.sreg.ctaid.y : i32
    %8 = nvvm.read.ptx.sreg.ctaid.z : i32
    %9 = nvvm.read.ptx.sreg.nctaid.x : i32
    %10 = nvvm.read.ptx.sreg.nctaid.y : i32
    %11 = nvvm.read.ptx.sreg.nctaid.z : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "nvvm_special_regs"}> ({
    %0 = "nvvm.read.ptx.sreg.tid.x"() : () -> i32
    %1 = "nvvm.read.ptx.sreg.tid.y"() : () -> i32
    %2 = "nvvm.read.ptx.sreg.tid.z"() : () -> i32
    %3 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %4 = "nvvm.read.ptx.sreg.ntid.y"() : () -> i32
    %5 = "nvvm.read.ptx.sreg.ntid.z"() : () -> i32
    %6 = "nvvm.read.ptx.sreg.ctaid.x"() : () -> i32
    %7 = "nvvm.read.ptx.sreg.ctaid.y"() : () -> i32
    %8 = "nvvm.read.ptx.sreg.ctaid.z"() : () -> i32
    %9 = "nvvm.read.ptx.sreg.nctaid.x"() : () -> i32
    %10 = "nvvm.read.ptx.sreg.nctaid.y"() : () -> i32
    %11 = "nvvm.read.ptx.sreg.nctaid.z"() : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
