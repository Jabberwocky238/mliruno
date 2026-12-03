use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::arith::{CeilDivSI, CeilDivUI, Constant, DivSI, DivUI, MulI, RemSI, RemUI};
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::Speculatability;
use mlirformat::interfaces::Implementations;
use mlirformat::vector::VectorScaleOp;
use mlirformat::{Attribute, Const, Type};

use crate::{asm_result_names_only, Body, BodyCx, Dialect, DialectInliner, InlineAll, OpId, ValueId};

pub struct ArithDialect;

impl Dialect for ArithDialect {
    fn namespace(&self) -> &str {
        "arith"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, Constant: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, MulI: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, DivUI: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, CeilDivUI: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, RemUI: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, DivSI: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, CeilDivSI: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, RemSI: ConditionallySpeculatable);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for Constant<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], &constant_name(&self.value, &self.result));
    }

    asm_result_names_only!();
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for MulI<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        if let Some(n) = vscale_name(b, self) {
            set_name_fn(b[op].results[0], &n);
        } else {
            for (v, n) in b.ods_result_names(op) {
                set_name_fn(v, &n);
            }
        }
    }

    asm_result_names_only!();
}

/// Speculatable when `divisor`'s range passes `safe`: the test that rules out a fault (or
/// undefined behavior) dividing by it
fn division<'a>(b: &Body<'a>, divisor: ValueId, safe: impl Fn(&crate::IntRange) -> bool) -> Speculatability {
    if b.int_range(divisor).is_some_and(|r| safe(&r)) { Speculatability::Speculatable } else { Speculatability::NotSpeculatable }
}

macro_rules! unsigned_division {
    ($($op:ident),+) => {$(
        impl<'a> ConditionallySpeculatable<'a, BodyCx> for $op<'a> {
            fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
                division(b, self.rhs, |r| r.unsigned_divisor())
            }
        }
    )+};
}

unsigned_division!(DivUI, CeilDivUI, RemUI);

impl<'a> ConditionallySpeculatable<'a, BodyCx> for DivSI<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        division(b, self.rhs, |r| r.signed_divisor())
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for CeilDivSI<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        division(b, self.rhs, |r| r.signed_divisor())
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for RemSI<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        division(b, self.rhs, |r| r.without_zero_s())
    }
}

/// The name `arith.constant` gives its result: `c<value>_<type>`, `true`, `false` or `cst`
fn constant_name(value: &Attribute<'_>, ty: &Type<'_>) -> Cow<'static, str> {
    let int = match Const::try_from(value).ok().filter(|c| !c.elements).and_then(|c| c.as_int()) {
        Some(i) => Some(Cow::Owned(i.to_decimal(true))),
        None => match value {
            Attribute::Int { lit, .. } if lit.trim_start_matches('-').bytes().all(|c| c.is_ascii_digit()) => Some(Cow::Owned(String::from(&**lit))),
            _ => None,
        },
    };
    match (int, ty) {
        (Some(i), Type::Integer { width: 1, .. }) => Cow::Borrowed(if i == "0" { "false" } else { "true" }),
        (Some(i), t @ Type::Integer { .. }) => Cow::Owned(format!("c{i}_{t}")),
        (Some(i), _) => Cow::Owned(format!("c{i}")),
        (None, _) => Cow::Borrowed("cst"),
    }
}

/// `c<n>_vscale` for an index `arith.muli` of a constant `n` and `vector.vscale`
fn vscale_name(b: &Body<'_>, m: &MulI<'_>) -> Option<Cow<'static, str>> {
    if !matches!(m.result, Type::Index) {
        return None;
    }
    let vscale = |v: ValueId| b.def_op(v).is_some_and(|d| b[d].typed::<VectorScaleOp>().is_some());
    let (l, r) = (m.lhs, m.rhs);
    let base = match (b.int_constant(l), b.int_constant(r)) {
        (Some(c), _) if vscale(r) => c,
        (_, Some(c)) if vscale(l) => c,
        _ => return None,
    };
    Some(Cow::Owned(format!("c{base}_vscale")))
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use alloc::format;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;

    use mlirformat::{Attribute, Error, Shaped, ShapedKind, Type};

    use super::ArithDialect;
    use crate::{buffer_of, buffer_type, replace_with_buffers, AliasingValue, AnalysisState, Body, Bufferizable, BufferizationOptions, OpData, OpId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Operand};

    struct Constant;
    struct IndexCast;
    struct Select;

    impl ArithDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "arith.constant" => &Constant,
                "arith.index_cast" => &IndexCast,
                "arith.select" => &Select,
                _ => return None,
            })
        }
    }

    fn module_of(b: &Body<'_>, op: OpId) -> Option<OpId> {
        let mut at = b.parent_op(op);
        while let Some(p) = at {
            if b[p].name() == "builtin.module" {
                return Some(p);
            }
            at = b.parent_op(p);
        }
        None
    }

    impl Bufferizable for Constant {
        fn writable(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: ValueId) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let r = rw.body[op].results[0];
            let Type::Shaped(t) = rw.body[r].ty.clone() else { return Err(Error("expected a tensor".into())) };
            if t.shape.is_none() {
                return Err(Error("expected a ranked tensor".into()));
            }
            let Some(space) = o.default_memory_space(&t) else { return Err(Error(format!("'{}' op could not infer memory space", rw.body[op].name()))) };
            let Some(module) = module_of(rw.body, op) else { return Err(Error("no module".into())) };
            let value = rw.body[op].get("value").expect("a value");
            let alignment = o.buffer_alignment;
            let block = rw.body[rw.body[module].regions()[0]].blocks[0];
            let existing = rw.body.ops(block).find(|g| {
                let g = &rw.body[*g];
                g.name() == "memref.global"
                    && g.get("initial_value").as_ref() == Some(&value)
                    && g.get("alignment").map_or(0, |a| if let Attribute::Int { lit, .. } = a { lit.parse().unwrap_or(0) } else { 0 }) == alignment
            });
            let (name, ty) = match existing {
                Some(g) => {
                    let name = String::from(rw.body.sym_name(g).unwrap_or_default());
                    let ty = match rw.body[g].get("type") {
                        Some(Attribute::Type(ty)) => ty.clone(),
                        _ => return Err(Error("a global without a type".into())),
                    };
                    (name, ty)
                }
                None => {
                    let dims = t.dims().unwrap_or_default();
                    let shape: Vec<String> = dims.iter().map(|d| format!("{d}")).collect();
                    let base = format!("__constant_{}x{}", shape.join("x"), t.elem);
                    let mut name = base.clone();
                    let mut k = 0;
                    while rw.body.lookup(module, &name).is_some() {
                        name = format!("{base}_{k}");
                        k += 1;
                    }
                    let ty = BufferizationOptions::identity(&Shaped { kind: ShapedKind::Tensor, ..*t.clone() }, space);
                    let mut data = OpData::build("memref.global")
                        .with("sym_name", Attribute::str(&name))
                        .with("sym_visibility", Attribute::str(&String::from("private")))
                        .with("type", Attribute::Type(ty.clone()))
                        .with("initial_value", value)
                        .flag("constant");
                    if alignment > 0 {
                        data.set("alignment", Attribute::i64(alignment as i64));
                    }
                    data.loc.clone_from(&rw.body[op].loc());
                    let saved = rw.ip;
                    rw.set_start(block);
                    rw.create(data, &[]);
                    rw.ip = saved;
                    (name, ty)
                }
            };
            let g = rw.create(OpData::build("memref.get_global").with("name", Attribute::SymbolRef(vec![name.into()])), &[ty]);
            let v = rw.body[g].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for IndexCast {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, _): Operand) -> Vec<AliasingValue> {
            vec![AliasingValue::equivalent(b[op].results[0])]
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let src = rw.body[op].operands()[0];
            let source = buffer_of(rw, o, src)?;
            let elem = rw.body[rw.body[op].results[0]].ty.element_type().clone();
            let Type::Shaped(m) = rw.body[source].ty.clone() else { return Err(Error("expected a memref".into())) };
            let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { elem: elem.into(), ..*m }));
            let c = rw.create(OpData::build("arith.index_cast").operands(&[source]), &[ty]);
            let v = rw.body[c].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for Select {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, _): Operand) -> Vec<AliasingValue> {
            vec![AliasingValue { value: b[op].results[0], relation: crate::BufferRelation::Equivalent, definite: false }]
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let t = crate::buffer_type_in(o, b, b[op].operands()[1], stack)?;
            let f = crate::buffer_type_in(o, b, b[op].operands()[2], stack)?;
            if t == f {
                return Ok(t);
            }
            let (Type::Shaped(tm), Type::Shaped(fm)) = (&t, &f) else { return Err(Error("expected memrefs".into())) };
            let space = |m: &Shaped<'a>| m.extras.iter().find(|a| !a.is_layout()).cloned();
            if space(tm) != space(fm) {
                return Err(Error(format!("'{}' op inconsistent memory space on true/false operands", b[op].name())));
            }
            Ok(BufferizationOptions::fully_dynamic(&Shaped { kind: ShapedKind::Tensor, extras: Vec::new(), ..*tm.clone() }, space(tm)))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let cond = rw.body[op].operands()[0];
            if rw.body[cond].ty != Type::int(1) {
                return Err(Error(format!("'{}' op only i1 condition values are supported", rw.body[op].name())));
            }
            let (tv, fv) = (rw.body[op].operands()[1], rw.body[op].operands()[2]);
            let mut t = buffer_of(rw, o, tv)?;
            let mut f = buffer_of(rw, o, fv)?;
            if rw.body[t].ty != rw.body[f].ty {
                let target = buffer_type(o, rw.body, rw.body[op].results[0])?;
                for x in [&mut t, &mut f] {
                    if rw.body[*x].ty != target {
                        let c = rw.create(OpData::build("memref.cast").operands(&[*x]), &[target.clone()]);
                        *x = rw.body[c].results[0];
                    }
                }
            }
            let ty = rw.body[t].ty.clone();
            let s = rw.create(OpData::build("arith.select").operands(&[cond, t, f]), &[ty]);
            let v = rw.body[s].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }
}
