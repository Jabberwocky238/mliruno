use crate::Attribute;
use crate::Type;
use crate::mlir;

mod poison;
pub use poison::*;
mod unreachable;
pub use unreachable::*;

#[mlircontext::dialect(
    "ub",
    ops = [
        PoisonOp<'a>,
        UnreachableOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
#[ops(materializer)]
pub enum UbDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ub_combined_0 {
            input: r#"func.func @check_poison() {
  %0 = ub.poison : index
  %1 = ub.poison : i16
  %2 = ub.poison : f64
  %3 = ub.poison : !llvm.ptr
  return
}

func.func @check_unrechable() {
  ub.unreachable
}
"#,
            custom: r#"module {
  func.func @check_poison() {
    %0 = ub.poison : index
    %1 = ub.poison : i16
    %2 = ub.poison : f64
    %3 = ub.poison : !llvm.ptr
    return
  }
  func.func @check_unrechable() {
    ub.unreachable
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "check_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    %1 = "ub.poison"() <{value = #ub.poison}> : () -> i16
    %2 = "ub.poison"() <{value = #ub.poison}> : () -> f64
    %3 = "ub.poison"() <{value = #ub.poison}> : () -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "check_unrechable"}> ({
    "ub.unreachable"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ub_combined_1 {
            input: r#"func.func @poison() -> i32 {
  %0 = ub.poison : i32
  return %0 : i32
}

func.func @poison_full_form() -> i32 {
  %0 = ub.poison <#ub.poison> : i32
  return %0 : i32
}

func.func @poison_complex() -> complex<f32> {
  %0 = ub.poison : complex<f32>
  return %0 : complex<f32>
}

func.func @poison_vec() -> vector<4xi64> {
  %0 = ub.poison : vector<4xi64>
  return %0 : vector<4xi64>
}

func.func @poison_tensor() -> tensor<8x?xf64> {
  %0 = ub.poison : tensor<8x?xf64>
  return %0 : tensor<8x?xf64>
}

func.func @unreachable() {
  ub.unreachable
}
"#,
            custom: r#"module {
  func.func @poison() -> i32 {
    %0 = ub.poison : i32
    return %0 : i32
  }
  func.func @poison_full_form() -> i32 {
    %0 = ub.poison : i32
    return %0 : i32
  }
  func.func @poison_complex() -> complex<f32> {
    %0 = ub.poison : complex<f32>
    return %0 : complex<f32>
  }
  func.func @poison_vec() -> vector<4xi64> {
    %0 = ub.poison : vector<4xi64>
    return %0 : vector<4xi64>
  }
  func.func @poison_tensor() -> tensor<8x?xf64> {
    %0 = ub.poison : tensor<8x?xf64>
    return %0 : tensor<8x?xf64>
  }
  func.func @unreachable() {
    ub.unreachable
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "poison"}> ({
    %4 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "poison_full_form"}> ({
    %3 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "poison_complex"}> ({
    %2 = "ub.poison"() <{value = #ub.poison}> : () -> complex<f32>
    "func.return"(%2) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi64>, sym_name = "poison_vec"}> ({
    %1 = "ub.poison"() <{value = #ub.poison}> : () -> vector<4xi64>
    "func.return"(%1) : (vector<4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<8x?xf64>, sym_name = "poison_tensor"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> tensor<8x?xf64>
    "func.return"(%0) : (tensor<8x?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "unreachable"}> ({
    "ub.unreachable"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ub_dialect_cover_0 {
            input: r#"func.func @rich(%rich_c: i1) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %0 = ub.poison : index
      scf.yield
    }
    scf.yield
  }
  cf.br ^bb2
^bb2:
  return
}
"#,
            custom: r#"module {
  func.func @rich(%arg0: i1) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %0 = ub.poison : index
        scf.yield
      }
      scf.yield
    }
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
        "scf.yield"() : () -> ()
      }) : () -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ub_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "check_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    %1 = "ub.poison"() <{value = #ub.poison}> : () -> i16
    %2 = "ub.poison"() <{value = #ub.poison}> : () -> f64
    %3 = "ub.poison"() <{value = #ub.poison}> : () -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "check_unrechable"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'func.func' op symbol declaration cannot have public visibility"#,
        }
    }
}
