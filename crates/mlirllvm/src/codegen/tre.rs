//! Tail recursion as a loop (LLVM's `TailRecursionElimination`): a function's call of itself
//! whose result it returns, or returns combined by an associative and commutative operation
//! (an integer `add` or `mul`) with a value computed before the call, becomes a jump back to its
//! start: the call's arguments become the parameters, the combination is kept in an
//! accumulator (`acc`) the other returns then combine theirs with. `fib(n - 1) + fib(n - 2)`
//! makes one call instead of two.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{Attribute, Type, llvm};

use crate::{BlockId, Body, OpId, RegionId, ValueId};

/// How a return site gets back to the start.
enum Site {
    /// `return f(args)` (or `f(args); return` of a function returning nothing).
    Tail { ret: OpId, call: OpId },
    /// `return f(args) op x`.
    Acc { ret: OpId, call: OpId, comb: OpId, x: ValueId },
}

/// The combination of an accumulator site: an integer `add` or `mul`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Comb {
    Add,
    Mul,
}

impl Comb {
    fn of(body: &Body<'_>, op: OpId) -> Option<Comb> {
        if body[op].is::<llvm::AddOp>() {
            Some(Comb::Add)
        } else if body[op].is::<llvm::MulOp>() {
            Some(Comb::Mul)
        } else {
            None
        }
    }

    fn identity(self) -> i128 {
        match self {
            Comb::Add => 0,
            Comb::Mul => 1,
        }
    }

    /// `lhs op rhs`, without the wrap flags of the original (reassociated, they need not hold).
    fn make<'a>(self, lhs: ValueId, rhs: ValueId, res: Type<'a>) -> Box<dyn mlirformat::Op<'a> + 'a> {
        match self {
            Comb::Add => Box::new(llvm::AddOp { lhs, rhs, res, ..Default::default() }),
            Comb::Mul => Box::new(llvm::MulOp { lhs, rhs, res, ..Default::default() }),
        }
    }
}

/// The function `f` with its self-recursive tail calls made a loop.
pub fn eliminate(body: &mut Body<'_>, f: OpId) {
    let Some(name) = body[f].get_str("sym_name").map(String::from) else { return };
    if body[f].regions().is_empty() || variadic(body, f) {
        return;
    }
    let region = body[f].regions()[0];
    if body[region].blocks.is_empty() {
        return;
    }
    fold_returns(body, region);
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    // a frame object made on each round would be made anew each time round the loop
    if blocks.iter().any(|&b| body.block_ops(b).iter().any(|&o| body[o].is::<llvm::AllocaOp>())) {
        return;
    }
    let params = body[blocks[0]].args.len();
    let mut sites = Vec::new();
    let mut comb: Option<Comb> = None;
    for &b in &blocks {
        let ops = body.block_ops(b);
        let Some(&ret) = ops.last() else { continue };
        if !body[ret].is::<llvm::ReturnOp>() {
            continue;
        }
        let n = ops.len();
        let own = |body: &Body<'_>, c: OpId| self_call(body, c, &name, params);
        match body[ret].operands()[..] {
            [] if n >= 2 && own(body, ops[n - 2]) && body[ops[n - 2]].results.iter().all(|&r| body[r].uses.is_empty()) => {
                sites.push(Site::Tail { ret, call: ops[n - 2] });
            }
            [v] if n >= 2 && ops[n - 2] == body.def_op(v).unwrap_or(ret) && own(body, ops[n - 2]) && body[v].uses.single().is_some() => {
                sites.push(Site::Tail { ret, call: ops[n - 2] });
            }
            [v] if n >= 3 => {
                let (call, c) = (ops[n - 3], ops[n - 2]);
                let Some(k) = Comb::of(body, c) else { continue };
                if body.def_op(v) != Some(c) || !own(body, call) || comb.is_some_and(|m| m != k) {
                    continue;
                }
                let r = body[call].results[0];
                let (a, x) = (body[c].operands()[0], body[c].operands()[1]);
                let x = match (a == r, x == r) {
                    (true, false) => x,
                    (false, true) => a,
                    _ => continue,
                };
                if body[r].uses.single().is_none() || body[v].uses.single().is_none() {
                    continue;
                }
                comb = Some(k);
                sites.push(Site::Acc { ret, call, comb: c, x });
            }
            _ => {}
        }
    }
    if sites.is_empty() {
        return;
    }
    let entry = blocks[0];
    let types: Vec<Type<'_>> = body[entry].args.iter().map(|&a| body[a].ty.clone()).collect();
    let ret_ty = body[f].get("function_type").and_then(|t| match t {
        Attribute::Type(t) => match mlirformat::llvm_types::LlvmType::try_from(&t) {
            Ok(mlirformat::llvm_types::LlvmType::Func { ret, .. }) => Some((*ret).clone()),
            _ => None,
        },
        _ => None,
    });
    // the new entry: the parameters, on to the old one with the accumulator's identity
    let start = body.add_block_with(region, types.iter().map(|t| (t.clone(), None)).collect::<Vec<_>>());
    let order: Vec<BlockId> = core::iter::once(start).chain(body[region].blocks.iter().copied().filter(|&b| b != start)).collect();
    body[region].blocks = order.into();
    let mut args: Vec<ValueId> = body[start].args.iter().copied().collect();
    let acc = match (comb, &ret_ty) {
        (Some(k), Some(t)) => {
            let id = body.create_op_for(start, Box::new(llvm::ConstantOp { value: Attribute::integer(k.identity(), t.clone()), res: t.clone(), ..Default::default() }));
            body.insert(id, start, None);
            args.push(body[id].results[0]);
            Some((k, body.add_arg(entry, t.clone()), t.clone()))
        }
        (Some(_), None) => return,
        _ => None,
    };
    jump(body, start, entry, args);
    for site in sites {
        let (ret, call, extra) = match site {
            Site::Tail { ret, call } => (ret, call, None),
            Site::Acc { ret, call, comb, x } => (ret, call, Some((comb, x))),
        };
        let Some(b) = body[ret].parent else { continue };
        let mut to: Vec<ValueId> = body[call].operands().iter().copied().collect();
        if let Some((k, a, t)) = &acc {
            // the accumulator, combined with this site's value (unchanged at a plain tail call)
            let next = match extra {
                Some((_, x)) => {
                    let id = body.create_op_for(b, k.make(*a, x, t.clone()));
                    let at = body.block_ops(b).len() - 1;
                    body.insert(id, b, Some(at));
                    body[id].results[0]
                }
                None => *a,
            };
            to.push(next);
        }
        body.erase(ret);
        if let Some((c, _)) = extra {
            body.erase(c);
        }
        body.erase(call);
        jump(body, b, entry, to);
    }
    // every other return: its value combined with the accumulator
    if let Some((k, a, t)) = acc {
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        for b in blocks {
            let Some(&ret) = body.block_ops(b).last() else { continue };
            if !body[ret].is::<llvm::ReturnOp>() {
                continue;
            }
            let [v] = body[ret].operands()[..] else { continue };
            let id = body.create_op_for(b, k.make(a, v, t.clone()));
            let at = body.block_ops(b).len() - 1;
            body.insert(id, b, Some(at));
            let r = body[id].results[0];
            body.set_operand(ret, 0, r);
        }
    }
}

/// Whether `op` calls the function `name` directly with as many arguments as it takes.
fn self_call(body: &Body<'_>, op: OpId, name: &str, params: usize) -> bool {
    let Some(c) = body[op].typed::<llvm::CallOp>() else { return false };
    c.op_bundle_operands.is_empty()
        && c.var_callee_type.is_none()
        && c.callee_operands.len() == params
        && c.callee.as_ref().and_then(|a| crate::Attrs::as_symbol(a).ok()).is_some_and(|s| s == name)
}

fn variadic(body: &Body<'_>, f: OpId) -> bool {
    matches!(body[f].get("function_type"), Some(Attribute::Type(t)) if matches!(mlirformat::llvm_types::LlvmType::try_from(&t), Ok(mlirformat::llvm_types::LlvmType::Func { vararg: true, .. })))
}

/// `llvm.br` from `from` (at its end) to `to` with `args`.
fn jump(body: &mut Body<'_>, from: BlockId, to: BlockId, args: Vec<ValueId>) {
    let dest_operands_ty = args.iter().map(|&a| body[a].ty.clone()).collect();
    let id = body.create_op_for(from, Box::new(llvm::BrOp { dest: to, dest_operands: args, dest_operands_ty, ..Default::default() }));
    body.insert(id, from, None);
}

/// A block that only returns its argument: each jump to it a return of what it passes
/// (`SimplifyCFG`'s `FoldReturnIntoUncondBranch`), the block dropped once nothing jumps to it.
fn fold_returns(body: &mut Body<'_>, region: RegionId) {
    // a jump to a block that jumps on to a return block is a return once that one is folded
    for _ in 0..8 {
        if !fold_returns_once(body, region) {
            break;
        }
    }
}

/// One round of [`fold_returns`]: whether a jump became a return.
fn fold_returns_once(body: &mut Body<'_>, region: RegionId) -> bool {
    let mut changed = false;
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    for &r in &blocks[1..] {
        let ops = body.block_ops(r);
        let [ret] = ops[..] else { continue };
        let Some(rt) = body[ret].typed::<llvm::ReturnOp>() else { continue };
        let returned: Vec<ValueId> = rt.arg.clone();
        let args: Vec<ValueId> = body[r].args.iter().copied().collect();
        // `return` of the block's arguments, in order, or of nothing / a value from outside
        let which: Vec<Option<usize>> = returned.iter().map(|v| args.iter().position(|a| a == v)).collect();
        for &p in &blocks {
            let Some(&br) = body.block_ops(p).last() else { continue };
            let Some(j) = body[br].typed::<llvm::BrOp>() else { continue };
            if j.dest != r {
                continue;
            }
            let passed: Vec<ValueId> = j.dest_operands.clone();
            let vals: Vec<ValueId> = returned.iter().zip(&which).map(|(&v, w)| w.map_or(v, |k| passed[k])).collect();
            let arg_ty = vals.iter().map(|&v| body[v].ty.clone()).collect();
            body.erase(br);
            let id = body.create_op_for(p, Box::new(llvm::ReturnOp { arg: vals, arg_ty, ..Default::default() }));
            body.insert(id, p, None);
            changed = true;
        }
    }
    // the return blocks nothing jumps to any more: out of the region
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    let targets: alloc::collections::BTreeSet<BlockId> = blocks.iter().filter_map(|&b| body.block_ops(b).last().copied()).flat_map(|t| body[t].successors().iter().copied().collect::<Vec<_>>()).collect();
    let dead: Vec<BlockId> = blocks[1..].iter().copied().filter(|b| !targets.contains(b)).collect();
    for &b in &dead {
        for op in body.block_ops(b).into_iter().rev() {
            body.erase(op);
        }
    }
    let kept: Vec<BlockId> = blocks.into_iter().filter(|b| !dead.contains(b)).collect();
    body[region].blocks = kept.into();
    changed
}
