mod common;

use common::Fixtures;
use mlirpass::{Body, Ctx, Interfaces};
use mlirformat::{Attribute, Item, MlirOpt};

fn is_alias(i: &Item<'_>) -> bool {
    matches!(i, Item::AttrAlias { .. } | Item::TypeAlias { .. })
}

fn trip(ctx: Ctx<'_>, src: &str) -> Result<(String, bool), String> {
    let m = ctx.opt.parse(src).map_err(|e| format!("mlirformat: {e}"))?;
    let aliased = m.items.iter().any(is_alias);
    let body = Body::import(ctx, m, &moremath::ThreadSingle).map_err(|e| format!("import: {e}"))?;
    Ok((body.show_local_scope(ctx.opt, true, |i| !is_alias(i), &moremath::ThreadSingle), aliased))
}

#[test]
fn roundtrip() {
    let (opt, interfaces) = (MlirOpt::upstream(), Interfaces::upstream());
    let ctx = Ctx::new(&opt, &interfaces);
    let (mut chunks, mut failed) = (0usize, Vec::new());
    for run in Fixtures::runs() {
        for kind in ["in", "generic"] {
            let text = Fixtures::read(&run.stem, kind);
            for (i, chunk) in Fixtures::chunks(&text).into_iter().enumerate() {
                if opt.parse(chunk).is_ok_and(|m| m.items.is_empty()) {
                    continue;
                }
                chunks += 1;
                let at = format!("{}.{kind} #{i}", run.stem);
                let verdict = trip(ctx, chunk).and_then(|(once, aliased)| {
                    let (twice, _) = trip(ctx, &once)?;
                    if twice != once {
                        return Err("second trip changed the text".into());
                    }
                    let direct = opt.show(&opt.parse(chunk).unwrap()).to_string();
                    if !aliased && Fixtures::anon(&direct) != Fixtures::anon(&once) {
                        let line = Fixtures::anon(&direct).lines().zip(Fixtures::anon(&once).lines()).find(|(a, b)| a != b).map(|(a, b)| format!("\n  - {a}\n  + {b}")).unwrap_or_default();
                        return Err(format!("IR changed{line}"));
                    }
                    let m = opt.parse(chunk).unwrap();
                    let builtin = m.items.iter().all(|i| match i {
                        Item::AttrAlias { value: Attribute::Builtin { name, .. }, .. } => &**name != "loc",
                        Item::AttrAlias { .. } => true,
                        i => !is_alias(i),
                    });
                    if kind == "generic" && builtin {
                        let body = Body::import(ctx, m, &moremath::ThreadSingle).map_err(|e| format!("import: {e}"))?;
                        let named = match run.args.iter().any(|a| a.trim_start_matches('-') == "mlir-print-local-scope") {
                            true => body.show_local_scope(&opt, true, |i| !is_alias(i), &moremath::ThreadSingle),
                            false => body.show(&opt, true, |i| !is_alias(i), &moremath::ThreadSingle),
                        };
                        if named.trim() != direct.trim() {
                            let line = direct.lines().zip(named.lines()).find(|(a, b)| a != b).map(|(a, b)| format!("\n  - {a}\n  + {b}")).unwrap_or_default();
                            return Err(format!("names differ{line}"));
                        }
                    }
                    Ok(())
                });
                if let Err(e) = verdict {
                    failed.push(format!("{at}: {e}"));
                }
            }
        }
    }
    eprintln!("roundtrip: {chunks} chunks, {} failed", failed.len());
    for f in failed.iter().take(60) {
        eprintln!("  {f}");
    }
    assert!(failed.is_empty());
}
