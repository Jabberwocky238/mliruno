#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

#[mlir::op(
    "scf.execute_region",
    custom,
    results(result),
    traits(HasRecursiveMemoryEffects),
    ods("no_inline" = C::Unit)
)]
pub struct ExecuteRegion<'a> {
    pub no_inline: bool,
    pub region: RegionId,
    pub result: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for ExecuteRegion<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ExecuteRegion::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        match parts.result.as_slice() {
            [] => {}
            [one] if !matches!(one, Type::Function(_)) => write!(p, " -> {one}")?,
            many => write!(p, " -> ({})", Sep(many, ", "))?,
        }
        p.write_char(' ')?;
        if self.no_inline {
            p.write_str("no_inline ")?;
        }
        p.region(parts.region, false)?;
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for ExecuteRegion<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let result = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let no_inline = p.eat_kw("no_inline");
        let region = p.region()?;
        let (__no_inline, __region, __result, __attrs, __loc,) = (no_inline, region, result, p.opt_dict()?, p.opt_loc()?,);
        let op = ExecuteRegion { no_inline: __no_inline, ..Default::default() };
        let state = ExecuteRegion::state(ExecuteRegionParts { region: __region, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept execute_region_accept_0 {
            input: r#"func.func @br(%t: tensor<5xf32>) {
  %0 = scf.execute_region -> tensor<5xf32> {
    cf.br ^bb1(%t : tensor<5xf32>)
  ^bb1(%arg1 : tensor<5xf32>):
    scf.yield %arg1 : tensor<5xf32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @br(%arg0: tensor<5xf32>) {
    %0 = scf.execute_region -> tensor<5xf32> {
      cf.br ^bb1(%arg0 : tensor<5xf32>)
    ^bb1(%1: tensor<5xf32>):  // pred: ^bb0
      scf.yield %1 : tensor<5xf32>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>) -> (), sym_name = "br"}> ({
  ^bb0(%arg0: tensor<5xf32>):
    %0 = "scf.execute_region"() ({
      "cf.br"(%arg0)[^bb1] : (tensor<5xf32>) -> ()
    ^bb1(%1: tensor<5xf32>):  // pred: ^bb0
      "scf.yield"(%1) : (tensor<5xf32>) -> ()
    }) : () -> tensor<5xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept execute_region_accept_1 {
            input: r#"func.func @op_block_have_dead_arg(%arg0: index, %arg1: index, %arg2: i1) {
  scf.execute_region {
    cf.cond_br %arg2, ^bb1(%arg0 : index), ^bb1(%arg1 : index)
  ^bb1(%0: index):
      scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @op_block_have_dead_arg(%arg0: index, %arg1: index, %arg2: i1) {
    scf.execute_region {
      cf.cond_br %arg2, ^bb1(%arg0 : index), ^bb1(%arg1 : index)
    ^bb1(%0: index):  // 2 preds: ^bb0, ^bb0
      scf.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, i1) -> (), sym_name = "op_block_have_dead_arg"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: i1):
    "scf.execute_region"() ({
      "cf.cond_br"(%arg2, %arg0, %arg1)[^bb1, ^bb1] <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (i1, index, index) -> ()
    ^bb1(%0: index):  // 2 preds: ^bb0, ^bb0
      "scf.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept execute_region_accept_2 {
            input: r#"module {
  func.func private @foo()->()
  func.func @no_inline_execute_region_not_canonicalized() {
    %c = arith.constant 42 : i32
    %v = scf.execute_region -> i32 no_inline {
      func.call @foo():()->()
      scf.yield %c : i32
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func private @foo()
  func.func @no_inline_execute_region_not_canonicalized() {
    %c42_i32 = arith.constant 42 : i32
    %0 = scf.execute_region -> i32 no_inline {
      func.call @foo() : () -> ()
      scf.yield %c42_i32 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "no_inline_execute_region_not_canonicalized"}> ({
    %0 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    %1 = "scf.execute_region"() <{no_inline}> ({
      "func.call"() <{callee = @foo}> : () -> ()
      "scf.yield"(%0) : (i32) -> ()
    }) : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for ExecuteRegion<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, _: crate::Succ) -> Vec<ValueId> {
        Vec::new()
    }

    /// `ExecuteRegionOp::getSuccessorRegions`: in, its region; from it, out
    fn get_successor_regions<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, point: crate::Point) -> Vec<crate::Succ> {
        match point {
            crate::Point::Parent => alloc::vec![crate::Succ::Region(0)],
            crate::Point::Terminator(_) => alloc::vec![crate::Succ::Parent],
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        match successor {
            crate::Succ::Region(_) => Vec::new(),
            crate::Succ::Parent => ssa.results(op).to_vec(),
        }
    }
}
