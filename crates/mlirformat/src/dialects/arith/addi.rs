use super::*;

#[mlir::op("arith.addi", format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("overflowFlags" = C::Dialect("arith.overflow")))]
pub struct AddI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept addi_scalar {
            input: r#"func.func @f(%a: i32, %b: i32) -> i32 {
      %0 = arith.addi %a, %b : i32
      return %0 : i32
    }
    "#,
            custom: r#"module {
      func.func @f(%arg0: i32, %arg1: i32) -> i32 {
        %0 = arith.addi %arg0, %arg1 : i32
        return %0 : i32
      }
    }

    "#,
            generic: r#""builtin.module"() ({
      "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "f"}> ({
      ^bb0(%arg0: i32, %arg1: i32):
        %0 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "func.return"(%0) : (i32) -> ()
      }) : () -> ()
    }) : () -> ()

    "#,
        }
        accept addi_overflow_flags {
            input: r#"func.func @f(%a: i64, %b: i64) -> i64 {
      %0 = arith.addi %a, %b overflow<nsw, nuw> : i64
      return %0 : i64
    }
    "#,
            custom: r#"module {
      func.func @f(%arg0: i64, %arg1: i64) -> i64 {
        %0 = arith.addi %arg0, %arg1 overflow<nsw, nuw> : i64
        return %0 : i64
      }
    }

    "#,
            generic: r#""builtin.module"() ({
      "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "f"}> ({
      ^bb0(%arg0: i64, %arg1: i64):
        %0 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<nsw, nuw>}> : (i64, i64) -> i64
        "func.return"(%0) : (i64) -> ()
      }) : () -> ()
    }) : () -> ()

    "#,
        }
        accept addi_vector {
            input: r#"func.func @f(%a: vector<4xi8>, %b: vector<4xi8>) -> vector<4xi8> {
      %0 = arith.addi %a, %b : vector<4xi8>
      return %0 : vector<4xi8>
    }
    "#,
            custom: r#"module {
      func.func @f(%arg0: vector<4xi8>, %arg1: vector<4xi8>) -> vector<4xi8> {
        %0 = arith.addi %arg0, %arg1 : vector<4xi8>
        return %0 : vector<4xi8>
      }
    }

    "#,
            generic: r#""builtin.module"() ({
      "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>) -> vector<4xi8>, sym_name = "f"}> ({
      ^bb0(%arg0: vector<4xi8>, %arg1: vector<4xi8>):
        %0 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi8>, vector<4xi8>) -> vector<4xi8>
        "func.return"(%0) : (vector<4xi8>) -> ()
      }) : () -> ()
    }) : () -> ()

    "#,
        }
        accept addi_generic_input {
            input: r#"func.func @f(%a: index, %b: index) -> index {
      %0 = "arith.addi"(%a, %b) : (index, index) -> index
      return %0 : index
    }
    "#,
            custom: r#"module {
      func.func @f(%arg0: index, %arg1: index) -> index {
        %0 = arith.addi %arg0, %arg1 : index
        return %0 : index
      }
    }

    "#,
            generic: r#""builtin.module"() ({
      "func.func"() <{function_type = (index, index) -> index, sym_name = "f"}> ({
      ^bb0(%arg0: index, %arg1: index):
        %0 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "func.return"(%0) : (index) -> ()
      }) : () -> ()
    }) : () -> ()

    "#,
        }
        reject_parse addi_missing_operand {
            input: r#"func.func @f(%a: i32) -> i32 {
      %0 = arith.addi %a : i32
      return %0 : i32
    }
    "#,
            error: r#"expected ','"#,
        }
        reject_verify addi_float_operands {
            input: r#"func.func @f(%a: f32, %b: f32) -> f32 {
      %0 = "arith.addi"(%a, %b) : (f32, f32) -> f32
      return %0 : f32
    }
    "#,
            error: r#"'arith.addi' op operand #0 must be signless-non-zero-bitwidth-integer-like, but got 'f32'"#,
        }
    }
}
