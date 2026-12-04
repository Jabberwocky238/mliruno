//! What runs on the legalized module before instruction selection at `O1` and up, as LLVM's
//! `MachineLICM` and `CodeGenPrepare` do: the address arithmetic the legalizer spells out (a
//! `getelementptr`'s products and sums) and other pure computations hoisted out of the loops
//! of a function's control flow graph. MLIR's `loop-invariant-code-motion` sees only loops
//! that are ops with regions (`scf.for`), never the branches of an `llvm.func`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlirformat::Error;

use crate::{BlockId, Body, Def, OpId, ValueId};

/// Hoists the loop-invariant pure ops of every function in `root` into their loops' preheaders,
/// then removes what the legalizer computed twice (`cse`).
pub fn prepare<X: moremath::Executor + Sync>(body: &mut Body<'_>, root: OpId, x: &X) -> Result<(), Error> {
    let mut fs = Vec::new();
    functions(body, root, &mut fs);
    // a 64-bit `size_t`: a data layout without 32-bit pointers
    let wide = matches!(body[root].get("llvm.data_layout"), Some(mlirformat::Attribute::Str { lit, .. }) if !lit.is_empty() && !lit.contains("p:32"));
    for &f in &fs {
        super::tre::eliminate(body, f);
        divide_by_constants(body, f);
        super::simplify::run(body, f);
        if wide {
            super::simplify::strlen_loops(body, f);
        }
        super::simplify::rotate_loops(body, f);
        super::simplify::merge_blocks(body, f);
        split_conditions(body, f);
        Licm::run(body, f);
        place_blocks(body, f);
    }
    let mut pm = crate::PassManager::on("builtin.module");
    pm.add_pass::<crate::Cse>("")?;
    pm.set_verify_each(false);
    pm.run(body, root, x)?;
    for f in fs {
        super::simplify::sink_compares(body, f);
        localize_constants(body, f);
        sink_addresses(body, f);
        pair_loads(body, f);
    }
    Ok(())
}

/// The constants and global addresses a loop nest reads, made anew in its preheader: the copy
/// lives through the nest alone, short enough to keep in a register there, where the one the
/// CSE left at the function's entry (live through all of it) is spilled or made at each read.
/// A live range split at the loop (LLVM's `SplitKit` keeps such values in registers so).
fn localize_constants(body: &mut Body<'_>, f: OpId) {
    use mlirformat::llvm;
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    if blocks.len() < 2 {
        return;
    }
    let Cfg { succs, preds, loops } = Cfg::of(body, &blocks);
    // the outermost loops
    let top: Vec<(&usize, &BTreeSet<usize>)> = loops.iter().filter(|(h, s)| !loops.iter().any(|(g, t)| g != *h && t.len() > s.len() && t.is_superset(s))).collect();
    let cheap = |body: &Body<'_>, d: OpId| body[d].is::<llvm::ConstantOp>() || body[d].is::<llvm::AddressOfOp>() || body[d].is::<llvm::ZeroOp>();
    let mut originals = BTreeSet::new();
    for (&h, set) in top {
        let outside: Vec<usize> = preds[h].iter().copied().filter(|p| !set.contains(p)).collect();
        let [pre] = outside[..] else { continue };
        // a preheader: the one block entering the nest, or a new one on its edge into it
        let pre = if succs[pre].len() == 1 { blocks[pre] } else { split_edge(body, region, blocks[pre], blocks[h]) };
        let inside: BTreeSet<BlockId> = set.iter().map(|&i| blocks[i]).collect();
        let mut copies: BTreeMap<ValueId, ValueId> = BTreeMap::new();
        for &i in set {
            for op in body.block_ops(blocks[i]) {
                let n = body[op].operands().len();
                for k in 0..n {
                    let v = body[op].operands()[k];
                    let Some(d) = body.def_op(v) else { continue };
                    if !cheap(body, d) || body[d].parent.is_none_or(|b| inside.contains(&b)) {
                        continue;
                    }
                    let c = match copies.get(&v) {
                        Some(&c) => c,
                        None => {
                            let c = body.clone_op(d, &mut crate::Mapping::default());
                            let at = body.block_ops(pre).len() - 1;
                            body.insert(c, pre, Some(at));
                            let cr = body[c].results[0];
                            copies.insert(v, cr);
                            originals.insert(d);
                            cr
                        }
                    };
                    body.set_operand(op, k, c);
                }
            }
        }
    }
    for d in originals {
        if body[d].results.iter().all(|&r| body[r].uses.is_empty()) {
            body.erase(d);
        }
    }
}

/// A new block on the edge `from -> to` (right before `to` in the layout): it takes the
/// values the edge passes and jumps on to `to` with them.
fn split_edge(body: &mut Body<'_>, region: crate::RegionId, from: BlockId, to: BlockId) -> BlockId {
    let types: Vec<_> = body[to].args.iter().map(|&a| (body[a].ty.clone(), None)).collect();
    let n = body.add_block_with(region, types);
    let mut order: Vec<BlockId> = body[region].blocks.iter().copied().filter(|&k| k != n).collect();
    let at = order.iter().position(|&k| k == to).unwrap_or(order.len());
    order.insert(at, n);
    body[region].blocks = order.into();
    let args: Vec<ValueId> = body[n].args.iter().copied().collect();
    let dest_operands_ty = args.iter().map(|&a| body[a].ty.clone()).collect();
    let br = body.create_op_for(n, alloc::boxed::Box::new(mlirformat::llvm::BrOp { dest: to, dest_operands: args, dest_operands_ty, ..Default::default() }));
    body.insert(br, n, None);
    if let Some(t) = body.block_ops(from).last().copied() {
        for k in 0..body[t].successors().len() {
            if body[t].successors()[k] == to {
                body.set_successor(t, k, n);
            }
        }
    }
    n
}

/// A load's base and constant byte offset (`getelementptr i8, base, k` or the base itself).
fn base_offset(body: &Body<'_>, addr: ValueId) -> (ValueId, i64) {
    use mlirformat::llvm;
    if let Some(g) = body.def_op(addr).and_then(|d| body[d].typed::<llvm::GEPOp>())
        && g.dynamic_indices.is_empty()
        && matches!(g.elem_type, mlirformat::Attribute::Type(mlirformat::Type::Integer { width: 8, .. }))
        && let mlirformat::Attribute::DenseArray { values, .. } = &g.raw_constant_indices
        && let [k] = &values[..]
        && let Ok(k) = k.parse::<i64>()
    {
        return (g.base, k);
    }
    (addr, 0)
}

/// A plain (not volatile, not atomic) load of a 32- or 64-bit integer or a pointer: its address
/// and size.
fn plain_load(body: &Body<'_>, op: OpId) -> Option<(ValueId, i64)> {
    let l = body[op].typed::<mlirformat::llvm::LoadOp>()?;
    if l.volatile_ || l.ordering.is_some_and(|o| o as i64 != 0) {
        return None;
    }
    let size = match &l.res {
        mlirformat::Type::Integer { width: 64, .. } => 8,
        mlirformat::Type::Integer { width: 32, .. } => 4,
        t if *t == mlirformat::llvm_types::LlvmType::ptr() => 8,
        _ => return None,
    };
    Some((l.addr, size))
}

/// A load of the word next to an earlier load's off the same base, nothing that writes memory
/// between them: moved (with its address) right after it, for the emitter to make the two one
/// `ldp`.
fn pair_loads(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    for &b in &blocks {
        let mut j = 0;
        while j < body.block_ops(b).len() {
            let ops = body.block_ops(b);
            let l2 = ops[j];
            j += 1;
            let Some((a2, size)) = plain_load(body, l2) else { continue };
            let (base, off) = base_offset(body, a2);
            let mut found = None;
            for k in (j.saturating_sub(9)..j - 1).rev() {
                let o = ops[k];
                if let Some((a1, s1)) = plain_load(body, o) {
                    let (b1, o1) = base_offset(body, a1);
                    if s1 == size && b1 == base && (o1 - off).abs() == size {
                        found = Some(k);
                        break;
                    }
                    continue;
                }
                if !Licm::pure(body, o) {
                    break;
                }
            }
            let Some(k) = found.filter(|&k| k + 2 < j) else { continue };
            // the address with it when it is between the two (and the load's alone)
            let g = body.def_op(a2).filter(|&g| ops[k + 1..j - 1].contains(&g));
            if g.is_some() && body[a2].uses.len() != 1 {
                continue;
            }
            let mut at = k + 1;
            for op in g.into_iter().chain([l2]) {
                body.detach(op);
                body.insert(op, b, Some(at));
                at += 1;
            }
        }
    }
}

/// An address several loads and stores take: a copy of it right before each but one (the first
/// in its own block, else the first), for the instruction selector to fold into each one's
/// addressing mode instead of holding the sum in a register (LLVM's `CodeGenPrepare` sinks
/// addresses to their users so). After the CSE, which would merge the copies back.
fn sink_addresses(body: &mut Body<'_>, f: OpId) {
    use mlirformat::llvm;
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    for &b in &blocks {
        for g in body.block_ops(b) {
            let Some(gep) = body[g].typed::<llvm::GEPOp>() else { continue };
            if gep.dynamic_indices.len() > 1 {
                continue;
            }
            let r = body[g].results[0];
            // the uses as the address of a load (operand 0) or a store (operand 1)
            let mut users: Vec<crate::Use> = body[r]
                .uses
                .iter()
                .filter(|u| (body[u.op].is::<llvm::LoadOp>() && u.index == 0) || (body[u.op].is::<llvm::StoreOp>() && u.index == 1))
                .copied()
                .collect();
            if body[r].uses.len() < 2 || users.is_empty() {
                continue;
            }
            // the one left the original: a use in its block, when only memory ops use it
            if body[r].uses.len() == users.len() {
                let keep = users.iter().position(|u| body[u.op].parent == Some(b)).unwrap_or(0);
                users.remove(keep);
            }
            for u in users {
                let Some(ub) = body[u.op].parent else { continue };
                let Some(at) = body.block_ops(ub).iter().position(|&o| o == u.op) else { continue };
                let c = body.clone_op(g, &mut crate::Mapping::default());
                body.insert(c, ub, Some(at));
                // a scaled index with it, for the addressing mode's shift
                if let Some(&i) = body[c].operands().get(1)
                    && let Some(sh) = body.def_op(i).filter(|&d| {
                        let k = body[d].operands().get(1).and_then(|&k| int_constant(body, k));
                        (body[d].is::<llvm::ShlOp>() && k.is_some_and(|k| k <= 4)) || (body[d].is::<llvm::MulOp>() && k.is_some_and(|k| matches!(k, 2 | 4 | 8 | 16)))
                    })
                {
                    let ci = body.clone_op(sh, &mut crate::Mapping::default());
                    body.insert(ci, ub, Some(at));
                    let cir = body[ci].results[0];
                    body.set_operand(c, 1, cir);
                }
                let cr = body[c].results[0];
                body.set_operand(u.op, u.index as usize, cr);
            }
        }
    }
}

/// The bits of the integer constant `v` (an `llvm.mlir.constant`'s), as the attribute writes them.
pub(super) fn int_constant(body: &Body<'_>, v: ValueId) -> Option<u64> {
    let d = body.def_op(v)?;
    match &body[d].typed::<mlirformat::llvm::ConstantOp>()?.value {
        mlirformat::Attribute::Bool(b) => Some(u64::from(*b)),
        mlirformat::Attribute::Int { lit, .. } => {
            let (neg, t) = match lit.strip_prefix('-') {
                Some(t) => (true, t),
                None => (false, &**lit),
            };
            let m = match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                Some(h) => u64::from_str_radix(h, 16).ok()?,
                None => t.parse::<u64>().ok()?,
            };
            Some(if neg { m.wrapping_neg() } else { m })
        }
        _ => None,
    }
}

fn functions(body: &Body<'_>, op: OpId, out: &mut Vec<OpId>) {
    if body[op].name() == "llvm.func" {
        if body[op].regions().first().is_some_and(|&r| !body[r].blocks.is_empty()) {
            out.push(op);
        }
        return;
    }
    for r in body[op].regions().iter() {
        for &b in body[*r].blocks.iter() {
            for o in body.block_ops(b) {
                functions(body, o, out);
            }
        }
    }
}

/// The multiplier and shift that divide every `n`-bit unsigned `x` by `d` (Granlund and
/// Montgomery, as `DAGCombiner::BuildUDIV` takes them): `x / d == (x * m) >> p` for the
/// smallest `p` that works. An `m` of 33 bits is taken as `m - 2^32` with LLVM's fix-up.
fn magic_unsigned(d: u64, n: u32) -> Option<(u64, u32)> {
    for p in n..n + 32 {
        let two = 1u128 << p;
        let m = two.div_ceil(u128::from(d));
        if m >= 1 << 33 {
            return None;
        }
        if m * u128::from(d) - two <= 1u128 << (p - n) {
            if m >= 1 << 32 && n == 32 && p < 33 {
                return None;
            }
            return Some((m as u64, p));
        }
    }
    None
}

/// Unsigned division and remainder of an integer up to 32 bits by a constant as a product and
/// shift in 64 bits (`DAGCombiner::BuildUDIV`): `udiv` takes tens of cycles, the product a few.
fn divide_by_constants<'a>(body: &mut Body<'a>, f: OpId) {
    use alloc::boxed::Box;
    use mlirformat::{llvm, Attribute, Type};
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    for b in blocks {
        for op in body.block_ops(b) {
            let name = body[op].name();
            let rem = match &*name {
                "llvm.udiv" => false,
                "llvm.urem" => true,
                _ => continue,
            };
            let (x, y) = (body[op].operands()[0], body[op].operands()[1]);
            let n = match body[x].ty {
                Type::Integer { width, .. } if (2..=32).contains(&width) => width,
                _ => continue,
            };
            let Some(d) = int_constant(body, y) else { continue };
            let d = d & ((1u64 << n) - 1);
            if d < 2 || d.is_power_of_two() {
                continue;
            }
            let Some((m, p)) = magic_unsigned(d, n) else { continue };
            let Some(at) = body.block_ops(b).iter().position(|&o| o == op) else { continue };
            let (ty, i64t) = (body[x].ty.clone(), Type::int(64));
            let mut k = at;
            let mut put = |body: &mut Body<'a>, o: Box<dyn mlirformat::Op<'a> + 'a>| {
                let id = body.create_op(o);
                body.insert(id, b, Some(k));
                k += 1;
                body[id].results[0]
            };
            let xz = put(body, Box::new(llvm::ZExtOp { arg: x, arg_ty: ty.clone(), res: i64t.clone(), ..Default::default() }));
            let mut cst = |body: &mut Body<'a>, v: u64| put(body, Box::new(llvm::ConstantOp { value: Attribute::integer(i128::from(v), i64t.clone()), res: i64t.clone(), ..Default::default() }));
            // the plain product fits 64 bits when `m` or `x` leaves room; else (`x` of 32 bits)
            // LLVM's fix-up on the low 32 bits of `m`
            let q64 = if m < 1 << 32 || n < 32 {
                // (x * m) >> p
                let mc = cst(body, m);
                let pc = cst(body, u64::from(p));
                // the constant first: `umull` takes a known-small 64-bit operand there
                let prod = put(body, Box::new(llvm::MulOp { lhs: mc, rhs: xz, res: i64t.clone(), ..Default::default() }));
                put(body, Box::new(llvm::LShrOp { lhs: prod, rhs: pc, res: i64t.clone(), ..Default::default() }))
            } else {
                // t = (x * (m - 2^32)) >> 32; (t + ((x - t) >> 1)) >> (p - 33)
                let mc = cst(body, m - (1 << 32));
                let c32 = cst(body, 32);
                let c1 = cst(body, 1);
                let cp = cst(body, u64::from(p - 33));
                let prod = put(body, Box::new(llvm::MulOp { lhs: xz, rhs: mc, res: i64t.clone(), ..Default::default() }));
                let t = put(body, Box::new(llvm::LShrOp { lhs: prod, rhs: c32, res: i64t.clone(), ..Default::default() }));
                let dx = put(body, Box::new(llvm::SubOp { lhs: xz, rhs: t, res: i64t.clone(), ..Default::default() }));
                let half = put(body, Box::new(llvm::LShrOp { lhs: dx, rhs: c1, res: i64t.clone(), ..Default::default() }));
                let sum = put(body, Box::new(llvm::AddOp { lhs: half, rhs: t, res: i64t.clone(), ..Default::default() }));
                put(body, Box::new(llvm::LShrOp { lhs: sum, rhs: cp, res: i64t.clone(), ..Default::default() }))
            };
            let mut q = put(body, Box::new(llvm::TruncOp { arg: q64, arg_ty: i64t.clone(), res: ty.clone(), ..Default::default() }));
            if rem {
                let qd = put(body, Box::new(llvm::MulOp { lhs: q, rhs: y, res: ty.clone(), ..Default::default() }));
                q = put(body, Box::new(llvm::SubOp { lhs: x, rhs: qd, res: ty.clone(), ..Default::default() }));
            }
            let r = body[op].results[0];
            body.replace_all_uses(r, q);
            body.erase(op);
        }
    }
}

/// The blocks in chains (a little of `MachineBlockPlacement`): a block that ends in a jump to a
/// block not yet placed, or a conditional branch whose false successor is not, has it next, to
/// fall into; the rest keep their order.
fn place_blocks(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    let at: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let cfg = Cfg::of(body, &blocks);
    let mut placed: BTreeSet<BlockId> = BTreeSet::new();
    let mut order = Vec::with_capacity(blocks.len());
    for &b in &blocks {
        let mut cur = b;
        while placed.insert(cur) {
            order.push(cur);
            let Some(t) = body.block_ops(cur).last().copied() else { break };
            // a jump's target; of a conditional branch's successors the one that stays in the
            // innermost loop around it when the other leaves it, else the false one (its
            // fallthrough), and the other when that one is placed already
            let next = match &*body[t].name() {
                "llvm.br" => body[t].successors().first().copied(),
                "llvm.cond_br" => {
                    let s = body[t].successors();
                    let (tr, fa) = (s[0], s[1]);
                    let inside = |x: BlockId| cfg.innermost(at[&cur]).is_some_and(|l| at.get(&x).is_some_and(|i| l.contains(i)));
                    let first = if inside(tr) && !inside(fa) { tr } else { fa };
                    let other = if first == tr { fa } else { tr };
                    Some(if placed.contains(&first) { other } else { first })
                }
                _ => None,
            };
            match next {
                Some(x) if !placed.contains(&x) => cur = x,
                _ => break,
            }
        }
    }
    body[region].blocks = order.into();
}

/// A branch on `a && b` (`select a, b, false` or `and`) as a branch on `a` to a new block that
/// branches on `b`, and on `a || b` likewise (`CodeGenPrepare::splitBranchCondition`): two
/// compare-and-branches rather than the two conditions materialized and combined. The branch
/// keeps its operands; the new block takes the arguments of the edge it now gets and passes
/// them on.
fn split_conditions(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let mut work: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    while let Some(b) = work.pop() {
        let Some(br) = body.block_ops(b).last().copied() else { continue };
        if body[br].name() != "llvm.cond_br" {
            continue;
        }
        let c = body[br].operands()[0];
        let Some(s) = body.def_op(c) else { continue };
        if body[c].uses.single().is_none_or(|u| u.op != br) {
            continue;
        }
        let is = |body: &Body<'_>, v: ValueId, bit: u64| {
            int_constant(body, v).map(|c| c & 1) == Some(bit)
        };
        let ops: Vec<ValueId> = body[s].operands().iter().copied().collect();
        // (a, b, whether it is an `and`)
        let (a, x, and) = match (&*body[s].name(), &ops[..]) {
            ("llvm.select", &[a, x, z]) if is(body, z, 0) => (a, x, true),
            ("llvm.select", &[a, o, x]) if is(body, o, 1) => (a, x, false),
            ("llvm.and", &[a, x]) => (a, x, true),
            ("llvm.or", &[a, x]) => (a, x, false),
            _ => continue,
        };
        let sizes = crate::targets::operand_segments(body, br).unwrap_or_else(|| alloc::vec![1, 0, 0]);
        let (nt, nf) = (sizes.get(1).copied().unwrap_or(0), sizes.get(2).copied().unwrap_or(0));
        let all: Vec<ValueId> = body[br].operands().iter().copied().collect();
        // the edge that now goes to the new block: the true one of an `and`, the false of an `or`
        let (edge, range) = if and { (0, 1..1 + nt) } else { (1, 1 + nt..1 + nt + nf) };
        let types: Vec<_> = all[range.clone()].iter().map(|&v| (body[v].ty.clone(), None)).collect();
        let n = body.add_block_with(region, types);
        // after `b` in the layout, for the branch to fall into
        let mut order: Vec<BlockId> = body[region].blocks.iter().copied().filter(|&k| k != n).collect();
        let at = order.iter().position(|&k| k == b).map_or(order.len(), |i| i + 1);
        order.insert(at, n);
        body[region].blocks = order.into();
        let inner = body.clone_op(br, &mut crate::Mapping::default());
        body.insert(inner, n, None);
        body.set_operand(inner, 0, x);
        let args: Vec<ValueId> = body[n].args.iter().copied().collect();
        for (k, v) in range.zip(args) {
            body.set_operand(inner, k, v);
        }
        body.set_operand(br, 0, a);
        body.set_successor(br, edge, n);
        if body[c].uses.is_empty() {
            body.erase(s);
        }
        // the second compare, read by the new branch alone, next to it
        if let Some(d) = body.def_op(x)
            && body[d].name() == "llvm.icmp"
            && body[d].parent == Some(b)
            && body[x].uses.single().is_some_and(|u| u.op == inner)
        {
            body.detach(d);
            body.insert(d, n, Some(0));
        }
        work.push(n);
        work.push(b);
    }
}

/// Loop-invariant code motion over a function's natural loops, innermost first.
/// A function's blocks (by their index in a list) as a graph: the successors and predecessors
/// of each, and its natural loops (a back edge `b -> h` where `h` dominates `b`), one per header,
/// each the set of its blocks.
pub(super) struct Cfg {
    pub(super) succs: Vec<Vec<usize>>,
    pub(super) preds: Vec<Vec<usize>>,
    pub(super) loops: BTreeMap<usize, BTreeSet<usize>>,
}

impl Cfg {
    pub(super) fn of(body: &Body<'_>, blocks: &[BlockId]) -> Cfg {
        let at: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let n = blocks.len();
        let mut succs: Vec<Vec<usize>> = alloc::vec![Vec::new(); n];
        let mut preds: Vec<Vec<usize>> = alloc::vec![Vec::new(); n];
        for (i, &b) in blocks.iter().enumerate() {
            if let Some(t) = body.block_ops(b).last().copied() {
                for s in body[t].successors().iter() {
                    if let Some(&j) = at.get(s) {
                        succs[i].push(j);
                        preds[j].push(i);
                    }
                }
            }
        }
        let dom = Licm::dominators(&succs, &preds);
        let dominates = |a: usize, mut b: usize| loop {
            if a == b {
                return true;
            }
            match dom[b] {
                Some(p) if p != b => b = p,
                _ => return false,
            }
        };
        let mut loops: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for b in 0..n {
            for &h in &succs[b] {
                if dom[b].is_some() && dominates(h, b) {
                    let set = loops.entry(h).or_insert_with(|| BTreeSet::from([h]));
                    let mut work = alloc::vec![b];
                    while let Some(x) = work.pop() {
                        if set.insert(x) {
                            work.extend(preds[x].iter().copied());
                        }
                    }
                }
            }
        }
        Cfg { succs, preds, loops }
    }

    /// The blocks of the innermost loop around block `b`, if any.
    fn innermost(&self, b: usize) -> Option<&BTreeSet<usize>> {
        self.loops.values().filter(|s| s.contains(&b)).min_by_key(|s| s.len())
    }
}

pub(super) struct Licm;

impl Licm {
    /// The ops that compute a value from their operands alone, never trap and touch no memory.
    pub(super) fn pure(body: &Body<'_>, op: OpId) -> bool {
        let d = &body[op];
        if d.results.len() != 1 || !d.regions().is_empty() || !d.successors().is_empty() {
            return false;
        }
        match &*d.name() {
            "llvm.add" | "llvm.sub" | "llvm.mul" | "llvm.and" | "llvm.or" | "llvm.xor" | "llvm.shl" | "llvm.lshr" | "llvm.ashr" => true,
            "llvm.getelementptr" | "llvm.mlir.constant" | "llvm.mlir.addressof" | "llvm.mlir.zero" | "llvm.icmp" | "llvm.select" => true,
            "llvm.zext" | "llvm.sext" | "llvm.trunc" | "llvm.ptrtoint" | "llvm.inttoptr" | "llvm.bitcast" => true,
            "llvm.fadd" | "llvm.fsub" | "llvm.fmul" | "llvm.fdiv" | "llvm.fneg" | "llvm.fcmp" | "llvm.fpext" | "llvm.fptrunc" | "llvm.sitofp" | "llvm.uitofp" => true,
            _ => false,
        }
    }

    fn run(body: &mut Body<'_>, f: OpId) {
        let region = body[f].regions()[0];
        if body[region].blocks.len() < 2 {
            return;
        }
        Self::preheaders(body, region);
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let Cfg { succs, preds, loops } = Cfg::of(body, &blocks);
        let mut order: Vec<(usize, BTreeSet<usize>)> = loops.into_iter().collect();
        order.sort_by_key(|(_, s)| s.len());
        for (h, set) in order {
            // the preheader: the one block outside the loop that enters it, by an `llvm.br` to it alone
            let outside: Vec<usize> = preds[h].iter().copied().filter(|p| !set.contains(p)).collect();
            let [pre] = outside[..] else { continue };
            if succs[pre].len() != 1 {
                continue;
            }
            let pre_block = blocks[pre];
            let Some(term) = body.block_ops(pre_block).last().copied() else { continue };
            if !body[term].is::<mlirformat::llvm::BrOp>() {
                continue;
            }
            let inside: BTreeSet<BlockId> = set.iter().map(|&i| blocks[i]).collect();
            // the loop's blocks in layout order: a value's definition before its uses, mostly
            let mut members: Vec<usize> = set.iter().copied().collect();
            members.sort_unstable();
            // hoist, split the addresses whose base is now outside, hoist their invariant halves
            Self::hoist(body, &members, &blocks, &inside, pre_block);
            for &i in &members {
                for op in body.block_ops(blocks[i]) {
                    Self::split_address(body, op, &inside);
                }
            }
            Self::hoist(body, &members, &blocks, &inside, pre_block);
        }
    }

    /// A preheader for each loop entered by one block that also goes elsewhere (a loop right
    /// after another's latch): a new block on that edge.
    fn preheaders(body: &mut Body<'_>, region: crate::RegionId) {
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let Cfg { succs, preds, loops } = Cfg::of(body, &blocks);
        for (&h, set) in &loops {
            let outside: Vec<usize> = preds[h].iter().copied().filter(|p| !set.contains(p)).collect();
            if let [pre] = outside[..]
                && succs[pre].len() > 1
            {
                split_edge(body, region, blocks[pre], blocks[h]);
            }
        }
    }

    /// The pure ops of the loop's blocks whose operands are all defined outside it, moved to the
    /// end of the preheader `pre` (before its branch), until none is left.
    fn hoist(body: &mut Body<'_>, members: &[usize], blocks: &[BlockId], inside: &BTreeSet<BlockId>, pre: BlockId) {
        loop {
            let mut moved = false;
            for &i in members {
                for op in body.block_ops(blocks[i]) {
                    // an address a constant offset from its base stays: a load or store takes the
                    // offset in its immediate, a register held across the loop would only hold it
                    if !Self::pure(body, op) || (body[op].name() == "llvm.getelementptr" && body[op].operands().len() == 1) {
                        continue;
                    }
                    let invariant = body[op].operands().iter().all(|&v| match body[v].def {
                        Def::Result(o, _) => body[o].parent.is_some_and(|b| !inside.contains(&b)),
                        Def::Arg(b, _) => !inside.contains(&b),
                    });
                    if !invariant {
                        continue;
                    }
                    body.detach(op);
                    let k = body.block_ops(pre).len() - 1;
                    body.insert(op, pre, Some(k));
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }

    /// `getelementptr i8, base, (x + y)` with `base` and `x` the same on every iteration of the
    /// loop of `inside` and `y` not: `getelementptr i8, (getelementptr i8, base, x), y`, the
    /// inner one for the hoisting to take out of the loop (LLVM's `LoopStrengthReduce` and
    /// `SeparateConstOffsetFromGEP` leave its addresses so). The sum, used here alone, goes.
    fn split_address(body: &mut Body<'_>, g: OpId, inside: &BTreeSet<BlockId>) {
        let outside = |body: &Body<'_>, v: ValueId| match body[v].def {
            Def::Result(o, _) => body[o].parent.is_some_and(|b| !inside.contains(&b)),
            Def::Arg(b, _) => !inside.contains(&b),
        };
        let d = &body[g];
        if d.name() != "llvm.getelementptr" || d.operands().len() != 2 {
            return;
        }
        let byte = matches!(d.get("elem_type"), Some(mlirformat::Attribute::Type(mlirformat::Type::Integer { width: 8, .. })));
        let one = matches!(d.get("rawConstantIndices"), Some(mlirformat::Attribute::DenseArray { values, .. }) if values.len() == 1);
        let (base, off) = (d.operands()[0], d.operands()[1]);
        if !byte || !one || !outside(body, base) {
            return;
        }
        let Some(add) = body.def_op(off) else { return };
        if body[add].name() != "llvm.add" || body[off].uses.single().is_none_or(|u| u.op != g) {
            return;
        }
        let (x, y) = (body[add].operands()[0], body[add].operands()[1]);
        let (inv, var) = match (outside(body, x), outside(body, y)) {
            (true, false) => (x, y),
            (false, true) => (y, x),
            _ => return,
        };
        let Some(block) = body[g].parent else { return };
        let Some(at) = body.block_ops(block).iter().position(|&o| o == g) else { return };
        let inner = body.clone_op(g, &mut crate::Mapping::default());
        body.set_operand(inner, 1, inv);
        body.insert(inner, block, Some(at));
        let p = body[inner].results[0];
        body.set_operand(g, 0, p);
        body.set_operand(g, 1, var);
        if body[off].uses.is_empty() {
            body.erase(add);
        }
    }

    /// Each block's immediate dominator (Cooper, Harvey and Kennedy), the entry its own; `None`
    /// for a block the entry does not reach.
    pub(super) fn dominators(succs: &[Vec<usize>], preds: &[Vec<usize>]) -> Vec<Option<usize>> {
        let n = succs.len();
        let mut rpo = Vec::with_capacity(n);
        let mut seen = alloc::vec![false; n];
        // iterative post order from the entry
        let mut stack: Vec<(usize, usize)> = alloc::vec![(0, 0)];
        seen[0] = true;
        while let Some(&mut (b, ref mut k)) = stack.last_mut() {
            if *k < succs[b].len() {
                let s = succs[b][*k];
                *k += 1;
                if !seen[s] {
                    seen[s] = true;
                    stack.push((s, 0));
                }
            } else {
                rpo.push(b);
                stack.pop();
            }
        }
        rpo.reverse();
        let mut num = alloc::vec![usize::MAX; n];
        for (i, &b) in rpo.iter().enumerate() {
            num[b] = i;
        }
        let mut idom: Vec<Option<usize>> = alloc::vec![None; n];
        idom[0] = Some(0);
        let intersect = |idom: &[Option<usize>], mut a: usize, mut b: usize| {
            while a != b {
                while num[a] > num[b] {
                    a = idom[a].unwrap_or(0);
                }
                while num[b] > num[a] {
                    b = idom[b].unwrap_or(0);
                }
            }
            a
        };
        let mut changed = true;
        while changed {
            changed = false;
            for &b in rpo.iter().skip(1) {
                let mut new: Option<usize> = None;
                for &p in &preds[b] {
                    if idom[p].is_some() {
                        new = Some(match new {
                            None => p,
                            Some(x) => intersect(&idom, p, x),
                        });
                    }
                }
                if new.is_some() && idom[b] != new {
                    idom[b] = new;
                    changed = true;
                }
            }
        }
        idom
    }
}
