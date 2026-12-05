#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.foreach`: Iterates over a range of values or ranges
///
/// `pdl_interp.foreach` iteratively selects an element from a range of values
/// and executes the region until pdl.continue is reached.
///
/// In the bytecode interpreter, this operation is implemented by looping over
/// the values and, for each selection, running the bytecode until we reach
/// pdl.continue. This may result in multiple matches being reported. Note
/// that the input range is mutated (popped from).
///
/// Example:
///
/// ```mlir
/// pdl_interp.foreach %op : !pdl.operation in %ops {
///   pdl_interp.continue
/// } -> ^next
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "pdl_interp.foreach",
    custom,
    traits(IsTerminator),
    types("values" = Tp::Dialect("pdl.range"))
)]
pub struct ForEachOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    pub region: RegionId,
    #[successor]
    pub successor: BlockId,
    #[dtype(strip = "pdl.range")]
    pub values_ty: Type<'a>,
}

/// `pdl_interp.foreach %op : !pdl.operation in %ops { .. } -> ^next`
impl<'a> crate::Parse<'a> for ForEachOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        use crate::Read;
        let name = crate::Str::from(alloc::string::String::from(p.sigil('%')?));
        p.expect(":")?;
        let elem = p.ty()?;
        p.expect_lit("in")?;
        let values = p.value()?;
        let elem_text = alloc::format!("{elem}");
        let values_ty = crate::Type::from_text(alloc::format!("!pdl.range<{}>", elem_text.trim_start_matches("!pdl.")).as_str()).or_else(|e| p.err(e.msg))?.owned();
        // the body's entry block takes the element
        let region = p.region_with_entry(alloc::vec![(name, elem, None)])?;
        let dict = p.opt_dict()?;
        p.expect("->")?;
        let successor = p.successor()?;
        let mut op = ForEachOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = ForEachOpParts { values, region, successor, values_ty };
        Ok((op, ForEachOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ForEachOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        use core::fmt::Write;
        let parts = ForEachOp::parts(p.ssa(), op);
        let Some(&[arg]) = p.entry_args(parts.region) else { return p.generic(op) };
        let arg_ty = p.ssa().value_type(arg);
        let attrs = crate::op::visible(p, op, &[]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(arg)?;
        write!(p, " : {arg_ty} in ")?;
        p.value(parts.values)?;
        p.write_char(' ')?;
        p.region(parts.region, false)?;
        p.attr_dict("", &attrs, &[])?;
        p.write_str(" -> ")?;
        p.successor(parts.successor)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept foreach_accept_0 {
            input: r#"func.func @foreach(%ops: !pdl.range<operation>) {
  pdl_interp.foreach %op : !pdl.operation in %ops {
    %val = pdl_interp.get_result 0 of %op
    pdl_interp.continue
  } -> ^end

  ^end:
    pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @foreach(%arg0: !pdl.range<operation>) {
    pdl_interp.foreach %arg1 : !pdl.operation in %arg0 {
      %0 = pdl_interp.get_result 0 of %arg1
      pdl_interp.continue
    } -> ^bb1
  ^bb1:  // pred: ^bb0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<operation>) -> (), sym_name = "foreach"}> ({
  ^bb0(%arg0: !pdl.range<operation>):
    "pdl_interp.foreach"(%arg0)[^bb1] ({
    ^bb0(%arg1: !pdl.operation):
      %0 = "pdl_interp.get_result"(%arg1) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.continue"() : () -> ()
    }) : (!pdl.range<operation>) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
