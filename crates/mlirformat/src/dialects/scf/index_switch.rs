#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

#[mlir::op(
    "scf.index_switch",
    custom,
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp
    ),
    ods("cases" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(operands = [K::Index]),
    types(
        "arg" = Tp::Index,
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct IndexSwitch<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: crate::Attribute<'a>,
    #[region(name = "defaultRegion")]
    pub default_region: RegionId,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for IndexSwitch<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = IndexSwitch::parts(p.ssa(), op);
        let values = self.cases.dense_values().unwrap_or_default();
        let one = |r: RegionId| plain(p, r, 1) && !p.region_empty(r);
        if values.len() != parts.case_regions.len() || !parts.case_regions.iter().all(|r| one(*r)) || !one(parts.default_region) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.arg)?;
        p.attr_dict("", &p.attributes(op), &[])?;
        if !parts.results.is_empty() {
            write!(p, " -> {}", Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        for (v, r) in values.iter().zip(&parts.case_regions) {
            p.nl()?;
            write!(p, "case {v} ")?;
            p.region(*r, false)?;
        }
        p.nl()?;
        p.write_str("default ")?;
        p.region_body(parts.default_region, "scf.yield")?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for IndexSwitch<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let arg = p.value()?;
        let attrs = p.opt_dict()?;
        let results = match p.eat("->") {
            true => {
                let mut tys = alloc::vec![p.ty()?];
                while p.eat(",") {
                    tys.push(p.ty()?);
                }
                tys
            }
            false => Vec::new(),
        };
        let (mut values, mut case_regions) = (Vec::new(), Vec::new());
        while p.eat_kw("case") {
            let negative = p.eat("-");
            let v: i64 = p.number()?;
            values.push(if negative { -v } else { v });
            let r = p.region()?;
            p.close_region(r, "scf.yield")?;
            case_regions.push(r);
        }
        p.expect_lit("default")?;
        let default_region = p.region()?;
        p.close_region(default_region, "scf.yield")?;
        let (__arg, __cases, __default_region, __case_regions, __arg_ty, __results, __attrs, __loc,) = (arg, crate::Attribute::dense_i64(&values), default_region, case_regions, Type::Index, results, attrs, p.opt_loc()?,);
        let op = IndexSwitch { cases: __cases, ..Default::default() };
        let state = IndexSwitch::state(IndexSwitchParts { arg: __arg, default_region: __default_region, case_regions: __case_regions, arg_ty: __arg_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept index_switch_accept_0 {
            input: r#"func.func @clean_region_branch_op_remove_result(%arg0 : index, %arg1 : memref<i32>) {
  %non_live = scf.index_switch %arg0 -> i32
  case 1 {
    %c10 = arith.constant 10 : i32
    memref.store %c10, %arg1[] : memref<i32>
    scf.yield %c10 : i32
  }
  default {
    %c11 = arith.constant 11 : i32
    scf.yield %c11 : i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @clean_region_branch_op_remove_result(%arg0: index, %arg1: memref<i32>) {
    %0 = scf.index_switch %arg0 -> i32 
    case 1 {
      %c10_i32 = arith.constant 10 : i32
      memref.store %c10_i32, %arg1[] : memref<i32>
      scf.yield %c10_i32 : i32
    }
    default {
      %c11_i32 = arith.constant 11 : i32
      scf.yield %c11_i32 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<i32>) -> (), sym_name = "clean_region_branch_op_remove_result"}> ({
  ^bb0(%arg0: index, %arg1: memref<i32>):
    %0 = "scf.index_switch"(%arg0) <{cases = array<i64: 1>}> ({
      %2 = "arith.constant"() <{value = 11 : i32}> : () -> i32
      "scf.yield"(%2) : (i32) -> ()
    }, {
      %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
      "memref.store"(%1, %arg1) : (i32, memref<i32>) -> ()
      "scf.yield"(%1) : (i32) -> ()
    }) : (index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_switch_accept_1 {
            input: r#"func.func private @use(i32)

func.func @index_switch_load_default(%idx: index) {
  %c5 = arith.constant 5 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %c5, %alloca[] : memref<i32>
  scf.index_switch %idx
  default {
    %load = memref.load %alloca[] : memref<i32>
    func.call @use(%load) : (i32) -> ()
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use(i32)
  func.func @index_switch_load_default(%arg0: index) {
    %c5_i32 = arith.constant 5 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c5_i32, %alloca[] : memref<i32>
    scf.index_switch %arg0 
    default {
      %0 = memref.load %alloca[] : memref<i32>
      func.call @use(%0) : (i32) -> ()
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "use", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "index_switch_load_default"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %1) : (i32, memref<i32>) -> ()
    "scf.index_switch"(%arg0) <{cases = array<i64>}> ({
      %2 = "memref.load"(%1) : (memref<i32>) -> i32
      "func.call"(%2) <{callee = @use}> : (i32) -> ()
      "scf.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_switch_accept_2 {
            input: r#"func.func @index_switch(%pred: index, %b: tensor<5xf32>, %c: tensor<5xf32>) -> tensor<5xf32> {
  %a = bufferization.alloc_tensor() : tensor<5xf32>

  %0 = scf.index_switch %pred -> tensor<5xf32>
  case 2 {
    scf.yield %a: tensor<5xf32>
  }
  case 5 {
    scf.yield %b: tensor<5xf32>
  }
  default {
    scf.yield %c: tensor<5xf32>
  }
  return %0 : tensor<5xf32>
}
"#,
            custom: r#"module {
  func.func @index_switch(%arg0: index, %arg1: tensor<5xf32>, %arg2: tensor<5xf32>) -> tensor<5xf32> {
    %0 = bufferization.alloc_tensor() : tensor<5xf32>
    %1 = scf.index_switch %arg0 -> tensor<5xf32> 
    case 2 {
      scf.yield %0 : tensor<5xf32>
    }
    case 5 {
      scf.yield %arg1 : tensor<5xf32>
    }
    default {
      scf.yield %arg2 : tensor<5xf32>
    }
    return %1 : tensor<5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, tensor<5xf32>, tensor<5xf32>) -> tensor<5xf32>, sym_name = "index_switch"}> ({
  ^bb0(%arg0: index, %arg1: tensor<5xf32>, %arg2: tensor<5xf32>):
    %0 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<5xf32>
    %1 = "scf.index_switch"(%arg0) <{cases = array<i64: 2, 5>}> ({
      "scf.yield"(%arg2) : (tensor<5xf32>) -> ()
    }, {
      "scf.yield"(%0) : (tensor<5xf32>) -> ()
    }, {
      "scf.yield"(%arg1) : (tensor<5xf32>) -> ()
    }) : (index) -> tensor<5xf32>
    "func.return"(%1) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> IndexSwitch<'a> {
    /// The region a selector of value `v` runs: case `i`'s is region `i + 1`, the default one 0
    fn region_for(&self, v: i128) -> usize {
        let cases = self.cases.dense_values().unwrap_or_default();
        cases.iter().position(|x| i128::from(*x) == v).map_or(0, |i| i + 1)
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for IndexSwitch<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, _: crate::Succ) -> Vec<ValueId> {
        Vec::new()
    }

    /// `IndexSwitchOp::getSuccessorRegions`: in, any of its regions; from them, out
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: crate::Point) -> Vec<crate::Succ> {
        match point {
            crate::Point::Parent => (0..ssa.regions(op).len()).map(crate::Succ::Region).collect(),
            crate::Point::Terminator(_) => alloc::vec![crate::Succ::Parent],
        }
    }

    /// Of a constant selector, the region of its case (the default one when none matches)
    fn get_entry_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<crate::Succ> {
        match operands.first().and_then(crate::selector_of) {
            Some(v) => alloc::vec![crate::Succ::Region(self.region_for(v))],
            None => self.get_successor_regions(ssa, op, crate::Point::Parent),
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        match successor {
            crate::Succ::Region(_) => Vec::new(),
            crate::Succ::Parent => ssa.results(op).to_vec(),
        }
    }

    /// `IndexSwitchOp::getRegionInvocationBounds`: of a constant selector the region it picks
    /// runs once and the others never, else each at most once
    fn get_region_invocation_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<crate::InvocationBounds> {
        let n = ssa.regions(op).len();
        let live = operands.first().and_then(crate::selector_of).map(|v| self.region_for(v));
        (0..n).map(|i| crate::InvocationBounds { lower: 0, upper: Some(live.map_or(1, |l| u32::from(i == l))) }).collect()
    }
}
