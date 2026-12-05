#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.taskwait`: taskwait construct
///
/// The taskwait construct specifies a wait on the completion of child tasks
/// of the current task.
///
/// The `depend_kinds` and `depend_vars` arguments are variadic lists of values
/// that specify the dependencies of this particular task in relation to other
/// tasks.
///
/// The `depend_iterated_kinds` and `depend_iterated` arguments are variadic
/// lists of iterator-produced handles (from `omp.iterator`) that specify
/// dependencies expanded at runtime via an iterator modifier.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
#[mlir::op(
    "omp.taskwait",
    custom,
    format = "oilist(`depend` `(` custom<DependVarList>($depend_vars, type($depend_vars), $depend_kinds, $depend_iterated, type($depend_iterated), $depend_iterated_kinds) `)` | `nowait` $nowait) attr-dict",
    traits(AttrSizedOperandSegments),
    ods("nowait" = C::Unit),
    types(
        "depend_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "depend_iterated" = Tp::Dialect("omp.iterated")
    )
)]
pub struct TaskwaitOp<'a> {
    #[slot(depend_vars_ty)]
    pub depend_vars: Vec<ValueId>,
    #[slot(depend_iterated_ty)]
    pub depend_iterated: Vec<ValueId>,
    pub depend_kinds: Option<Attribute<'a>>,
    pub depend_iterated_kinds: Option<Attribute<'a>>,
    pub nowait: bool,
    pub depend_vars_ty: Vec<Type<'a>>,
    pub depend_iterated_ty: Vec<Type<'a>>,
}

impl<'a> crate::Parse<'a> for TaskwaitOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (depend_vars, depend_vars_ty) = r.take("depend_vars");
        let (depend_iterated, depend_iterated_ty) = r.take("depend_iterated");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.taskwait` has no operands `{g}`"));
        }
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = TaskwaitOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = TaskwaitOpParts { depend_vars, depend_iterated, depend_vars_ty, depend_iterated_ty };
        Ok((op, TaskwaitOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TaskwaitOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TaskwaitOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("depend_vars", &parts.depend_vars[..]), ("depend_iterated", &parts.depend_iterated[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept taskwait_accept_0 {
            input: r#"func.func @branch_loop() {
  %start = arith.constant 0 : index
  %end = arith.constant 0 : index
  omp.parallel {
    cf.br ^bb1(%start, %end : index, index)
  ^bb1(%0: index, %1: index):
    %2 = arith.cmpi slt, %0, %1 : index
    cf.cond_br %2, ^bb2(%end, %end : index, index), ^bb3
  ^bb2(%3: index, %4: index):
    cf.br ^bb1(%3, %4 : index, index)
  ^bb3:
    omp.flush
    omp.barrier
    omp.taskwait
    omp.taskyield
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @branch_loop() {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    omp.parallel {
      cf.br ^bb1(%c0, %c0_0 : index, index)
    ^bb1(%0: index, %1: index):  // 2 preds: ^bb0, ^bb2
      %2 = arith.cmpi slt, %0, %1 : index
      cf.cond_br %2, ^bb2(%c0_0, %c0_0 : index, index), ^bb3
    ^bb2(%3: index, %4: index):  // pred: ^bb1
      cf.br ^bb1(%3, %4 : index, index)
    ^bb3:  // pred: ^bb1
      omp.flush
      omp.barrier
      omp.taskwait
      omp.taskyield
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept taskwait_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{operandSegmentSizes = array<i32: 0, 0>, nowait = unit}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @branch_loop() {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    omp.parallel {
      cf.br ^bb1(%c0, %c0_0 : index, index)
    ^bb1(%0: index, %1: index):  // 2 preds: ^bb0, ^bb2
      %2 = arith.cmpi slt, %0, %1 : index
      cf.cond_br %2, ^bb2(%c0_0, %c0_0 : index, index), ^bb3
    ^bb2(%3: index, %4: index):  // pred: ^bb1
      cf.br ^bb1(%3, %4 : index, index)
    ^bb3:  // pred: ^bb1
      omp.flush
      omp.barrier
      omp.taskwait nowait
      omp.taskyield
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{nowait, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify taskwait_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"(%5) <{operandSegmentSizes = array<i32: 0, 1>}> : (index) -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.taskwait' op operand #0 must be variadic of OpenMP iterator-produced list handle, but got 'index'"#,
        }
        reject_verify taskwait_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"(%5) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.taskwait' op operand #0 must be variadic of OpenMP-compatible variable type, but got 'index'"#,
        }
        accept taskwait_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{operandSegmentSizes = array<i32: 0, 0>, depend_iterated_kinds = []}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @branch_loop() {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    omp.parallel {
      cf.br ^bb1(%c0, %c0_0 : index, index)
    ^bb1(%0: index, %1: index):  // 2 preds: ^bb0, ^bb2
      %2 = arith.cmpi slt, %0, %1 : index
      cf.cond_br %2, ^bb2(%c0_0, %c0_0 : index, index), ^bb3
    ^bb2(%3: index, %4: index):  // pred: ^bb1
      cf.br ^bb1(%3, %4 : index, index)
    ^bb3:  // pred: ^bb1
      omp.flush
      omp.barrier
      omp.taskwait depend()
      omp.taskyield
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{depend_iterated_kinds = [], operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept taskwait_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{operandSegmentSizes = array<i32: 0, 0>, depend_kinds = []}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @branch_loop() {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    omp.parallel {
      cf.br ^bb1(%c0, %c0_0 : index, index)
    ^bb1(%0: index, %1: index):  // 2 preds: ^bb0, ^bb2
      %2 = arith.cmpi slt, %0, %1 : index
      cf.cond_br %2, ^bb2(%c0_0, %c0_0 : index, index), ^bb3
    ^bb2(%3: index, %4: index):  // pred: ^bb1
      cf.br ^bb1(%3, %4 : index, index)
    ^bb3:  // pred: ^bb1
      omp.flush
      omp.barrier
      omp.taskwait depend()
      omp.taskyield
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{depend_kinds = [], operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
