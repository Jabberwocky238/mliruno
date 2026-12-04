#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use crate::Attribute;

/// `spirv.BranchConditional %c [1, 2], ^bb1(%x : i32), ^bb2`
#[mlir::op(
    "spirv.BranchConditional",
    custom,
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    types(
        "condition" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "trueTargetOperands" = Tp::Or(&[
            Tp::NoneType,
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "falseTargetOperands" = Tp::Or(&[
            Tp::NoneType,
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    ),
    verifier
)]
pub struct BranchConditionalOp<'a> {
    #[slot(condition_ty)]
    pub condition: crate::ValueId,
    #[slot(true_target_operands_ty, name = "trueTargetOperands")]
    pub true_target_operands: Vec<crate::ValueId>,
    #[slot(false_target_operands_ty, name = "falseTargetOperands")]
    pub false_target_operands: Vec<crate::ValueId>,
    pub branch_weights: Option<Attribute<'a>>,
    #[successor(name = "trueTarget")]
    pub true_target: crate::BlockId,
    #[successor(name = "falseTarget")]
    pub false_target: crate::BlockId,
    #[dtype(is = i1)]
    pub condition_ty: crate::Type<'a>,
    pub true_target_operands_ty: Vec<crate::Type<'a>>,
    pub false_target_operands_ty: Vec<crate::Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for BranchConditionalOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let weights: Option<Option<Vec<&str>>> = match &self.branch_weights {
            None => Some(None),
            Some(Attribute::Array(ws)) => ws.iter().map(|w| if let Attribute::Int { lit, .. } = w { Some(&**lit) } else { None }).collect::<Option<Vec<_>>>().map(Some),
            Some(_) => None,
        };
        let (Some(weights), true) = (weights, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        if let Some(ws) = weights {
            write!(p, " [{}]", ws.join(", "))?;
        }
        p.write_str(", ")?;
        write_successor(p, self.true_target, &self.true_target_operands, &self.true_target_operands_ty)?;
        p.write_str(", ")?;
        write_successor(p, self.false_target, &self.false_target_operands, &self.false_target_operands_ty)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for BranchConditionalOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for BranchConditionalOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let condition = p.value()?;
        let mut branch_weights = None;
        if p.eat("[") {
            let t = i32(p.attr()?);
            p.expect(",")?;
            let f = i32(p.attr()?);
            p.expect("]")?;
            branch_weights = Some(Attribute::Array(alloc::vec![t, f]));
        }
        p.expect(",")?;
        let (true_target, true_target_operands, true_target_operands_ty) = successor(p)?;
        p.expect(",")?;
        let (false_target, false_target_operands, false_target_operands_ty) = successor(p)?;
        let (__condition, __true_target_operands, __false_target_operands, __branch_weights, __true_target, __false_target, __condition_ty, __true_target_operands_ty, __false_target_operands_ty, __attrs, __loc,) = (condition, true_target_operands, false_target_operands, branch_weights, true_target, false_target, crate::Type::I1, true_target_operands_ty, false_target_operands_ty, Vec::new(), p.opt_loc()?,);
        let op = BranchConditionalOp { branch_weights: __branch_weights, true_target_operands_ty: __true_target_operands_ty, false_target_operands_ty: __false_target_operands_ty, ..Default::default() };
        let state = BranchConditionalOp::state(BranchConditionalOpParts { condition: __condition, true_target_operands: __true_target_operands, false_target_operands: __false_target_operands, true_target: __true_target, false_target: __false_target, condition_ty: __condition_ty }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for BranchConditionalOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some(Attribute::Array(ws)) = crate::Op::prop(self, "branch_weights").as_ref() {
                if ws.len() != 2 {
                    return Err("must have exactly two branch weights".into());
                }
                if ws.iter().all(|w| matches!(w, Attribute::Int { lit, .. } if lit.trim().parse::<i128>().is_ok_and(|x| x == 0))) {
                    return Err("branch weights cannot both be zero".into());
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
        accept branchconditional_accept_0 {
            input: r#"func.func @cond_branch() -> () {
  %true = spirv.Constant true
  spirv.BranchConditional %true, ^one, ^two
^one:
  spirv.Return
^two:
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @cond_branch() {
    %true = spirv.Constant true
    spirv.BranchConditional %true, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    spirv.Return
  ^bb2:  // pred: ^bb0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "cond_branch"}> ({
    %0 = "spirv.Constant"() <{value = true}> : () -> i1
    "spirv.BranchConditional"(%0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  ^bb2:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept branchconditional_accept_1 {
            input: r#"func.func @cond_branch_with_weights() -> () {
  %true = spirv.Constant true
  spirv.BranchConditional %true [5, 10], ^one, ^two
^one:
  spirv.Return
^two:
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @cond_branch_with_weights() {
    %true = spirv.Constant true
    spirv.BranchConditional %true [5, 10], ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    spirv.Return
  ^bb2:  // pred: ^bb0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "cond_branch_with_weights"}> ({
    %0 = "spirv.Constant"() <{value = true}> : () -> i1
    "spirv.BranchConditional"(%0)[^bb1, ^bb2] <{branch_weights = [5 : i32, 10 : i32], operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  ^bb2:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept branchconditional_accept_2 {
            input: r#"func.func @selection(%cond: i1) -> () {
  %zero = spirv.Constant 0: i32
  %one = spirv.Constant 1: i32
  %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>

  spirv.mlir.selection {
    spirv.BranchConditional %cond, ^then, ^merge

  ^then:
    spirv.Store "Function" %var, %one : i32
    spirv.Branch ^merge

  ^merge:
    spirv.mlir.merge
  }

  spirv.Return
}
"#,
            custom: r#"module {
  func.func @selection(%arg0: i1) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
    spirv.mlir.selection {
      spirv.BranchConditional %arg0, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      spirv.Store "Function" %0, %cst1_i32 : i32
      spirv.Branch ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      spirv.mlir.merge
    }
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "selection"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %2 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
    "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
      "spirv.BranchConditional"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb1:  // pred: ^bb0
      "spirv.Store"(%2, %1) : (!spirv.ptr<i32, Function>, i32) -> ()
      "spirv.Branch"()[^bb2] : () -> ()
    ^bb2:  // 2 preds: ^bb0, ^bb1
      "spirv.mlir.merge"() : () -> ()
    }) : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify branchconditional_reject_verify_3 {
            input: r#"func.func @weights_cannot_both_be_zero() -> () {
  %true = spirv.Constant true
  spirv.BranchConditional %true [0, 0], ^one, ^two
^one:
  spirv.Return
^two:
  spirv.Return
}
"#,
            error: r#"'spirv.BranchConditional' op branch weights cannot both be zero"#,
        }
        reject_verify branchconditional_reject_verify_4 {
            input: r#"func.func @wrong_accessor_count() -> () {
  %true = spirv.Constant true
  "spirv.BranchConditional"(%true)[^one] {operandSegmentSizes = array<i32: 1, 0, 0>} : (i1) -> ()
^one:
  spirv.Return
^two:
  spirv.Return
}
"#,
            error: r#"'spirv.BranchConditional' op requires 2 successors but found 1"#,
        }
        accept branchconditional_cover_0 {
            input: r#"func.func @cond_branch_argument() -> () {
  %true = spirv.Constant true
  %zero = spirv.Constant 0 : i32
  spirv.BranchConditional %true, ^true1(%zero, %zero: i32, i32), ^false1
^true1(%arg0: i32, %arg1: i32):
  spirv.BranchConditional %true, ^true2, ^false2(%zero, %zero: i32, i32)
^false1:
  spirv.Return
^true2:
  spirv.Return
^false2(%arg3: i32, %arg4: i32):
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @cond_branch_argument() {
    %true = spirv.Constant true
    %cst0_i32 = spirv.Constant 0 : i32
    spirv.BranchConditional %true, ^bb1(%cst0_i32, %cst0_i32 : i32, i32), ^bb2
  ^bb1(%0: i32, %1: i32):  // pred: ^bb0
    spirv.BranchConditional %true, ^bb3, ^bb4(%cst0_i32, %cst0_i32 : i32, i32)
  ^bb2:  // pred: ^bb0
    spirv.Return
  ^bb3:  // pred: ^bb1
    spirv.Return
  ^bb4(%2: i32, %3: i32):  // pred: ^bb1
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "cond_branch_argument"}> ({
    %0 = "spirv.Constant"() <{value = true}> : () -> i1
    %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    "spirv.BranchConditional"(%0, %1, %1)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, i32, i32) -> ()
  ^bb1(%2: i32, %3: i32):  // pred: ^bb0
    "spirv.BranchConditional"(%0, %1, %1)[^bb3, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 2>}> : (i1, i32, i32) -> ()
  ^bb2:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  ^bb3:  // pred: ^bb1
    "spirv.Return"() : () -> ()
  ^bb4(%4: i32, %5: i32):  // pred: ^bb1
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for BranchConditionalOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`BranchConditionalOp`: its custom form is not read yet (phase 4 2c)")
    }
}
