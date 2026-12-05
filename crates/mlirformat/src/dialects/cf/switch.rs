use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "cf.switch",
    custom,
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("case_operand_segments" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    types(
        "flag" = Tp::Int(
            None,
            None
        ),
        "defaultOperands" = Tp::Not(&Tp::Token),
        "caseOperands" = Tp::Not(&Tp::Token)
    )
)]
pub struct Switch<'a> {
    #[slot(flag_ty)]
    pub flag: ValueId,
    #[slot(default_types, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(case_types, name = "caseOperands")]
    pub case_operands: Vec<ValueId>,
    #[successor(name = "defaultDestination")]
    pub default_destination: BlockId,
    #[successor(name = "caseDestinations")]
    pub case_destinations: Vec<BlockId>,
    pub case_values: Option<Attribute<'a>>,
    pub case_operand_segments: Attribute<'a>,
    pub flag_ty: Type<'a>,
    pub default_types: Vec<Type<'a>>,
    pub case_types: Vec<Type<'a>>,
}

impl<'a> Switch<'a> {
    /// The width of the flag's integer type (64 for `index`)
    pub(super) fn width(flag_ty: &Type<'_>) -> u32 {
        match *flag_ty {
            Type::Integer { width, .. } => width,
            _ => 64,
        }
    }

    pub(super) fn values(&self) -> Option<Vec<i128>> {
        let Some((name, body, Some(Shaped { shape: Some(dims), .. }))) = self.case_values.as_ref().and_then(|a| match a {
            Attribute::Builtin { name, body, ty: Some(t) } => Some((name, body, t.shaped())),
            _ => None,
        }) else {
            return self.case_values.is_none().then(Vec::new);
        };
        let [Dim::Static(n)] = dims[..] else { return None };
        let body = body.strip_prefix('<')?.strip_suffix('>')?;
        let numbers: Vec<i128> = body.trim_matches(['[', ']']).split(',').map(|v| v.trim().parse().ok()).collect::<Option<_>>()?;
        (name == "dense").then_some(())?;
        match numbers[..] {
            [v] if !body.starts_with('[') => Some(vec![v; usize::try_from(n).ok()?]),
            _ => Some(numbers),
        }
    }

    #[inline]
    pub(super) fn segments(&self) -> Option<Vec<usize>> {
        let Attribute::DenseArray { values, .. } = &self.case_operand_segments else { return None };
        values.iter().map(|v| v.parse().ok()).collect()
    }

    #[allow(clippy::type_complexity)]
    pub(super) fn dest<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(BlockId, Vec<ValueId>, Vec<Type<'a>>)> {
        let name = p.successor()?;
        let (mut values, mut types) = (Vec::new(), Vec::new());
        if p.eat("(") {
            values.push(p.value()?);
            while p.eat(",") {
                values.push(p.value()?);
            }
            p.expect(":")?;
            types.push(p.ty()?);
            while p.eat(",") {
                types.push(p.ty()?);
            }
            p.expect(")")?;
        }
        for (v, t) in values.iter().zip(&types) {
            p.typed(*v, t.clone());
        }
        Ok((name, values, types))
    }

    pub(super) fn dense(values: &[i128], flag_ty: &Type<'a>) -> Attribute<'a> {
        let body = match values {
            [first, rest @ ..] if rest.iter().all(|v| v == first) => format!("<{first}>"),
            _ => format!("<[{}]>", values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", ")),
        };
        let n = i64::try_from(values.len()).unwrap_or(i64::MAX);
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![Dim::Static(n)]), elem: alloc::boxed::Box::new(flag_ty.clone()), extras: Vec::new() }));
        Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(*alloc::boxed::Box::new(ty)) }
    }
}

impl<'a> crate::Print<'a> for Switch<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Switch::parts(p.ssa(), op);
        let (values, segments) = (self.values().ok_or(fmt::Error)?, self.segments().ok_or(fmt::Error)?);
        if values.len() != segments.len() || values.len() != parts.case_destinations.len() {
            return Err(fmt::Error);
        }
        let modulus = 1i128 << Switch::width(&parts.flag_ty);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.flag)?;
        write!(p, " : {}, [", parts.flag_ty)?;
        p.nested(|p| {
            p.nl()?;
            p.write_str("default: ")?;
            dest(p, parts.default_destination, &parts.default_operands, &parts.default_types)?;
            let mut at = 0;
            for ((value, n), to) in values.iter().zip(&segments).zip(&parts.case_destinations) {
                let ops = parts.case_operands.get(at..at + n).ok_or(fmt::Error)?;
                let tys = parts.case_types.get(at..at + n).ok_or(fmt::Error)?;
                at += n;
                p.write_char(',')?;
                p.nl()?;
                write!(p, "{}: ", value.rem_euclid(modulus))?;
                dest(p, *to, ops, tys)?;
            }
            Ok(())
        })?;
        if !values.is_empty() {
            p.nl()?;
        }
        p.write_char(']')?;
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Switch<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let flag = p.value()?;
        p.expect(":")?;
        let flag_ty = p.ty()?;
        p.typed(flag, flag_ty.clone());
        let width = match flag_ty {
            Type::Integer { width, .. } => width,
            _ => 64,
        };
        p.expect(",")?;
        p.expect("[")?;
        p.expect_lit("default")?;
        p.expect(":")?;
        let (default_destination, default_operands, default_types) = Switch::dest(p)?;
        let (mut values, mut segments, mut case_destinations, mut case_operands, mut case_types) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        while p.eat(",") {
            let raw = p.bare_attr()?.int().or_else(|e| p.err(e.0))?;
            let modulus = 1i128 << width;
            values.push(if raw >= modulus / 2 { raw - modulus } else { raw });
            p.expect(":")?;
            let (name, ops, tys) = Switch::dest(p)?;
            segments.push(Str::Owned(format!("{}", ops.len())));
            case_destinations.push(name);
            case_operands.extend(ops);
            case_types.extend(tys);
        }
        p.expect("]")?;
        let op = Switch {
            case_values: (!values.is_empty()).then(|| Switch::dense(&values, &flag_ty)),
            case_operand_segments: Attribute::DenseArray { ty: Type::int(32), values: segments.into() },
            ..Default::default()
        };
        let (attrs, loc) = (p.opt_dict()?, p.opt_loc()?);
        let state = Switch::state(SwitchParts { flag, default_operands, case_operands, default_destination, case_destinations, flag_ty, default_types, case_types }.typed(p), attrs, loc);
        Ok((op, state))
    }
}


impl<'a> crate::BranchOpInterface<'a> for Switch<'a> {
    // operand groups: flag (0), default's (1), the cases' (2, sliced by case_operand_segments);
    // successors: the default, then the cases
    fn get_successor_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, index: u32) -> crate::SuccessorOperands<'a> {
        if index == 0 {
            return crate::group_successor(ssa, op, 1);
        }
        crate::case_successor(ssa, op, 2, &self.case_operand_segments, "case_operand_segments", index as usize - 1)
    }

    fn get_successor_block_argument<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operand_index: u32) -> Option<ValueId> {
        crate::successor_block_argument(self, ssa, op, operand_index)
    }

    fn get_successor_for_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        let succs = ssa.successors(op);
        let default = *succs.first()?;
        let Some(cases) = self.case_values.as_ref().and_then(|a| mlircontext::Const::try_from(a).ok()) else { return Some(default) };
        let v = crate::selector_of(operands.first()?)?;
        let n = cases.ty.element_count().unwrap_or(0);
        Some((0..n).find(|i| cases.at(*i).int().is_some_and(|x| x.signed() == v)).map_or(default, |i| succs[1 + i]))
    }

    fn are_types_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept switch_accept_0 {
            input: r#"func.func @single_case_type_match(%val: i32, %i: i64) -> i64 {
  cf.switch %val : i32, [
    default: ^bb1(%i : i64)
  ]
^bb1(%arg0: i64):
  return %arg0 : i64
}
"#,
            custom: r#"module {
  func.func @single_case_type_match(%arg0: i32, %arg1: i64) -> i64 {
    cf.switch %arg0 : i32, [
      default: ^bb1(%arg1 : i64)]
  ^bb1(%0: i64):  // pred: ^bb0
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i64) -> i64, sym_name = "single_case_type_match"}> ({
  ^bb0(%arg0: i32, %arg1: i64):
    "cf.switch"(%arg0, %arg1)[^bb1] <{case_operand_segments = array<i32>, operandSegmentSizes = array<i32: 1, 1, 0>}> : (i32, i64) -> ()
  ^bb1(%0: i64):  // pred: ^bb0
    "func.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_accept_1 {
            input: r#"func.func @single_case(%val: i32, %idx: index) -> index {
  cf.switch %val : i32, [
    default: ^bb1(%idx : index)
  ]
^bb1(%arg0: index):
  return %arg0 : index
}
"#,
            custom: r#"module {
  func.func @single_case(%arg0: i32, %arg1: index) -> index {
    cf.switch %arg0 : i32, [
      default: ^bb1(%arg1 : index)]
  ^bb1(%0: index):  // pred: ^bb0
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, index) -> index, sym_name = "single_case"}> ({
  ^bb0(%arg0: i32, %arg1: index):
    "cf.switch"(%arg0, %arg1)[^bb1] <{case_operand_segments = array<i32>, operandSegmentSizes = array<i32: 1, 1, 0>}> : (i32, index) -> ()
  ^bb1(%0: index):  // pred: ^bb0
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_accept_2 {
            input: r#"func.func @test_3_BranchOpInterface_type_1.b(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>) {
  %c0_i32 = arith.constant 0 : i32
  cf.switch %arg0 : i32, [
    default: ^bb1,
    42: ^bb2
  ] {tag = "flag"}
^bb1:
  memref.store %c0_i32, %arg1[] : memref<i32>
  cf.br ^bb3
^bb2:
  memref.store %c0_i32, %arg2[] : memref<i32>
  cf.br ^bb3
^bb3:
  return
}
"#,
            custom: r#"module {
  func.func @test_3_BranchOpInterface_type_1.b(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>) {
    %c0_i32 = arith.constant 0 : i32
    cf.switch %arg0 : i32, [
      default: ^bb1,
      42: ^bb2
    ] {tag = "flag"}
  ^bb1:  // pred: ^bb0
    memref.store %c0_i32, %arg1[] : memref<i32>
    cf.br ^bb3
  ^bb2:  // pred: ^bb0
    memref.store %c0_i32, %arg2[] : memref<i32>
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb1, ^bb2
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>, memref<i32>) -> (), sym_name = "test_3_BranchOpInterface_type_1.b"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "cf.switch"(%arg0)[^bb1, ^bb2] <{case_operand_segments = array<i32: 0>, case_values = dense<42> : vector<1xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> {tag = "flag"} : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "memref.store"(%0, %arg1) : (i32, memref<i32>) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb2:  // pred: ^bb0
    "memref.store"(%0, %arg2) : (i32, memref<i32>) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb1, ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_cover_0 {
            input: r#"func.func @switch(%flag : i32, %caseOperand : i32) {
  cf.switch %flag : i32, [
    default: ^bb1(%caseOperand : i32),
    42: ^bb2(%caseOperand : i32),
    43: ^bb3(%caseOperand : i32)
  ]

  ^bb1(%bb1arg : i32):
    return
  ^bb2(%bb2arg : i32):
    return
  ^bb3(%bb3arg : i32):
    return
}
"#,
            custom: r#"module {
  func.func @switch(%arg0: i32, %arg1: i32) {
    cf.switch %arg0 : i32, [
      default: ^bb1(%arg1 : i32),
      42: ^bb2(%arg1 : i32),
      43: ^bb3(%arg1 : i32)
    ]
  ^bb1(%0: i32):  // pred: ^bb0
    return
  ^bb2(%1: i32):  // pred: ^bb0
    return
  ^bb3(%2: i32):  // pred: ^bb0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "switch"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    "cf.switch"(%arg0, %arg1, %arg1, %arg1)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 1>, case_values = dense<[42, 43]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (i32, i32, i32, i32) -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "func.return"() : () -> ()
  ^bb2(%1: i32):  // pred: ^bb0
    "func.return"() : () -> ()
  ^bb3(%2: i32):  // pred: ^bb0
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

