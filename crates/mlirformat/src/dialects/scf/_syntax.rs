#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from scf_ops.rs ----

/// `(%i, %j)`: names
pub(super) fn ivs<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Vec<String>> {
    p.expect("(")?;
    let mut names = Vec::new();
    while !p.eat(")") {
        names.push(String::from(p.sigil('%')?));
        p.eat(",");
    }
    Ok(names)
}

/// Whether `r` has at most `max` blocks, none with arguments
pub(super) fn plain<'a, O: crate::Registry<'a>>(p: &Printer<'_, '_, 'a, O>, r: RegionId, max: usize) -> bool {
    let blocks = p.blocks_of(r);
    blocks.len() <= max && blocks.iter().all(|b| p.args_of(*b).is_empty())
}

#[cfg(any())] // phase 4 2c: gated
/// Writes `%arg = %init` pairs
pub(super) fn bind<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, args: &[crate::BlockArg<'_>], inits: &[ValueId]) -> fmt::Result {
    for (i, (a, v)) in args.iter().zip(inits).enumerate() {
        if i > 0 {
            p.write_str(", ")?;
        }
        p.value(a.value)?;
        p.write_str(" = ")?;
        p.value(*v)?;
    }
    Ok(())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The scf ops of a custom form of MLIR's C++ over their generated structs: `scf.forall` and
/// `scf.parallel`
mod by_hand {
    use crate::{ir::Operation, Attribute, FunctionType, Str, Type};
    use crate::op::{self as hand, by_hand, prop, segments, split, visible};
    use crate::parse::{Parser, R};
    use crate::{print::Printer, Sep};
    use crate::scf;
    use crate::{RegionId, ValueId};
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::fmt::{self, Write};

    pub fn templates() -> Vec<Template> {
        vec![
            by_hand(scf::ForallOp::template(), print_forall),
            by_hand(scf::ParallelOp::template(), print_parallel),
            by_hand(scf::InParallelOp::template(), print_in_parallel),
        ]
    }


    fn write_ivs<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, args: &[crate::BlockArg<'_>]) -> fmt::Result {
        p.write_char('(')?;
        for (i, a) in args.iter().enumerate() {
            p.write_str(if i > 0 { ", " } else { "" })?;
            p.value(a.value)?;
        }
        p.write_char(')')
    }

    fn print_forall<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [body] = op.regions.as_slice() else { return None };
        let [nl, nu, ns, no] = hand::sizes(op)?[..] else { return None };
        let lb = prop(op, "staticLowerBound")?.dense_values()?;
        let ub = prop(op, "staticUpperBound")?.dense_values()?;
        let st = prop(op, "staticStep")?.dense_values()?;
        let n = ub.len();
        if lb.len() != n || st.len() != n || hand::dynamic_count(&lb) != nl || hand::dynamic_count(&ub) != nu || hand::dynamic_count(&st) != ns || nl + nu + ns + no != op.operands.len() || op.ty.results.len() != no {
            return None;
        }
        let args = p.entry_args(*body)?;
        if args.len() != n + no {
            return None;
        }
        let (lbs, rest) = op.operands.split_at(nl);
        let (ubs, rest) = rest.split_at(nu);
        let (steps, outs) = rest.split_at(ns);
        // (MLIR's `isNormalized`: its bounds' `getConstantIntValue`, a dynamic one an `arith.constant`'s)
        let all = |statics: &[i64], dynamic: &[ValueId], want: i64| {
            let mut dynamic = dynamic.iter();
            statics.iter().all(|s| match *s == i64::MIN {
                true => dynamic.next().and_then(|v| p.constant_int(*v)) == Some(want),
                false => *s == want,
            })
        };
        let normalized = all(&lb, lbs, 0) && all(&st, steps, 1);
        let attrs = visible(op, &["operandSegmentSizes", "staticLowerBound", "staticUpperBound", "staticStep"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            write_ivs(p, &args[..n])?;
            if normalized {
                p.write_str(" in ")?;
                hand::write_mixed(p, "(", ")", &ub, ubs)?;
            } else {
                p.write_str(" = ")?;
                hand::write_mixed(p, "(", ")", &lb, lbs)?;
                p.write_str(" to ")?;
                hand::write_mixed(p, "(", ")", &ub, ubs)?;
                p.write_str(" step ")?;
                hand::write_mixed(p, "(", ")", &st, steps)?;
            }
            if no > 0 {
                p.write_str(" shared_outs")?;
                p.write_char('(')?;
                for (i, (a, v)) in args[n..].iter().zip(outs).enumerate() {
                    p.write_str(if i > 0 { ", " } else { "" })?;
                    p.value(a.value)?;
                    p.write_str(" = ")?;
                    p.value(*v)?;
                }
                p.write_char(')')?;
                write!(p, " -> ({})", Sep(&op.ty.results, ", "))?;
            }
            p.write_char(' ')?;
            if no == 0 {
                p.region_body(*body, "scf.forall.in_parallel")?;
            } else {
                p.region(*body, false)?;
            }
            p.attr_dict("", &attrs, &[])?;
            p.loc(&op.loc)
        })())
    }

    fn print_parallel<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [body] = op.regions.as_slice() else { return None };
        let [nl, nu, ns, ni] = hand::sizes(op)?[..] else { return None };
        if nl != nu || nu != ns || nl + nu + ns + ni != op.operands.len() || op.ty.results.len() != ni {
            return None;
        }
        let args = p.entry_args(*body)?;
        if args.len() != nl {
            return None;
        }
        let (lbs, rest) = op.operands.split_at(nl);
        let (ubs, rest) = rest.split_at(nu);
        let (steps, inits) = rest.split_at(ns);
        let attrs = visible(op, &["operandSegmentSizes"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            write_ivs(p, &args)?;
            p.write_str(" = (")?;
            p.values(lbs, ", ")?;
            p.write_str(") to (")?;
            p.values(ubs, ", ")?;
            p.write_str(") step (")?;
            p.values(steps, ", ")?;
            p.write_char(')')?;
            if ni > 0 {
                p.write_str(" init (")?;
                p.values(inits, ", ")?;
                p.write_str(") -> ")?;
                hand::write_results(p, &op.ty.results)?;
            }
            p.write_char(' ')?;
            p.region(*body, false)?;
            p.attr_dict("", &attrs, &[])?;
            p.loc(&op.loc)
        })())
    }

    fn print_in_parallel<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [body] = op.regions.as_slice() else { return None };
        if !op.operands.is_empty() || hand::entry_has_args(p, *body) {
            return None;
        }
        let attrs = visible(op, &[]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.region(*body, false)?;
            p.attr_dict("", &attrs, &[])?;
            p.loc(&op.loc)
        })())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The ops of the dialect read and written by hand
pub(crate) fn hand_templates() -> alloc::vec::Vec<crate::Template> {
    by_hand::templates()
}
