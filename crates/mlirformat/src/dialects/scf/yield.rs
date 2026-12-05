#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `scf.yield`: loop yield and termination operation
///
/// The `scf.yield` operation yields an SSA value from the SCF dialect op region and
/// terminates the regions. The semantics of how the values are yielded is
/// defined by the parent operation.
/// If `scf.yield` has any operands, the operands must match the parent
/// operation's results.
/// If the parent operation defines no values, then the `scf.yield` may be
/// left out in the custom syntax and the builders will insert one implicitly.
/// Otherwise, it has to be present in the syntax to indicate which values are
/// yielded.
#[mlir::op(
    "scf.yield",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            crate::dialects::scf::ExecuteRegion,
            crate::dialects::scf::For,
            crate::dialects::scf::If,
            crate::dialects::scf::IndexSwitch,
            crate::dialects::scf::While
        ],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("results" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @empty_if1(%cond: i1) {
  scf.if %cond {
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_if1(%arg0: i1) {
    scf.if %arg0 {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "empty_if1"}> ({
  ^bb0(%arg0: i1):
    "scf.if"(%arg0) ({
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @empty_if2(%cond: i1) {
  scf.if %cond {
    scf.yield
  } else {
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_if2(%arg0: i1) {
    scf.if %arg0 {
    } else {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "empty_if2"}> ({
  ^bb0(%arg0: i1):
    "scf.if"(%arg0) ({
      "scf.yield"() : () -> ()
    }, {
      "scf.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @different_block_skipped(%cond: i1) {
  %alloc = memref.alloc() : memref<1024xf32>
  scf.if %cond {
    memref.dealloc %alloc : memref<1024xf32>
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @different_block_skipped(%arg0: i1) {
    %alloc = memref.alloc() : memref<1024xf32>
    scf.if %arg0 {
      memref.dealloc %alloc : memref<1024xf32>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "different_block_skipped"}> ({
  ^bb0(%arg0: i1):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024xf32>
    "scf.if"(%arg0) ({
      "memref.dealloc"(%0) : (memref<1024xf32>) -> ()
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_cover_0 {
            input: r#"func.func @ite(%pred: i1, %then: f32, %else: f32) -> f32 {
  %0 = scf.if %pred -> f32 {
    scf.yield %then : f32
  } else {
    scf.yield %else : f32
  }
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @ite(%arg0: i1, %arg1: f32, %arg2: f32) -> f32 {
    %0 = scf.if %arg0 -> (f32) {
      scf.yield %arg1 : f32
    } else {
      scf.yield %arg2 : f32
    }
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, f32, f32) -> f32, sym_name = "ite"}> ({
  ^bb0(%arg0: i1, %arg1: f32, %arg2: f32):
    %0 = "scf.if"(%arg0) ({
      "scf.yield"(%arg1) : (f32) -> ()
    }, {
      "scf.yield"(%arg2) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchTerminatorOpInterface<'a> for YieldOp<'a> {}
