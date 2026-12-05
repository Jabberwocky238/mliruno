//! The test ops of a custom form of C++ (TestOpDefs.cpp, TestOpsSyntax.cpp), written as an
//! outside crate writes its own: with mlirformat's public interface alone. Each op is `custom` in
//! its declaration (`test.rs`); its `Parse` builds it through the parts `#[mlir::op]` makes
//! (`<Op>Parts`, `Op::state`), its `Print` reads them back (`Op::parts`).

use core::fmt::{self, Write};
use core::marker::PhantomData;
use mlircontext::{At, Attribute, NamedAttr, OpId, OperationState, RegionId, SSA, Sep, Str, Type, ValueId};
use mlirformat::{mlir, AsmNamed, Op, Parse, Parser, Print, Printer, Registry, R};

use super::test::*;

/// The strings of attribute `names`, a result's name each (`getAsmResultNames`, TestOpDefs.cpp)
fn names_of(names: Option<Attribute<'_>>) -> AsmNamed {
    match names {
        Some(Attribute::Array(ns)) => ns
            .iter()
            .map(|n| match n {
                Attribute::Str { lit, .. } => Some(lit.to_string()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub(super) fn pretty_names<'a, O: Registry<'a>>(op: &StringAttrPrettyNameOp<'a>, _: &SSA<'a, O>, _: OpId) -> AsmNamed {
    names_of(op.prop("names"))
}

pub(super) fn custom_names<'a, O: Registry<'a>>(op: &CustomResultsNameOp<'a>, _: &SSA<'a, O>, _: OpId) -> AsmNamed {
    names_of(op.prop("names"))
}

/// The properties and the attributes of `op`, by name: one dictionary as its custom form writes it
fn all_attrs<'a, O: Registry<'a>>(p: &Printer<'_, '_, 'a, O>, op: OpId) -> Vec<NamedAttr<'a>> {
    let mut all = p.properties(op);
    all.extend(p.attributes(op));
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// `%x, %y = test.string_attr_pretty_name attributes {..}`: an `i32` for each name, `names` from
/// them unless the dict has it (TestOpDefs.cpp)
impl<'a> Parse<'a> for StringAttrPrettyNameOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let count = p.result_count();
        let written: Vec<(Str<'a>, u32)> = p.result_names().to_vec();
        let mut dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        if count > 0 && !dict.iter().any(|a| a.name == "names") {
            let names = written.iter().flat_map(|(n, k)| {
                let n = if n.starts_with(|c: char| c.is_ascii_digit()) { "" } else { &**n };
                core::iter::repeat_n(Attribute::str(n), *k as usize)
            });
            dict.push(NamedAttr { name: "names".into(), value: Some(Attribute::Array(names.collect())) });
        }
        let mut op = StringAttrPrettyNameOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let state = StringAttrPrettyNameOp::state(StringAttrPrettyNameOpParts { r: vec![Type::int(32); count] }.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> Print<'a> for StringAttrPrettyNameOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let attrs = all_attrs(p, op);
        let results = p.ssa().results(op).to_vec();
        let agree = match self.prop("names") {
            Some(Attribute::Array(ns)) if ns.len() == results.len() => ns.iter().zip(&results).all(|(n, v)| match n {
                Attribute::Str { lit, .. } => p.value_text(*v).strip_prefix('%') == Some(&**lit),
                _ => false,
            }),
            _ => false,
        };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.attr_dict("attributes ", &attrs, if agree { &["names"] } else { &[] })
    }
}

/// `test.wrapping_region wraps "some.op"(..) : (..) -> (..)`: the op in its region, returned by
/// a `test.return` (TestOpsSyntax.cpp)
impl<'a> Parse<'a> for WrappingRegionOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        p.expect_lit("wraps")?;
        if !p.at(b'"') {
            return p.err("expected a generic op");
        }
        let inner = p.op()?;
        let (region, b, _) = p.built_region(&[]);
        p.ssa_mut().insert(inner, At::End(b));
        let values = p.ssa().results(inner).to_vec();
        let result: Vec<Type<'a>> = values.iter().map(|v| p.ssa().value_type(*v).clone()).collect();
        p.build_generic(b, "test.return", &values, &result, &[], Vec::new(), Vec::new())?;
        let state = WrappingRegionOp::state(WrappingRegionOpParts { region, result }.typed(p), Vec::new(), None);
        Ok((WrappingRegionOp::default(), state))
    }
}

impl<'a> Print<'a> for WrappingRegionOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = WrappingRegionOp::parts(p.ssa(), op);
        let inner = match p.blocks_of(parts.region) {
            [b] => match p.ops_of(*b)[..] {
                [inner, ret] if p.ssa().name(ret) == "test.return" && p.ssa().operands(ret) == p.ssa().results(inner) && all_attrs(p, op).is_empty() => Some(inner),
                _ => None,
            },
            _ => None,
        };
        let Some(inner) = inner else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_str(" wraps ")?;
        p.generic(inner)
    }
}

/// `test.pretty_printed_region %a, %b (region) : (t, t) -> t`; its pretty form
/// (`start test.special.op end`) builds an op of no dialect, which this crate does not read
/// (TestOpsSyntax.cpp)
impl<'a> Parse<'a> for PrettyPrintedRegionOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let operands = p.values()?;
        if p.eat_kw("start") {
            return p.err("unregistered op `test.special.op`");
        }
        let [input1, input2] = operands[..] else { return p.err("two operands") };
        p.expect("(")?;
        let region = p.region()?;
        p.expect(")")?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        let ([input1_ty, input2_ty], [result]) = (&ty.inputs[..], &ty.results[..]) else { return p.err("a type `(t, t) -> t`") };
        let (input1_ty, input2_ty, result) = (input1_ty.clone(), input2_ty.clone(), result.clone());
        let mut op = PrettyPrintedRegionOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let state = PrettyPrintedRegionOp::state(PrettyPrintedRegionOpParts { input1, input2, region, input1_ty, input2_ty, result }.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> Print<'a> for PrettyPrintedRegionOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = PrettyPrintedRegionOp::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.values(&[parts.input1, parts.input2], ", ")?;
        p.write_str(" (")?;
        p.region(parts.region, true)?;
        p.write_char(')')?;
        p.attr_dict("", &all_attrs(p, op), &[])?;
        write!(p, " : ({}, {}) -> {}", parts.input1_ty, parts.input2_ty, parts.result)
    }
}

/// `test.polyfor %i, %j {..}`: the `index` arguments of the region's entry block
/// (TestOpsSyntax.cpp)
impl<'a> Parse<'a> for PolyForOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let mut args = Vec::new();
        while p.at(b'%') {
            args.push((Str::from(p.sigil('%')?), Type::Index, None));
            if !p.eat(",") {
                break;
            }
        }
        let region = p.region_with_entry(args)?;
        let loc = p.opt_loc()?;
        let state = PolyForOp::state(PolyForOpParts { region, __lifetime: PhantomData }.typed(p), Vec::new(), loc);
        Ok((PolyForOp::default(), state))
    }
}

impl<'a> Print<'a> for PolyForOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = PolyForOp::parts(p.ssa(), op);
        let args = p.entry_args(parts.region).unwrap_or(&[]).to_vec();
        if !all_attrs(p, op).is_empty() || args.iter().any(|a| *p.ssa().value_type(*a) != Type::Index) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.values(&args, ", ")?;
        p.write_char(' ')?;
        p.region(parts.region, false)
    }
}

/// `test.with_bounds_region {umin = .., ..} %x : t {..}` (TestOpDefs.cpp)
impl<'a> Parse<'a> for TestWithBoundsRegionOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let dict = p.opt_dict()?;
        let name = Str::from(p.sigil('%')?);
        p.expect(":")?;
        let ty = p.ty()?;
        let region = p.region_with_entry(vec![(name, ty, None)])?;
        let mut op = TestWithBoundsRegionOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let state = TestWithBoundsRegionOp::state(TestWithBoundsRegionOpParts { region, __lifetime: PhantomData }.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> Print<'a> for TestWithBoundsRegionOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = TestWithBoundsRegionOp::parts(p.ssa(), op);
        let Some(&[arg]) = p.entry_args(parts.region) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.attr_dict("", &all_attrs(p, op), &[])?;
        p.write_char(' ')?;
        p.block_arg(arg)?;
        p.write_char(' ')?;
        p.region(parts.region, false)
    }
}

/// `test.affine_scope {..}` (TestOpDefs.cpp)
impl<'a> Parse<'a> for AffineScopeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let region = p.region()?;
        let loc = p.opt_loc()?;
        let state = AffineScopeOp::state(AffineScopeOpParts { region, __lifetime: PhantomData }.typed(p), Vec::new(), loc);
        Ok((AffineScopeOp::default(), state))
    }
}

impl<'a> Print<'a> for AffineScopeOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = AffineScopeOp::parts(p.ssa(), op);
        if !all_attrs(p, op).is_empty() || p.entry_has_args(parts.region) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.region(parts.region, false)
    }
}

/// `test.single_no_terminator_custom_asm_op{..}` (TestOpDefs.cpp): the region right after the name
impl<'a> Parse<'a> for SingleNoTerminatorCustomAsmOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let region = p.region()?;
        let loc = p.opt_loc()?;
        let state = SingleNoTerminatorCustomAsmOp::state(SingleNoTerminatorCustomAsmOpParts { region, __lifetime: PhantomData }.typed(p), Vec::new(), loc);
        Ok((SingleNoTerminatorCustomAsmOp::default(), state))
    }
}

impl<'a> Print<'a> for SingleNoTerminatorCustomAsmOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = SingleNoTerminatorCustomAsmOp::parts(p.ssa(), op);
        if !all_attrs(p, op).is_empty() || p.entry_has_args(parts.region) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.region(parts.region, false)
    }
}

/// `test.with_nice_properties "foo bar" is -3`: property `prop`, `{label = "foo bar", value = -3
/// : i32}`, in its own syntax (`customPrintProperties`, TestDialect.cpp)
impl<'a> Parse<'a> for TestOpWithNiceProperties<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let label = if p.at(b'"') { Attribute::Str { lit: p.string()?.into(), ty: None } } else { Attribute::str(p.ident()?) };
        p.expect_lit("is")?;
        let neg = p.eat("-");
        let n: i128 = p.number()?;
        let value = Attribute::of_int(if neg { -n } else { n }, Type::int(32));
        let op = TestOpWithNiceProperties { prop: Attribute::Dict(vec![NamedAttr { name: "label".into(), value: Some(label) }, NamedAttr { name: "value".into(), value: Some(value) }]), ..Default::default() };
        let attrs = p.opt_dict()?;
        let loc = p.opt_loc()?;
        let state = TestOpWithNiceProperties::state(TestOpWithNicePropertiesParts { __lifetime: PhantomData }.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> Print<'a> for TestOpWithNiceProperties<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Attribute::Dict(prop) = &self.prop else { return p.generic(op) };
        let field = |k: &str| prop.iter().find(|a| a.name == k).and_then(|a| a.value.as_ref());
        let (Some(Attribute::Str { lit, .. }), Some(value)) = (field("label"), field("value")) else { return p.generic(op) };
        let Ok(value) = value.int() else { return p.generic(op) };
        if prop.len() != 2 {
            return p.generic(op);
        }
        let keyword = lit.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && lit.chars().all(|c| c.is_ascii_alphanumeric() || "_$.".contains(c));
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if keyword { write!(p, " {lit}")? } else { write!(p, " \"{lit}\"")? }
        write!(p, " is {value}")?;
        p.attr_dict("", &p.attributes(op), &[])
    }
}

/// `test.region_if %a, %b: t, u -> (r) then {..} else {..} join {..}`
#[mlir::op(
    "test.region_if",
    custom,
    results(results)
)]
pub struct RegionIfOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[region(name = "joinRegion")]
    pub join_region: RegionId,
    pub operand_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> Print<'a> for RegionIfOp<'a> {
    fn print<O: Registry<'a>>(&self, op: OpId, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let parts = RegionIfOp::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.values(&parts.operand, ", ")?;
        write!(p, ": {}", Sep(&parts.operand_ty, ", "))?;
        if !parts.results.is_empty() {
            p.write_str(" -> ")?;
            p.arrow_types(&parts.results)?;
        }
        p.write_str(" then ")?;
        p.region(parts.then_region, true)?;
        p.write_str(" else ")?;
        p.region(parts.else_region, true)?;
        p.write_str(" join ")?;
        p.region(parts.join_region, true)?;
        p.attr_dict("", &p.attributes(op), &[])
    }
}

impl<'a> Parse<'a> for RegionIfOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let operand = p.values()?;
        p.expect(":")?;
        let operand_ty = p.types()?;
        if operand.len() != operand_ty.len() {
            return p.err("as many types as operands");
        }
        let results = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        p.expect_lit("then")?;
        let then_region = p.region()?;
        p.expect_lit("else")?;
        let else_region = p.region()?;
        p.expect_lit("join")?;
        let join_region = p.region()?;
        let attrs = p.opt_dict()?;
        let loc = p.opt_loc()?;
        let state = RegionIfOp::state(RegionIfOpParts { operand, then_region, else_region, join_region, operand_ty, results }.typed(p), attrs, loc);
        Ok((RegionIfOp::default(), state))
    }
}

/// `RegionIfOp`'s `RegionBranchOpInterface` (TestOpDefs.cpp): in, the then and else regions,
/// which pass the op's operands; from them, the join region; from the join region, out. Each
/// region runs at most once.
impl<'a> mlirformat::RegionBranchOpInterface<'a> for RegionIfOp<'a> {
    fn get_entry_successor_operands<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, _: mlirformat::Succ) -> Vec<ValueId> {
        ssa.operands(op).to_vec()
    }

    fn get_successor_regions<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: mlirformat::Point) -> Vec<mlirformat::Succ> {
        match point {
            mlirformat::Point::Parent => vec![mlirformat::Succ::Region(0), mlirformat::Succ::Region(1)],
            mlirformat::Point::Terminator(t) => {
                let join = ssa.regions(op)[2];
                if ssa.parent_block(t).and_then(|b| ssa.block_parent(b)) == Some(join) { vec![mlirformat::Succ::Parent] } else { vec![mlirformat::Succ::Region(2)] }
            }
        }
    }

    fn get_successor_inputs<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: mlirformat::Succ) -> Vec<ValueId> {
        match successor {
            mlirformat::Succ::Parent => ssa.results(op).to_vec(),
            mlirformat::Succ::Region(k) => ssa.blocks(ssa.regions(op)[k]).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default(),
        }
    }

    fn get_region_invocation_bounds<O: Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, _: &[Option<Attribute<'a>>]) -> Vec<mlirformat::InvocationBounds> {
        vec![mlirformat::InvocationBounds { lower: 0, upper: Some(1) }; 3]
    }
}

/// `ConditionallySpeculatableOp::getSpeculatability` (TestOps.td): speculatable where its input
/// is a constant (upstream: an `arith.constant`; here any constant-like op, as a registry
/// generic over its ops can ask)
impl<'a> mlirformat::ConditionallySpeculatable<'a> for ConditionallySpeculatableOp<'a> {
    fn get_speculatability<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> mlirformat::Speculatability {
        let constant = ssa.defining_op(ssa.operands(op)[0]).is_some_and(|d| ssa.spec(d).traits.set.constant_like);
        if constant {
            mlirformat::Speculatability::Speculatable
        } else {
            mlirformat::Speculatability::NotSpeculatable
        }
    }
}

/// `test.graph_loop` (TestOps.td): a loop of its body
impl<'a> mlirformat::LoopLikeOpInterface<'a> for TestGraphLoopOp<'a> {
    fn get_loop_regions<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId> {
        vec![ssa.region(op, 0)]
    }
}
