//! The `wasmssa` dialect, as upstream's `WasmSSAOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op as hand;
use crate::op::by_hand;
use crate::op::prop;
use crate::ir::Attribute;
use crate::ir::Extended;
use crate::ir::FunctionType;
use crate::ir::NamedAttr;
use crate::ir::Operation;
use crate::op::Str;
use crate::op::Template;
use crate::ir::Type;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::mlir;
use crate::wasmssa;
use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::ValueId;

mod _syntax;
pub use _syntax::*;
mod abs;
pub use abs::*;
mod add;
pub use add::*;
mod and;
pub use and::*;
mod block;
pub use block::*;
mod block_return;
pub use block_return::*;
mod branch_if;
pub use branch_if::*;
mod call;
pub use call::*;
mod ceil;
pub use ceil::*;
mod clz;
pub use clz::*;
mod r#const;
pub use r#const::*;
mod convert_s;
pub use convert_s::*;
mod convert_u;
pub use convert_u::*;
mod copysign;
pub use copysign::*;
mod ctz;
pub use ctz::*;
mod demote;
pub use demote::*;
mod div;
pub use div::*;
mod div_si;
pub use div_si::*;
mod div_ui;
pub use div_ui::*;
mod eq;
pub use eq::*;
mod eqz;
pub use eqz::*;
mod extend;
pub use extend::*;
mod extend_i32_s;
pub use extend_i32_s::*;
mod extend_i32_u;
pub use extend_i32_u::*;
mod floor;
pub use floor::*;
mod func;
pub use func::*;
mod ge;
pub use ge::*;
mod ge_si;
pub use ge_si::*;
mod ge_ui;
pub use ge_ui::*;
mod global;
pub use global::*;
mod global_get;
pub use global_get::*;
mod gt;
pub use gt::*;
mod gt_si;
pub use gt_si::*;
mod gt_ui;
pub use gt_ui::*;
mod r#if;
pub use r#if::*;
mod import_func;
pub use import_func::*;
mod import_global;
pub use import_global::*;
mod import_mem;
pub use import_mem::*;
mod import_table;
pub use import_table::*;
mod le;
pub use le::*;
mod le_si;
pub use le_si::*;
mod le_ui;
pub use le_ui::*;
mod local_get;
pub use local_get::*;
mod local_set;
pub use local_set::*;
mod local_tee;
pub use local_tee::*;
mod r#loop;
pub use r#loop::*;
mod lt;
pub use lt::*;
mod lt_si;
pub use lt_si::*;
mod lt_ui;
pub use lt_ui::*;
mod max;
pub use max::*;
mod memory;
pub use memory::*;
mod min;
pub use min::*;
mod mul;
pub use mul::*;
mod ne;
pub use ne::*;
mod nearest;
pub use nearest::*;
mod neg;
pub use neg::*;
mod op_local;
pub use op_local::*;
mod or;
pub use or::*;
mod popcnt;
pub use popcnt::*;
mod promote;
pub use promote::*;
mod reinterpret;
pub use reinterpret::*;
mod rem_si;
pub use rem_si::*;
mod rem_ui;
pub use rem_ui::*;
mod r#return;
pub use r#return::*;
mod rotl;
pub use rotl::*;
mod rotr;
pub use rotr::*;
mod shl;
pub use shl::*;
mod shr_s;
pub use shr_s::*;
mod shr_u;
pub use shr_u::*;
mod sqrt;
pub use sqrt::*;
mod sub;
pub use sub::*;
mod table;
pub use table::*;
mod trunc;
pub use trunc::*;
mod trunc_si;
pub use trunc_si::*;
mod trunc_ui;
pub use trunc_ui::*;
mod wrap;
pub use wrap::*;
mod xor;
pub use xor::*;

/// The `wasmssa` dialect.
#[mlir::dialect(
    "wasmssa",
    ops = [AbsOp, AddOp, AndOp, BlockOp, BlockReturnOp, BranchIfOp, CeilOp, ClzOp, ConstOp, ConvertSOp, ConvertUOp, CopySignOp, CtzOp, DemoteOp, DivOp, DivSIOp, DivUIOp, EqOp, EqzOp, ExtendLowBitsSOp, ExtendSI32Op, ExtendUI32Op, FloorOp, FuncCallOp, FuncImportOp, FuncOp, GeOp, GeSIOp, GeUIOp, GlobalGetOp, crate::dialects::wasmssa::GlobalImportOp, crate::dialects::wasmssa::GlobalOp, GtOp, GtSIOp, GtUIOp, IfOp, LeOp, LeSIOp, LeUIOp, LocalGetOp, crate::dialects::wasmssa::LocalOp, LocalSetOp, LocalTeeOp, LoopOp, LtOp, LtSIOp, LtUIOp, MaxOp, MemImportOp, MemOp, MinOp, MulOp, NeOp, NearestOp, NegOp, OrOp, PopCntOp, PromoteOp, ReinterpretOp, RemSIOp, RemUIOp, ReturnOp, RotlOp, RotrOp, ShLOp, ShRSOp, ShRUOp, SqrtOp, SubOp, TableImportOp, TableOp, TruncOp, TruncSIOp, TruncUIOp, WrapOp, XOrOp]
)]
pub struct WasmssaDialect;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wasmssa_combined_0 {
            input: r#"wasmssa.func exported @func_0() -> f32 {
  %0 = wasmssa.local of type f32
  %1 = wasmssa.local of type f32
  %2 = wasmssa.const 8.000000e+00 : f32
  wasmssa.local_set %0 : ref to f32 to %2 : f32
  %3 = wasmssa.local_get %0 : ref to f32
  %4 = wasmssa.const 1.200000e+01 : f32
  %5 = wasmssa.local_tee %1 : ref to f32 to %4 : f32
  %6 = wasmssa.add %3 %5 : f32
  wasmssa.return %6 : f32
}

wasmssa.func exported @func_1() -> i32 {
  %0 = wasmssa.local of type i32
  %1 = wasmssa.local of type i32
  %2 = wasmssa.const 8 : i32
  wasmssa.local_set %0 : ref to i32 to %2 : i32
  %3 = wasmssa.local_get %0 : ref to i32
  %4 = wasmssa.const 12 : i32
  %5 = wasmssa.local_tee %1 : ref to i32 to %4 : i32
  %6 = wasmssa.add %3 %5 : i32
  wasmssa.return %6 : i32
}

wasmssa.func exported @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
  %1 = wasmssa.const 3 : i32
  wasmssa.local_set %arg0 : ref to i32 to %1 : i32
  %2 = wasmssa.local_get %arg0 : ref to i32
  wasmssa.return %2 : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @func_0() -> f32 {
    %0 = wasmssa.local of type f32
    %1 = wasmssa.local of type f32
    %2 = wasmssa.const 8.000000e+00 : f32
    wasmssa.local_set %0 : ref to f32 to %2 : f32
    %3 = wasmssa.local_get %0 : ref to f32
    %4 = wasmssa.const 1.200000e+01 : f32
    %5 = wasmssa.local_tee %1 : ref to f32 to %4 : f32
    %6 = wasmssa.add %3 %5 : f32
    wasmssa.return %6 : f32
  }
  wasmssa.func exported @func_1() -> i32 {
    %0 = wasmssa.local of type i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 8 : i32
    wasmssa.local_set %0 : ref to i32 to %2 : i32
    %3 = wasmssa.local_get %0 : ref to i32
    %4 = wasmssa.const 12 : i32
    %5 = wasmssa.local_tee %1 : ref to i32 to %4 : i32
    %6 = wasmssa.add %3 %5 : i32
    wasmssa.return %6 : i32
  }
  wasmssa.func exported @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.const 3 : i32
    wasmssa.local_set %arg0 : ref to i32 to %0 : i32
    %1 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = () -> f32, sym_name = "func_0"}> ({
    %9 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %10 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %11 = "wasmssa.const"() <{value = 8.000000e+00 : f32}> : () -> f32
    "wasmssa.local_set"(%9, %11) : (!wasmssa<local ref to f32>, f32) -> ()
    %12 = "wasmssa.local_get"(%9) : (!wasmssa<local ref to f32>) -> f32
    %13 = "wasmssa.const"() <{value = 1.200000e+01 : f32}> : () -> f32
    %14 = "wasmssa.local_tee"(%10, %13) : (!wasmssa<local ref to f32>, f32) -> f32
    %15 = "wasmssa.add"(%12, %14) : (f32, f32) -> f32
    "wasmssa.return"(%15) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "func_1"}> ({
    %2 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %3 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %4 = "wasmssa.const"() <{value = 8 : i32}> : () -> i32
    "wasmssa.local_set"(%2, %4) : (!wasmssa<local ref to i32>, i32) -> ()
    %5 = "wasmssa.local_get"(%2) : (!wasmssa<local ref to i32>) -> i32
    %6 = "wasmssa.const"() <{value = 12 : i32}> : () -> i32
    %7 = "wasmssa.local_tee"(%3, %6) : (!wasmssa<local ref to i32>, i32) -> i32
    %8 = "wasmssa.add"(%5, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
    "wasmssa.local_set"(%arg0, %0) : (!wasmssa<local ref to i32>, i32) -> ()
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_combined_1 {
            input: r#"wasmssa.func @div_i32_si(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%0 = wasmssa.div_si %v0 %v1 : i32
wasmssa.return %0 : i32
}

wasmssa.func @div_i64_si(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
%v0 = wasmssa.local_get %arg0 : ref to i64
%v1 = wasmssa.local_get %arg1 : ref to i64
%0 = wasmssa.div_si %v0 %v1 : i64
wasmssa.return %0 : i64
}

wasmssa.func @div_i32_ui(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%0 = wasmssa.div_ui %v0 %v1 : i32
wasmssa.return %0 : i32
}

wasmssa.func @div_i64_ui(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
%v0 = wasmssa.local_get %arg0 : ref to i64
%v1 = wasmssa.local_get %arg1 : ref to i64
%0 = wasmssa.div_ui %v0 %v1 : i64
wasmssa.return %0 : i64
}

wasmssa.func @div_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
%v0 = wasmssa.local_get %arg0 : ref to f32
%v1 = wasmssa.local_get %arg1 : ref to f32
%0 = wasmssa.div %v0 %v1 : f32
wasmssa.return %0 : f32
}

wasmssa.func @div_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
%v0 = wasmssa.local_get %arg0 : ref to f64
%v1 = wasmssa.local_get %arg1 : ref to f64
%0 = wasmssa.div %v0 %v1 : f64
wasmssa.return %0 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @div_i32_si(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.div_si %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func @div_i64_si(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.div_si %0 %1 : i64
    wasmssa.return %2 : i64
  }
  wasmssa.func @div_i32_ui(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.div_ui %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func @div_i64_ui(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.div_ui %0 %1 : i64
    wasmssa.return %2 : i64
  }
  wasmssa.func @div_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.div %0 %1 : f32
    wasmssa.return %2 : f32
  }
  wasmssa.func @div_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.local_get %arg1 : ref to f64
    %2 = wasmssa.div %0 %1 : f64
    wasmssa.return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "div_i32_si"}> ({
  ^bb0(%arg10: !wasmssa<local ref to i32>, %arg11: !wasmssa<local ref to i32>):
    %15 = "wasmssa.local_get"(%arg10) : (!wasmssa<local ref to i32>) -> i32
    %16 = "wasmssa.local_get"(%arg11) : (!wasmssa<local ref to i32>) -> i32
    %17 = "wasmssa.div_si"(%15, %16) : (i32, i32) -> i32
    "wasmssa.return"(%17) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i64, i64) -> i64, sym_name = "div_i64_si"}> ({
  ^bb0(%arg8: !wasmssa<local ref to i64>, %arg9: !wasmssa<local ref to i64>):
    %12 = "wasmssa.local_get"(%arg8) : (!wasmssa<local ref to i64>) -> i64
    %13 = "wasmssa.local_get"(%arg9) : (!wasmssa<local ref to i64>) -> i64
    %14 = "wasmssa.div_si"(%12, %13) : (i64, i64) -> i64
    "wasmssa.return"(%14) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "div_i32_ui"}> ({
  ^bb0(%arg6: !wasmssa<local ref to i32>, %arg7: !wasmssa<local ref to i32>):
    %9 = "wasmssa.local_get"(%arg6) : (!wasmssa<local ref to i32>) -> i32
    %10 = "wasmssa.local_get"(%arg7) : (!wasmssa<local ref to i32>) -> i32
    %11 = "wasmssa.div_ui"(%9, %10) : (i32, i32) -> i32
    "wasmssa.return"(%11) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i64, i64) -> i64, sym_name = "div_i64_ui"}> ({
  ^bb0(%arg4: !wasmssa<local ref to i64>, %arg5: !wasmssa<local ref to i64>):
    %6 = "wasmssa.local_get"(%arg4) : (!wasmssa<local ref to i64>) -> i64
    %7 = "wasmssa.local_get"(%arg5) : (!wasmssa<local ref to i64>) -> i64
    %8 = "wasmssa.div_ui"(%6, %7) : (i64, i64) -> i64
    "wasmssa.return"(%8) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f32, f32) -> f32, sym_name = "div_f32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to f32>, %arg3: !wasmssa<local ref to f32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to f32>) -> f32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to f32>) -> f32
    %5 = "wasmssa.div"(%3, %4) : (f32, f32) -> f32
    "wasmssa.return"(%5) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f64, f64) -> f64, sym_name = "div_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f64>) -> f64
    %2 = "wasmssa.div"(%0, %1) : (f64, f64) -> f64
    "wasmssa.return"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_combined_2 {
            input: r#"module {
  wasmssa.import_global "from_js" from "env" as @global_0 : i32

  wasmssa.global @global_1 i32 : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_2 i32 mutable : {
    %0 = wasmssa.const 17 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_3 i32 mutable : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_4 i32 : {
    %0 = wasmssa.global_get @global_0 : i32
    wasmssa.return %0 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.import_global "from_js" from "env" as @global_0 : i32
  wasmssa.global @global_1 i32 : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_2 i32 mutable : {
    %0 = wasmssa.const 17 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_3 i32 mutable : {
    %0 = wasmssa.const 10 : i32
    wasmssa.return %0 : i32
  }
  wasmssa.global @global_4 i32 : {
    %0 = wasmssa.global_get @global_0 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.import_global"() <{importName = "from_js", moduleName = "env", sym_name = "global_0", type = i32}> : () -> ()
  "wasmssa.global"() <{sym_name = "global_1", type = i32}> ({
    %3 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_2", type = i32}> ({
    %2 = "wasmssa.const"() <{value = 17 : i32}> : () -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{isMutable, sym_name = "global_3", type = i32}> ({
    %1 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
  "wasmssa.global"() <{sym_name = "global_4", type = i32}> ({
    %0 = "wasmssa.global_get"() <{global = @global_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_0 {
            input: r#"wasmssa.func @func_0(%arg0 : !wasmssa<local ref to i32>) -> i32 {
  %cond = wasmssa.local_get %arg0 : ref to i32
  wasmssa.if %cond : {
    %c0 = wasmssa.const 0.5 : f32
    wasmssa.block_return %c0 : f32
  } else {
   %c1 = wasmssa.const 0.25 : f32
   wasmssa.block_return %c1 : f32
  } >^bb1
 ^bb1(%retVal: f32):
  wasmssa.return %retVal : f32
}

wasmssa.func @func_1(%arg0 : !wasmssa<local ref to i32>) -> i32 {
  %cond = wasmssa.local_get %arg0 : ref to i32
  %var = wasmssa.local of type i32
  %zero = wasmssa.const 0
  wasmssa.if %cond : {
    %c1 = wasmssa.const 1 : i32
    wasmssa.local_set %var : ref to i32 to %c1 : i32
    wasmssa.block_return
  } >^bb1
 ^bb1:
  %res = wasmssa.local_get %var : ref to i32
  wasmssa.return %res : i32
}
"#,
            custom: r#"module {
  wasmssa.func @func_0(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.if %0 : {
      %2 = wasmssa.const 5.000000e-01 : f32
      wasmssa.block_return %2 : f32
    } "else "{
      %2 = wasmssa.const 2.500000e-01 : f32
      wasmssa.block_return %2 : f32
    }> ^bb1
  ^bb1(%1: f32):  // pred: ^bb0
    wasmssa.return %1 : f32
  }
  wasmssa.func @func_1(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 0 : i64
    wasmssa.if %0 : {
      %4 = wasmssa.const 1 : i32
      wasmssa.local_set %1 : ref to i32 to %4 : i32
      wasmssa.block_return
    } > ^bb1
  ^bb1:  // pred: ^bb0
    %3 = wasmssa.local_get %1 : ref to i32
    wasmssa.return %3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_0"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %5 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.if"(%5)[^bb1] ({
      %8 = "wasmssa.const"() <{value = 5.000000e-01 : f32}> : () -> f32
      "wasmssa.block_return"(%8) : (f32) -> ()
    }, {
      %7 = "wasmssa.const"() <{value = 2.500000e-01 : f32}> : () -> f32
      "wasmssa.block_return"(%7) : (f32) -> ()
    }) : (i32) -> ()
  ^bb1(%6: f32):  // pred: ^bb0
    "wasmssa.return"(%6) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_1"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %2 = "wasmssa.const"() <{value = 0 : i64}> : () -> i64
    "wasmssa.if"(%0)[^bb1] ({
      %4 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.local_set"(%1, %4) : (!wasmssa<local ref to i32>, i32) -> ()
      "wasmssa.block_return"() : () -> ()
    }, {
    }) : (i32) -> ()
  ^bb1:  // pred: ^bb0
    %3 = "wasmssa.local_get"(%1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_1 {
            input: r#"wasmssa.func @neg_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %val = wasmssa.local_get %arg0 : ref to f32
    %op = wasmssa.neg %val : f32
    wasmssa.return %op : f32
}

wasmssa.func @neg_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %val = wasmssa.local_get %arg0 : ref to f64
    %op = wasmssa.neg %val : f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func @neg_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.neg %0 : f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @neg_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.neg %0 : f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (f32) -> f32, sym_name = "neg_f32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to f32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f32>) -> f32
    %3 = "wasmssa.neg"(%2) : (f32) -> f32
    "wasmssa.return"(%3) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f64) -> f64, sym_name = "neg_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.neg"(%0) : (f64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_2 {
            input: r#"wasmssa.func exported @callee(%arg0: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
wasmssa.return %v0 : i32
}

wasmssa.func exported @caller(%arg0: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%0 = wasmssa.call @callee (%v0) : (i32) -> i32
wasmssa.return %0 : i32
}

wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = () -> (i32)}

wasmssa.func exported @user_of_func0() -> i32 {
%0 = wasmssa.call @func_0 : () -> i32
wasmssa.return %0 : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @callee(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %0 : i32
  }
  wasmssa.func exported @caller(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.call @callee(%0) : (i32) -> i32
    wasmssa.return %1 : i32
  }
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = () -> i32}
  wasmssa.func exported @user_of_func0() -> i32 {
    %0 = wasmssa.call @func_0 : () -> i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "callee"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "caller"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.call"(%1) <{callee = @callee}> : (i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = () -> i32}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "user_of_func0"}> ({
    %0 = "wasmssa.call"() <{callee = @func_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_3 {
            input: r#"wasmssa.func exported @rem_ui_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0: ref to i32
    %v1 = wasmssa.local_get %arg1: ref to i32
    %rem = wasmssa.rem_ui %v0 %v1 : i32
    wasmssa.return %rem : i32
}

wasmssa.func exported @rem_si_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0: ref to i32
    %v1 = wasmssa.local_get %arg1: ref to i32
    %rem = wasmssa.rem_si %v0 %v1 : i32
    wasmssa.return %rem : i32
}

wasmssa.func exported @rem_ui_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0: ref to i64
    %v1 = wasmssa.local_get %arg1: ref to i64
    %rem = wasmssa.rem_ui %v0 %v1 : i64
    wasmssa.return %rem : i64
}

wasmssa.func exported @rem_si_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0: ref to i64
    %v1 = wasmssa.local_get %arg1: ref to i64
    %rem = wasmssa.rem_si %v0 %v1 : i64
    wasmssa.return %rem : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @rem_ui_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.rem_ui %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @rem_si_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.rem_si %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @rem_ui_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.rem_ui %0 %1 : i64
    wasmssa.return %2 : i64
  }
  wasmssa.func exported @rem_si_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.rem_si %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "rem_ui_32"}> ({
  ^bb0(%arg6: !wasmssa<local ref to i32>, %arg7: !wasmssa<local ref to i32>):
    %9 = "wasmssa.local_get"(%arg6) : (!wasmssa<local ref to i32>) -> i32
    %10 = "wasmssa.local_get"(%arg7) : (!wasmssa<local ref to i32>) -> i32
    %11 = "wasmssa.rem_ui"(%9, %10) : (i32, i32) -> i32
    "wasmssa.return"(%11) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "rem_si_32"}> ({
  ^bb0(%arg4: !wasmssa<local ref to i32>, %arg5: !wasmssa<local ref to i32>):
    %6 = "wasmssa.local_get"(%arg4) : (!wasmssa<local ref to i32>) -> i32
    %7 = "wasmssa.local_get"(%arg5) : (!wasmssa<local ref to i32>) -> i32
    %8 = "wasmssa.rem_si"(%6, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "rem_ui_64"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i64>, %arg3: !wasmssa<local ref to i64>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i64>) -> i64
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i64>) -> i64
    %5 = "wasmssa.rem_ui"(%3, %4) : (i64, i64) -> i64
    "wasmssa.return"(%5) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "rem_si_64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.rem_si"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_4 {
            input: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 :  ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i64) -> i32, sym_name = "i64_wrap"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.wrap"(%0) : (i64) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_5 {
            input: r#"wasmssa.func @mul_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%0 = wasmssa.mul %v0 %v1 : i32
wasmssa.return %0 : i32
}
"#,
            custom: r#"module {
  wasmssa.func @mul_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.mul %0 %1 : i32
    wasmssa.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "mul_i32"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.mul"(%0, %1) : (i32, i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_6 {
            input: r#"wasmssa.func @func_1(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%res = wasmssa.sub %v0 %v1 : i32
wasmssa.return %res : i32
}
"#,
            custom: r#"module {
  wasmssa.func @func_1(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.sub %0 %1 : i32
    wasmssa.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "func_1"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.sub"(%0, %1) : (i32, i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_7 {
            input: r#"wasmssa.func @abs_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %val = wasmssa.local_get %arg0 : ref to f32
    %op = wasmssa.abs %val : f32
    wasmssa.return %op : f32
}

wasmssa.func @abs_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %val = wasmssa.local_get %arg0 : ref to f64
    %op = wasmssa.abs %val : f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func @abs_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.abs %0 : f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @abs_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.abs %0 : f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (f32) -> f32, sym_name = "abs_f32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to f32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f32>) -> f32
    %3 = "wasmssa.abs"(%2) : (f32) -> f32
    "wasmssa.return"(%3) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f64) -> f64, sym_name = "abs_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.abs"(%0) : (f64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_8 {
            input: r#"wasmssa.func @sqrt_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %local = wasmssa.local_get %arg0 : ref to f32
    %op = wasmssa.sqrt %local : f32
    wasmssa.return %op : f32
}

wasmssa.func @sqrt_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %local = wasmssa.local_get %arg0 : ref to f64
    %op = wasmssa.sqrt %local : f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func @sqrt_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.sqrt %0 : f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @sqrt_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.sqrt %0 : f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (f32) -> f32, sym_name = "sqrt_f32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to f32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f32>) -> f32
    %3 = "wasmssa.sqrt"(%2) : (f32) -> f32
    "wasmssa.return"(%3) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f64) -> f64, sym_name = "sqrt_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.sqrt"(%0) : (f64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_9 {
            input: r#"wasmssa.func exported @clz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %op = wasmssa.clz %v0 : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @clz_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %op = wasmssa.clz %v0 : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @clz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.clz %0 : i32
    wasmssa.return %1 : i32
  }
  wasmssa.func exported @clz_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.clz %0 : i64
    wasmssa.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "clz_i32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %3 = "wasmssa.clz"(%2) : (i32) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64) -> i64, sym_name = "clz_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.clz"(%0) : (i64) -> i64
    "wasmssa.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_10 {
            input: r#"wasmssa.func exported @ctz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %op = wasmssa.ctz %v0 : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @ctz_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %op = wasmssa.ctz %v0 : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @ctz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.ctz %0 : i32
    wasmssa.return %1 : i32
  }
  wasmssa.func exported @ctz_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.ctz %0 : i64
    wasmssa.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "ctz_i32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %3 = "wasmssa.ctz"(%2) : (i32) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64) -> i64, sym_name = "ctz_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.ctz"(%0) : (i64) -> i64
    "wasmssa.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_11 {
            input: r#"wasmssa.func exported @popcnt_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %v = wasmssa.local_get %arg0 : ref to i32
    %op = wasmssa.popcnt %v : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @popcnt_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %v = wasmssa.local_get %arg0 : ref to i64
    %op = wasmssa.popcnt %v : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @popcnt_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.popcnt %0 : i32
    wasmssa.return %1 : i32
  }
  wasmssa.func exported @popcnt_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.popcnt %0 : i64
    wasmssa.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "popcnt_i32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %3 = "wasmssa.popcnt"(%2) : (i32) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64) -> i64, sym_name = "popcnt_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.popcnt"(%0) : (i64) -> i64
    "wasmssa.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_12 {
            input: r#"wasmssa.func @xor_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %xor = wasmssa.xor %v0 %v1 : i32
    wasmssa.return %xor : i32
}

wasmssa.func @xor_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %xor = wasmssa.xor %v0 %v1 : i64
    wasmssa.return %xor : i64
}
"#,
            custom: r#"module {
  wasmssa.func @xor_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.xor %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func @xor_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.xor %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "xor_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.xor"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i64, i64) -> i64, sym_name = "xor_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.xor"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_13 {
            input: r#"wasmssa.func exported @or_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %or = wasmssa.or %v0 %v1 : i32
    wasmssa.return %or : i32
}

wasmssa.func exported @or_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %or = wasmssa.or %v0 %v1 : i64
    wasmssa.return %or : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @or_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.or %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @or_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.or %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "or_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.or"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "or_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.or"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_14 {
            input: r#"wasmssa.func exported @max_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %v0 = wasmssa.local_get %arg0 : ref to f32
    %v1 = wasmssa.local_get %arg1 : ref to f32
    %op = wasmssa.max %v0 %v1 : f32
    wasmssa.return %op : f32
}

wasmssa.func exported @max_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %v0 = wasmssa.local_get %arg0 : ref to f64
    %v1 = wasmssa.local_get %arg1 : ref to f64
    %op = wasmssa.max %v0 %v1 : f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func exported @max_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.max %0 %1 : f32
    wasmssa.return %2 : f32
  }
  wasmssa.func exported @max_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.local_get %arg1 : ref to f64
    %2 = wasmssa.max %0 %1 : f64
    wasmssa.return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (f32, f32) -> f32, sym_name = "max_f32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to f32>, %arg3: !wasmssa<local ref to f32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to f32>) -> f32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to f32>) -> f32
    %5 = "wasmssa.max"(%3, %4) : (f32, f32) -> f32
    "wasmssa.return"(%5) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (f64, f64) -> f64, sym_name = "max_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f64>) -> f64
    %2 = "wasmssa.max"(%0, %1) : (f64, f64) -> f64
    "wasmssa.return"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_15 {
            input: r#"wasmssa.func exported @min_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %v0 = wasmssa.local_get %arg0 : ref to f32
    %v1 = wasmssa.local_get %arg1 : ref to f32
    %op = wasmssa.min %v0 %v1 : f32
    wasmssa.return %op : f32
}

wasmssa.func exported @min_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %v0 = wasmssa.local_get %arg0 : ref to f64
    %v1 = wasmssa.local_get %arg1 : ref to f64
    %op = wasmssa.min %v0 %v1 : f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func exported @min_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.min %0 %1 : f32
    wasmssa.return %2 : f32
  }
  wasmssa.func exported @min_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.local_get %arg1 : ref to f64
    %2 = wasmssa.min %0 %1 : f64
    wasmssa.return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (f32, f32) -> f32, sym_name = "min_f32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to f32>, %arg3: !wasmssa<local ref to f32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to f32>) -> f32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to f32>) -> f32
    %5 = "wasmssa.min"(%3, %4) : (f32, f32) -> f32
    "wasmssa.return"(%5) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (f64, f64) -> f64, sym_name = "min_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f64>) -> f64
    %2 = "wasmssa.min"(%0, %1) : (f64, f64) -> f64
    "wasmssa.return"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_16 {
            input: r#"wasmssa.func exported @and_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %and = wasmssa.and %v0 %v1 : i32
    wasmssa.return %and : i32
}

wasmssa.func exported @and_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %and = wasmssa.and %v0 %v1 : i64
    wasmssa.return %and : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @and_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.and %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @and_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.and %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "and_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.and"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "and_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.and"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_17 {
            input: r#"wasmssa.func exported @shl_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %op = wasmssa.shl %v0 by %v1 bits : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @shl_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %op = wasmssa.shl %v0 by %v1 bits : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @shl_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.shl %0 by %1 bits : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @shl_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.shl %0 by %1 bits : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "shl_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.shl"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "shl_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.shl"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_18 {
            input: r#"wasmssa.func exported @copysign_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %v0 = wasmssa.local_get %arg0 : ref to f32
    %v1 = wasmssa.local_get %arg1 : ref to f32
    %op = wasmssa.copysign %v0 %v1: f32
    wasmssa.return %op : f32
}

wasmssa.func exported @copysign_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %v0 = wasmssa.local_get %arg0 : ref to f64
    %v1 = wasmssa.local_get %arg1 : ref to f64
    %op = wasmssa.copysign %v0 %v1: f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func exported @copysign_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.copysign %0 %1 : f32
    wasmssa.return %2 : f32
  }
  wasmssa.func exported @copysign_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.local_get %arg1 : ref to f64
    %2 = wasmssa.copysign %0 %1 : f64
    wasmssa.return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (f32, f32) -> f32, sym_name = "copysign_f32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to f32>, %arg3: !wasmssa<local ref to f32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to f32>) -> f32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to f32>) -> f32
    %5 = "wasmssa.copysign"(%3, %4) : (f32, f32) -> f32
    "wasmssa.return"(%5) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (f64, f64) -> f64, sym_name = "copysign_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f64>) -> f64
    %2 = "wasmssa.copysign"(%0, %1) : (f64, f64) -> f64
    "wasmssa.return"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_19 {
            input: r#"wasmssa.func exported @shr_s_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %op = wasmssa.shr_s %v0 by %v1 bits : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @shr_s_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %op = wasmssa.shr_s %v0 by %v1 bits : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @shr_s_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.shr_s %0 by %1 bits : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @shr_s_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.shr_s %0 by %1 bits : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "shr_s_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.shr_s"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "shr_s_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.shr_s"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_20 {
            input: r#"wasmssa.func exported @shr_u_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %op = wasmssa.shr_u %v0 by %v1 bits : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @shr_u_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %op = wasmssa.shr_u %v0 by %v1 bits : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @shr_u_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.shr_u %0 by %1 bits : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @shr_u_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.shr_u %0 by %1 bits : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "shr_u_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.shr_u"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "shr_u_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.shr_u"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_21 {
            input: r#"module {
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_func "bar" from "my_module" as @func_1 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_table "table" from "my_module" as @table_0 {sym_visibility = "nested", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
  wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>, sym_visibility = "nested"}
  wasmssa.import_global "glob" from "my_module" as @global_0 : i32
  wasmssa.import_global "glob_mut" from "my_other_module" as @global_1 mutable : i32
}
"#,
            custom: r#"module {
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_func "bar" from "my_module" as @func_1 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_table "table" from "my_module" as @table_0 {sym_visibility = "nested", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
  wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>, sym_visibility = "nested"}
  wasmssa.import_global "glob" from "my_module" as @global_0 : i32
  wasmssa.import_global "glob_mut" from "my_other_module" as @global_1 mutable : i32
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = (i32) -> ()}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_func"() <{importName = "bar", moduleName = "my_module", sym_name = "func_1", type = (i32) -> ()}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_table"() <{importName = "table", moduleName = "my_module", sym_name = "table_0", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_mem"() <{importName = "mem", limits = !wasmssa<limit[2:]>, moduleName = "my_module", sym_name = "mem_0"}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_global"() <{importName = "glob", moduleName = "my_module", sym_name = "global_0", type = i32}> : () -> ()
  "wasmssa.import_global"() <{importName = "glob_mut", isMutable, moduleName = "my_other_module", sym_name = "global_1", type = i32}> : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_22 {
            input: r#"wasmssa.func @convert_i32_u_to_f32() -> f32 {
  %0 = wasmssa.const 10 : i32
  %1 = wasmssa.convert_u %0 : i32 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i32_s_to_f32() -> f32 {
  %0 = wasmssa.const 42 : i32
  %1 = wasmssa.convert_s %0 : i32 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i64_u_to_f32() -> f32 {
  %0 = wasmssa.const 17 : i64
  %1 = wasmssa.convert_u %0 : i64 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i64s_to_f32() -> f32 {
  %0 = wasmssa.const 10 : i64
  %1 = wasmssa.convert_s %0 : i64 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i32_u_to_f64() -> f64 {
  %0 = wasmssa.const 10 : i32
  %1 = wasmssa.convert_u %0 : i32 to f64
  wasmssa.return %1 : f64
}

wasmssa.func @convert_i32_s_to_f64() -> f64 {
  %0 = wasmssa.const 42 : i32
  %1 = wasmssa.convert_s %0 : i32 to f64
  wasmssa.return %1 : f64
}

wasmssa.func @convert_i64_u_to_f64() -> f64 {
  %0 = wasmssa.const 17 : i64
  %1 = wasmssa.convert_u %0 : i64 to f64
  wasmssa.return %1 : f64
}

wasmssa.func @convert_i64s_to_f64() -> f64 {
  %0 = wasmssa.const 10 : i64
  %1 = wasmssa.convert_s %0 : i64 to f64
  wasmssa.return %1 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @convert_i32_u_to_f32() -> f32 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.convert_u %0 : i32 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i32_s_to_f32() -> f32 {
    %0 = wasmssa.const 42 : i32
    %1 = wasmssa.convert_s %0 : i32 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i64_u_to_f32() -> f32 {
    %0 = wasmssa.const 17 : i64
    %1 = wasmssa.convert_u %0 : i64 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i64s_to_f32() -> f32 {
    %0 = wasmssa.const 10 : i64
    %1 = wasmssa.convert_s %0 : i64 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i32_u_to_f64() -> f64 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.convert_u %0 : i32 to f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @convert_i32_s_to_f64() -> f64 {
    %0 = wasmssa.const 42 : i32
    %1 = wasmssa.convert_s %0 : i32 to f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @convert_i64_u_to_f64() -> f64 {
    %0 = wasmssa.const 17 : i64
    %1 = wasmssa.convert_u %0 : i64 to f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @convert_i64s_to_f64() -> f64 {
    %0 = wasmssa.const 10 : i64
    %1 = wasmssa.convert_s %0 : i64 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i32_u_to_f32"}> ({
    %14 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %15 = "wasmssa.convert_u"(%14) : (i32) -> f32
    "wasmssa.return"(%15) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i32_s_to_f32"}> ({
    %12 = "wasmssa.const"() <{value = 42 : i32}> : () -> i32
    %13 = "wasmssa.convert_s"(%12) : (i32) -> f32
    "wasmssa.return"(%13) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i64_u_to_f32"}> ({
    %10 = "wasmssa.const"() <{value = 17 : i64}> : () -> i64
    %11 = "wasmssa.convert_u"(%10) : (i64) -> f32
    "wasmssa.return"(%11) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i64s_to_f32"}> ({
    %8 = "wasmssa.const"() <{value = 10 : i64}> : () -> i64
    %9 = "wasmssa.convert_s"(%8) : (i64) -> f32
    "wasmssa.return"(%9) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i32_u_to_f64"}> ({
    %6 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %7 = "wasmssa.convert_u"(%6) : (i32) -> f64
    "wasmssa.return"(%7) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i32_s_to_f64"}> ({
    %4 = "wasmssa.const"() <{value = 42 : i32}> : () -> i32
    %5 = "wasmssa.convert_s"(%4) : (i32) -> f64
    "wasmssa.return"(%5) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i64_u_to_f64"}> ({
    %2 = "wasmssa.const"() <{value = 17 : i64}> : () -> i64
    %3 = "wasmssa.convert_u"(%2) : (i64) -> f64
    "wasmssa.return"(%3) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i64s_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 10 : i64}> : () -> i64
    %1 = "wasmssa.convert_s"(%0) : (i64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_23 {
            input: r#"wasmssa.func @promote_f32_to_f64() -> f64 {
  %0 = wasmssa.const 3.14 : f32
  %1 = wasmssa.promote %0 : f32 to f64
  wasmssa.return %1 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @promote_f32_to_f64() -> f64 {
    %0 = wasmssa.const 3.140000e+00 : f32
    %1 = wasmssa.promote %0 : f32 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "promote_f32_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_24 {
            input: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_0"}> ({
    %0 = "wasmssa.const"() <{value = 2.240000e+00 : f64}> : () -> f64
    %1 = "wasmssa.demote"(%0) : (f64) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_25 {
            input: r#"module {
  wasmssa.func @func_0() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.floor %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @func_1() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.floor %0 : f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_0() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.floor %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @func_1() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.floor %0 : f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "func_0"}> ({
    %2 = "wasmssa.const"() <{value = -1.210000e+01 : f64}> : () -> f64
    %3 = "wasmssa.floor"(%2) : (f64) -> f64
    "wasmssa.return"(%3) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_1"}> ({
    %0 = "wasmssa.const"() <{value = 1.618000e+00 : f32}> : () -> f32
    %1 = "wasmssa.floor"(%0) : (f32) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_26 {
            input: r#"module {
  wasmssa.func @func_4() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.trunc %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @func_5() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.trunc %0 : f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_4() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.trunc %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @func_5() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.trunc %0 : f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "func_4"}> ({
    %2 = "wasmssa.const"() <{value = -1.210000e+01 : f64}> : () -> f64
    %3 = "wasmssa.trunc"(%2) : (f64) -> f64
    "wasmssa.return"(%3) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_5"}> ({
    %0 = "wasmssa.const"() <{value = 1.618000e+00 : f32}> : () -> f32
    %1 = "wasmssa.trunc"(%0) : (f32) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_27 {
            input: r#"module {
  wasmssa.func exported @func_0() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.ceil %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func exported @func_1() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.ceil %0 : f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func exported @func_0() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.ceil %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func exported @func_1() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.ceil %0 : f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = () -> f64, sym_name = "func_0"}> ({
    %2 = "wasmssa.const"() <{value = -1.210000e+01 : f64}> : () -> f64
    %3 = "wasmssa.ceil"(%2) : (f64) -> f64
    "wasmssa.return"(%3) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> f32, sym_name = "func_1"}> ({
    %0 = "wasmssa.const"() <{value = 1.618000e+00 : f32}> : () -> f32
    %1 = "wasmssa.ceil"(%0) : (f32) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_28 {
            input: r#"module {
  wasmssa.func @i32.reinterpret_f32() -> i32 {
    %0 = wasmssa.const -1.000000e+00 : f32
    %1 = wasmssa.reinterpret %0 : f32 as i32
    wasmssa.return %1 : i32
  }

  wasmssa.func @i64.reinterpret_f64() -> i64 {
    %0 = wasmssa.const -1.000000e+00 : f64
    %1 = wasmssa.reinterpret %0 : f64 as i64
    wasmssa.return %1 : i64
  }

  wasmssa.func @f32.reinterpret_i32() -> f32 {
    %0 = wasmssa.const -1 : i32
    %1 = wasmssa.reinterpret %0 : i32 as f32
    wasmssa.return %1 : f32
  }

  wasmssa.func @f64.reinterpret_i64() -> f64 {
    %0 = wasmssa.const -1 : i64
    %1 = wasmssa.reinterpret %0 : i64 as f64
    wasmssa.return %1 : f64
  }
}
"#,
            custom: r#"module {
  wasmssa.func @i32.reinterpret_f32() -> i32 {
    %0 = wasmssa.const -1.000000e+00 : f32
    %1 = wasmssa.reinterpret %0 : f32 as i32
    wasmssa.return %1 : i32
  }
  wasmssa.func @i64.reinterpret_f64() -> i64 {
    %0 = wasmssa.const -1.000000e+00 : f64
    %1 = wasmssa.reinterpret %0 : f64 as i64
    wasmssa.return %1 : i64
  }
  wasmssa.func @f32.reinterpret_i32() -> f32 {
    %0 = wasmssa.const -1 : i32
    %1 = wasmssa.reinterpret %0 : i32 as f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @f64.reinterpret_i64() -> f64 {
    %0 = wasmssa.const -1 : i64
    %1 = wasmssa.reinterpret %0 : i64 as f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "i32.reinterpret_f32"}> ({
    %6 = "wasmssa.const"() <{value = -1.000000e+00 : f32}> : () -> f32
    %7 = "wasmssa.reinterpret"(%6) : (f32) -> i32
    "wasmssa.return"(%7) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> i64, sym_name = "i64.reinterpret_f64"}> ({
    %4 = "wasmssa.const"() <{value = -1.000000e+00 : f64}> : () -> f64
    %5 = "wasmssa.reinterpret"(%4) : (f64) -> i64
    "wasmssa.return"(%5) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "f32.reinterpret_i32"}> ({
    %2 = "wasmssa.const"() <{value = -1 : i32}> : () -> i32
    %3 = "wasmssa.reinterpret"(%2) : (i32) -> f32
    "wasmssa.return"(%3) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "f64.reinterpret_i64"}> ({
    %0 = "wasmssa.const"() <{value = -1 : i64}> : () -> i64
    %1 = "wasmssa.reinterpret"(%0) : (i64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_29 {
            input: r#"wasmssa.table exported @tab0 !wasmssa<tabletype !wasmssa.externref [0:65536]>

wasmssa.table @tab1 !wasmssa<tabletype !wasmssa.funcref [348:]>
"#,
            custom: r#"module {
  wasmssa.table exported @tab0 !wasmssa<tabletype !wasmssa.externref [0: 65536]>
  wasmssa.table @tab1 !wasmssa<tabletype !wasmssa.funcref [348:]>
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.table"() <{exported, sym_name = "tab0", type = !wasmssa<tabletype !wasmssa.externref [0: 65536]>}> : () -> ()
  "wasmssa.table"() <{sym_name = "tab1", type = !wasmssa<tabletype !wasmssa.funcref [348:]>}> : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_30 {
            input: r#"wasmssa.memory @mem1 !wasmssa<limit[512:]>

wasmssa.memory exported @mem2 !wasmssa<limit[0:65536]>
"#,
            custom: r#"module {
  wasmssa.memory @mem1 !wasmssa<limit[512:]>
  wasmssa.memory exported @mem2 !wasmssa<limit[0: 65536]>
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.memory"() <{limits = !wasmssa<limit[512:]>, sym_name = "mem1"}> : () -> ()
  "wasmssa.memory"() <{exported, limits = !wasmssa<limit[0: 65536]>, sym_name = "mem2"}> : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_31 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.eq"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.eq %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.eq"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_32 {
            input: r#"func.func @f(%a0: i32) {
  %r = "wasmssa.eqz"(%a0) : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = wasmssa.eqz %arg0 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "wasmssa.eqz"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_33 {
            input: r#"func.func @f(%b: i32) {
  %a = wasmssa.extend_i32_s %b to i64
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = wasmssa.extend_i32_s %arg0 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "wasmssa.extend_i32_s"(%arg0) : (i32) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_34 {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "wasmssa.ge"(%a0, %a1) : (f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = wasmssa.ge %arg0 %arg1 : f32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "wasmssa.ge"(%arg0, %arg1) : (f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_35 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.ge_si"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.ge_si %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.ge_si"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_36 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.ge_ui"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.ge_ui %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.ge_ui"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_37 {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "wasmssa.gt"(%a0, %a1) : (f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = wasmssa.gt %arg0 %arg1 : f32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "wasmssa.gt"(%arg0, %arg1) : (f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_38 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.gt_si"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.gt_si %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.gt_si"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_39 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.gt_ui"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.gt_ui %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.gt_ui"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_40 {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "wasmssa.le"(%a0, %a1) : (f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = wasmssa.le %arg0 %arg1 : f32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "wasmssa.le"(%arg0, %arg1) : (f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_41 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.le_si"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.le_si %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.le_si"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_42 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.le_ui"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.le_ui %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.le_ui"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_43 {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "wasmssa.lt"(%a0, %a1) : (f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = wasmssa.lt %arg0 %arg1 : f32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "wasmssa.lt"(%arg0, %arg1) : (f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_44 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.lt_si"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.lt_si %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.lt_si"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_45 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.lt_ui"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.lt_ui %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.lt_ui"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_46 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.ne"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.ne %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.ne"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_47 {
            input: r#"func.func @f(%a0: f32) {
  %r = "wasmssa.nearest"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = wasmssa.nearest %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "wasmssa.nearest"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_48 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.rotl"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.rotl %arg0 by %arg1 bits : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.rotl"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_49 {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.rotr"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.rotr %arg0 by %arg1 bits : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.rotr"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_50 {
            input: r#"func.func @f(%b: f32) {
  %a = wasmssa.trunc_si %b : f32 to i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = wasmssa.trunc_si %arg0 : f32 to i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "wasmssa.trunc_si"(%arg0) : (f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_51 {
            input: r#"func.func @f(%b: f32) {
  %a = wasmssa.trunc_ui %b : f32 to i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = wasmssa.trunc_ui %arg0 : f32 to i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "wasmssa.trunc_ui"(%arg0) : (f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify wasmssa_rule_cover_0 {
            input: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = () -> f32, sym_name = "func_0"}> ({
    %9 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %10 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %11 = "wasmssa.const"() <{value = 8.000000e+00 : f32}> : () -> f32
    "wasmssa.local_set"(%9, %11) : (!wasmssa<local ref to f32>, f32) -> ()
    %12 = "wasmssa.local_get"(%9) : (!wasmssa<local ref to f32>) -> f32
    %13 = "wasmssa.const"() <{value = 1.200000e+01 : f32}> : () -> f32
    %14 = "wasmssa.local_tee"(%10, %13) : (!wasmssa<local ref to f32>, f32) -> f32
    %15 = "wasmssa.add"(%12, %14) : (f32, f32) -> f32
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "func_1"}> ({
    %2 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %3 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %4 = "wasmssa.const"() <{value = 8 : i32}> : () -> i32
    "wasmssa.local_set"(%2, %4) : (!wasmssa<local ref to i32>, i32) -> ()
    %5 = "wasmssa.local_get"(%2) : (!wasmssa<local ref to i32>) -> i32
    %6 = "wasmssa.const"() <{value = 12 : i32}> : () -> i32
    %7 = "wasmssa.local_tee"(%3, %6) : (!wasmssa<local ref to i32>, i32) -> i32
    %8 = "wasmssa.add"(%5, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
    "wasmssa.local_set"(%arg0, %0) : (!wasmssa<local ref to i32>, i32) -> ()
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %6 = "wasmssa.add"(%3, %5) : (f32, f32) -> f32"#,
        }
        reject_verify wasmssa_rule_cover_1 {
            input: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_0"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %5 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.if"(%5)[^bb1] ({
      %8 = "wasmssa.const"() <{value = 5.000000e-01 : f32}> : () -> f32
    }, {
      %7 = "wasmssa.const"() <{value = 2.500000e-01 : f32}> : () -> f32
      "wasmssa.block_return"(%7) : (f32) -> ()
    }) : (i32) -> ()
  ^bb1(%6: f32):  // pred: ^bb0
    "wasmssa.return"(%6) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_1"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %2 = "wasmssa.const"() <{value = 0 : i64}> : () -> i64
    "wasmssa.if"(%0)[^bb1] ({
      %4 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.local_set"(%1, %4) : (!wasmssa<local ref to i32>, i32) -> ()
      "wasmssa.block_return"() : () -> ()
    }, {
    }) : (i32) -> ()
  ^bb1:  // pred: ^bb0
    %3 = "wasmssa.local_get"(%1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %3 = "wasmssa.const"() <{value = 5.000000e-01 : f32}> : () -> f32"#,
        }
        reject_verify wasmssa_rule_cover_2 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "wasmssa.func"() <{exported, functionType = () -> f32, sym_name = "func_0"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %9 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %10 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %11 = "wasmssa.const"() <{value = 8.000000e+00 : f32}> : () -> f32
    "wasmssa.local_set"(%9, %11) : (!wasmssa<local ref to f32>, f32) -> ()
    %12 = "wasmssa.local_get"(%9) : (!wasmssa<local ref to f32>) -> f32
    %13 = "wasmssa.const"() <{value = 1.200000e+01 : f32}> : () -> f32
    %14 = "wasmssa.local_tee"(%10, %13) : (!wasmssa<local ref to f32>, f32) -> f32
    %15 = "wasmssa.add"(%12, %14) : (f32, f32) -> f32
    "wasmssa.return"(%15) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "func_1"}> ({
    %2 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %3 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %4 = "wasmssa.const"() <{value = 8 : i32}> : () -> i32
    "wasmssa.local_set"(%2, %4) : (!wasmssa<local ref to i32>, i32) -> ()
    %5 = "wasmssa.local_get"(%2) : (!wasmssa<local ref to i32>) -> i32
    %6 = "wasmssa.const"() <{value = 12 : i32}> : () -> i32
    %7 = "wasmssa.local_tee"(%3, %6) : (!wasmssa<local ref to i32>, i32) -> i32
    %8 = "wasmssa.add"(%5, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
    "wasmssa.local_set"(%arg0, %0) : (!wasmssa<local ref to i32>, i32) -> ()
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept wasmssa_dialect_cover_52 {
            input: r#"wasmssa.func @f() -> i32 {
  wasmssa.block : {
    %c = wasmssa.const 1 : i32
    wasmssa.block_return %c : i32
  }> ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    wasmssa.block : {
      %1 = wasmssa.const 1 : i32
      wasmssa.block_return %1 : i32
    }> ^bb1
  ^bb1(%0: i32):  // pred: ^bb0
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    "wasmssa.block"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.block_return"(%1) : (i32) -> ()
    }) : () -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_53 {
            input: r#"wasmssa.func @f(%x: !wasmssa<local ref to i32>) -> i32 {
  wasmssa.block : {
    %c = wasmssa.const 1 : i32
    wasmssa.branch_if %c to level 0 else ^bb1
  ^bb1:
    wasmssa.block_return
  }> ^bb1
^bb1:
  %r = wasmssa.const 2 : i32
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f(%arg0: !wasmssa<local ref to i32>) -> i32 {
    wasmssa.block : {
      %1 = wasmssa.const 1 : i32
      wasmssa.branch_if %1 to level 0 else ^bb1
    ^bb1:  // pred: ^bb0
      wasmssa.block_return
    }> ^bb1
  ^bb1:  // pred: ^bb0
    %0 = wasmssa.const 2 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "f"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    "wasmssa.block"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.branch_if"(%1)[^bb1] <{exitLevel = 0 : ui32}> : (i32) -> ()
    ^bb1:  // pred: ^bb0
      "wasmssa.block_return"() : () -> ()
    }) : () -> ()
  ^bb1:  // pred: ^bb0
    %0 = "wasmssa.const"() <{value = 2 : i32}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_54 {
            input: r#"wasmssa.func @f() -> i32 {
  %c = wasmssa.const 10 : i32
  %r = wasmssa.extend 8 low bits from %c : i32
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.extend 8 : i64 low bits from %0 : i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %1 = "wasmssa.extend"(%0) <{bitsToTake = 8 : i64}> : (i32) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_55 {
            input: r#"wasmssa.func @f() -> i64 {
  %c = wasmssa.const 10 : i32
  %r = wasmssa.extend_i32_u %c to i64
  wasmssa.return %r : i64
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i64 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.extend_i32_u %0 to i64
    wasmssa.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i64, sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %1 = "wasmssa.extend_i32_u"(%0) : (i32) -> i64
    "wasmssa.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wasmssa_dialect_cover_56 {
            input: r#"wasmssa.func @f() -> i32 {
  wasmssa.loop : {
    %c = wasmssa.const 1 : i32
    wasmssa.block_return %c : i32
  }> ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    wasmssa.loop : {
      %1 = wasmssa.const 1 : i32
      wasmssa.block_return %1 : i32
    }> ^bb1
  ^bb1(%0: i32):  // pred: ^bb0
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    "wasmssa.loop"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.block_return"(%1) : (i32) -> ()
    }) : () -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
