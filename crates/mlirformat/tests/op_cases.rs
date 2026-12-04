//! P1-10 declaration coverage: each op's cases cover what its declaration allows.
//!
//! From each op's [`OpSpec`] a checklist is made: for a variadic group (operands, results,
//! successors, regions) "empty" and "not empty"; for an optional or unit property "set" and
//! "unset". Each accept case of the op file (`mlir_cases!`, `accept NAME { input: r#".."#, ..}`)
//! is read, and each op of the file's name in it, built as its struct, ticks what it shows; so
//! does each `reject_verify` case (read, not verified: what it shows is what the verifier refuses).
//! Every item has to be ticked; the ones that are not are listed.
//!
//! Not yet listed: enum values and optional groups of the format (neither is in `OpSpec`), and
//! "unset" of a property with a default (its struct reads the default back).

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use common::Fixtures;
use mlirformat::{Ir, Item, MlirOpt, OpSpec, Operation, Role};

/// The `.rs` files of `src/dialects/<d>/` that declare an op
fn op_files() -> Vec<PathBuf> {
    let root = Fixtures::home().join("src/dialects");
    let mut out = Vec::new();
    for d in fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()) {
        for f in fs::read_dir(&d).unwrap().map(|e| e.unwrap().path()) {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            if name.ends_with(".rs") && !name.starts_with('_') && name != "mod.rs" {
                out.push(f);
            }
        }
    }
    out.sort();
    out
}

/// The op name of `#[mlir::op("name", ..)]` in `src`
fn op_name(src: &str) -> Option<&str> {
    let at = src.find("#[mlir::op(\"")? + "#[mlir::op(\"".len();
    src[at..].split('"').next()
}

/// The inputs of the cases of `kind` (`accept`, `reject_verify`) in `src`
fn inputs(src: &str, kind: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = src;
    let kind = format!("{kind} ");
    while let Some(at) = rest.find(&kind) {
        rest = &rest[at + kind.len()..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        let after = rest[name.len()..].trim_start();
        let Some(body) = after.strip_prefix('{') else { continue };
        let Some(input) = body.trim_start().strip_prefix("input:") else { continue };
        let input = input.trim_start();
        let Some(raw) = input.strip_prefix('r') else { continue };
        let hashes = raw.chars().take_while(|c| *c == '#').count();
        let open = &raw[hashes..];
        let Some(text) = open.strip_prefix('"') else { continue };
        let close = format!("\"{}", "#".repeat(hashes));
        let Some(end) = text.find(&close) else { continue };
        out.push((name, text[..end].to_string()));
        rest = &text[end..];
    }
    out
}

/// Checklist items no input mlir-opt 23.1.5 reads and verifies can show: (op, field, what, why)
const UNREACHABLE: &[(&str, &str, &str, &str)] = &[
    ("affine.delinearize_index", "multi_index", "empty", "an empty basis crashes mlir-opt"),
    ("omp.loop_nest", "loop_lower_bounds", "empty", "the verifier: must represent at least one loop"),
    ("omp.loop_nest", "loop_upper_bounds", "empty", "the verifier: must represent at least one loop"),
    ("omp.loop_nest", "loop_steps", "empty", "the verifier: must represent at least one loop"),
    ("async.call", "result", "empty", "the verifier: an async.func has one result at least"),
    ("memref.distinct_objects", "results", "empty", "the verifier: one operand at least, a result each"),
    ("shard.grid_shape", "result", "empty", "a result for each axis, of a grid of rank 1 at least"),
    ("shard.process_multi_index", "result", "empty", "a result for each axis, of a grid of rank 1 at least"),
    ("shard.shard_shape", "result", "empty", "without results printing the op crashes mlir-opt"),
    ("affine.dma_wait", "operand", "empty", "mlir-opt crashes verifying it"),
    ("gpu.binary", "offloadingHandler", "unset", "mlir-opt crashes verifying it"),
    ("gpu.create_dn_tensor", "dims", "empty", "mlir-opt takes it and prints garbage (reads past its segments), which it cannot read back"),
    ("nvvm.mma.block_scale", "operandA", "empty", "mlir-opt crashes verifying it"),
    ("nvvm.mma.block_scale", "operandB", "empty", "mlir-opt crashes verifying it"),
    ("nvvm.mma.block_scale", "operandC", "empty", "mlir-opt crashes verifying it"),
    ("nvvm.mma.sp.block_scale", "operandA", "empty", "mlir-opt crashes verifying it"),
    ("nvvm.mma.sp.block_scale", "operandB", "empty", "mlir-opt crashes verifying it"),
    ("nvvm.mma.sp.block_scale", "operandC", "empty", "mlir-opt crashes verifying it"),
    ("nvvm.mma.sp.sync", "multiplicandAPtxType", "unset", "the custom form always infers it, and without it mlir-opt crashes verifying the generic form"),
    ("nvvm.mma.sync", "multiplicandAPtxType", "unset", "the custom form always infers it, and without it mlir-opt crashes verifying the generic form"),
    ("sparse_tensor.coiterate", "iterSpaces", "empty", "mlir-opt takes it and prints garbage (reads past its segments), which it cannot read back"),
    ("sparse_tensor.crd_translate", "out_crds", "empty", "the verifier: a coordinate for each dimension or level, and an encoding of rank 0 crashes mlir-opt"),
    ("tosa.reshape_block_scaled", "output", "empty", "the verifier: one input at least, a result each"),
    ("tosa.row_gather_block_scaled", "output", "empty", "the verifier: one value at least, a result each"),
    ("transform.alternatives", "scope", "empty", "the verifier: without a scope its entry block takes an argument nothing passes"),
    ("vector.to_elements", "elements", "empty", "a vector type has one element at least (`vector<0xf32>` is no type)"),
];

/// The checklist of an op: (field, what)
fn checklist(spec: &OpSpec) -> BTreeSet<(String, &'static str)> {
    let mut items = BTreeSet::new();
    for f in spec.fields {
        match f.role {
            Role::Operand { .. } | Role::Region | Role::Successor | Role::Type { result: Some(_), .. } if f.variadic => {
                items.insert((f.name.to_string(), "empty"));
                items.insert((f.name.to_string(), "not empty"));
            }
            Role::Prop { optional, unit, default, .. } if optional && default.is_none() || unit => {
                items.insert((f.name.to_string(), "set"));
                items.insert((f.name.to_string(), "unset"));
            }
            _ => {}
        }
    }
    items.retain(|(f, w)| !UNREACHABLE.iter().any(|(op, uf, uw, _)| *op == spec.name && uf == f && uw == w));
    items
}

/// What `op` (of `spec`) shows of the checklist
fn ticks(opt: &MlirOpt, spec: &OpSpec, op: &Operation<'_>, out: &mut BTreeSet<(String, &'static str)>) {
    let Ok(typed) = opt.build(op.clone()) else { return };
    let parts = typed.parts();
    let (mut operand, mut region, mut successor) = (0, 0, 0);
    let len = |n: usize| if n == 0 { "empty" } else { "not empty" };
    for f in spec.fields {
        match f.role {
            Role::Operand { .. } => {
                if f.variadic {
                    out.insert((f.name.to_string(), len(parts.operands.get(operand).map_or(0, |g| g.len()))));
                }
                operand += 1;
            }
            Role::Region => {
                if f.variadic {
                    out.insert((f.name.to_string(), len(parts.regions.get(region).map_or(0, |g| g.len()))));
                }
                region += 1;
            }
            Role::Successor => {
                if f.variadic {
                    out.insert((f.name.to_string(), len(parts.successors.get(successor).map_or(0, |g| g.len()))));
                }
                successor += 1;
            }
            Role::Type { result: Some(i), .. } if f.variadic => {
                out.insert((f.name.to_string(), len(parts.results.get(i).map_or(0, |g| g.len()))));
            }
            Role::Prop { unit, .. } => {
                let set = match typed.attr(f.name) {
                    None => false,
                    Some(a) if unit => a != mlircontext::Attribute::Bool(false),
                    Some(_) => true,
                };
                out.insert((f.name.to_string(), if set { "set" } else { "unset" }));
            }
            _ => {}
        }
    }
}

fn walk<'x, 'a>(ir: &'x Ir<'a>, ops: &'x [Operation<'a>], f: &mut impl FnMut(&'x Operation<'a>)) {
    for op in ops {
        f(op);
        op.regions.iter().flat_map(|r| ir.blocks(*r)).for_each(|b| walk(ir, &ir.node(*b).ops, f));
    }
}

/// The checklist items of the op file `path` its accept cases miss
fn misses(opt: &MlirOpt, path: &Path) -> Option<(String, Vec<String>)> {
    let src = fs::read_to_string(path).unwrap();
    let name = op_name(&src)?;
    let spec = opt.spec(name)?;
    let want = checklist(spec);
    let mut got = BTreeSet::new();
    let mut unread = Vec::new();
    // a `reject_verify` case reads (and does not verify): what it shows the verifier refuses
    for (case, input) in inputs(&src, "accept").into_iter().chain(inputs(&src, "reject_verify")) {
        match opt.parse(&input, &moremath::ThreadSingle) {
            Ok(m) => {
                let tops: Vec<Operation<'_>> = m.items.iter().filter_map(|i| if let Item::Op(o) = i { Some(o.clone()) } else { None }).collect();
                walk(&m.ir, &tops, &mut |op| {
                    if op.name == name {
                        ticks(opt, spec, op, &mut got);
                    }
                });
            }
            Err(_) => unread.push(format!("case `{case}` does not read")),
        }
    }
    let mut missed: Vec<String> = want.difference(&got).map(|(f, w)| format!("{f}: {w}")).collect();
    missed.extend(unread);
    Some((name.to_string(), missed))
}

#[test]
fn each_op_covers_its_declaration() {
    let opt = MlirOpt::upstream();
    let mut missed: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut ops = 0;
    for path in op_files() {
        if let Some((name, m)) = misses(&opt, &path) {
            ops += 1;
            if !m.is_empty() {
                missed.insert(name, m);
            }
        }
    }
    let items: usize = missed.values().map(Vec::len).sum();
    for (op, m) in &missed {
        eprintln!("{op}: {}", m.join(", "));
    }
    eprintln!("{ops} ops, {} with misses, {items} items missed", missed.len());
    assert_eq!(items, 0, "checklist items no accept case hits");
}
