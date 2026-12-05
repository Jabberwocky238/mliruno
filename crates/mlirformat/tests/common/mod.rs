#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
use mlirformat::{Ir, MlirOpt, Module, Operation, Read, Role};
#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
use mlircontext::{Attribute, FunctionType, NamedAttr, Str, Type};

mod upstream;
pub use upstream::Upstream;

pub struct Fixtures;

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
/// An op as a tree, its values and blocks by the names they are written with: what two parses
/// of the same text agree on
#[derive(Debug, Clone, PartialEq)]
pub struct Tree<'a> {
    pub results: Vec<String>,
    pub name: Str<'a>,
    pub operands: Vec<String>,
    pub successors: Vec<String>,
    pub properties: Option<Attribute<'a>>,
    pub regions: Vec<Vec<Block<'a>>>,
    pub attributes: Vec<NamedAttr<'a>>,
    pub ty: FunctionType<'a>,
    pub loc: Option<Str<'a>>,
}

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
#[derive(Debug, Clone, PartialEq)]
pub struct Block<'a> {
    pub label: Option<String>,
    pub args: Vec<(String, Type<'a>, Option<Str<'a>>)>,
    pub ops: Vec<Tree<'a>>,
}

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
impl<'a> Tree<'a> {
    pub fn of(op: &Operation<'a>, ir: &Ir<'a>) -> Self {
        let names = &ir.names;
        let regions = op.regions.iter().map(|r| {
            ir.blocks(*r).iter().enumerate().map(|(i, b)| {
                let node = ir.node(*b);
                Block {
                    // an entry block's label is a name nothing can branch to, as MLIR's printer
                    // leaves out where it leaves out the block's arguments
                    label: (i > 0 && names.is_labeled(*b)).then(|| names.label_of(*b).to_string()),
                    args: node.args.iter().map(|a| (names.print(a.value), a.ty.clone(), a.loc.clone())).collect(),
                    ops: node.ops.iter().map(|o| Tree::of(o, ir)).collect(),
                }
            }).collect()
        }).collect();
        Tree {
            results: op.results.iter().map(|v| names.print(*v)).collect(),
            name: op.name.clone(),
            operands: op.operands.iter().map(|v| names.print(*v)).collect(),
            successors: op.successors.iter().map(|b| names.label_of(*b).to_string()).collect(),
            properties: op.properties.clone(),
            regions,
            // an attribute dictionary is sorted by name, in MLIR
            attributes: {
                let mut a = op.attributes.clone();
                a.sort_by(|x, y| x.name.cmp(&y.name));
                a
            },
            ty: op.ty.clone(),
            loc: op.loc.clone(),
        }
    }

    fn blocks(&self) -> impl Iterator<Item = &Block<'a>> {
        self.regions.iter().flatten()
    }

    fn blocks_mut(&mut self) -> impl Iterator<Item = &mut Block<'a>> {
        self.regions.iter_mut().flatten()
    }
}

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
/// An op of a parsed chunk, with the IR it points into
#[derive(Clone, Copy)]
pub struct At<'x, 'a> {
    pub op: &'x Operation<'a>,
    pub ir: &'x Ir<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Unknown,
    Generic,
    Matched,
    Reparsed,
    Mismatch(String),
    Broken(String),
}

impl Fixtures {
    /// `tests/fixtures/excluded.txt`: `<generic|upstream>/<file>` → its excluded chunks
    pub fn excluded() -> BTreeMap<String, BTreeSet<usize>> {
        let text = fs::read_to_string(Fixtures::dir().join("excluded.txt")).expect("tests/fixtures/excluded.txt (scripts/accept/excluded.py)");
        let mut out: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for line in text.lines() {
            let mut f = line.split('\t');
            let (file, k) = (f.next().unwrap(), f.next().unwrap().parse().unwrap());
            out.entry(file.into()).or_default().insert(k);
        }
        out
    }

    /// This crate's own fixtures: `custom/` (mlir-opt's custom form) and `rejected/`
    pub fn dir() -> PathBuf {
        Self::home().join("tests/fixtures")
    }

    /// mlirformat's directory, from its own tests or from another crate's of the workspace
    /// (which take this file by its path)
    pub fn home() -> PathBuf {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        if here.join("tests/common/mod.rs").is_file() && here.ends_with("crates/mlirformat") {
            return here.to_path_buf();
        }
        here.ancestors().map(|a| a.join("crates/mlirformat")).find(|d| d.is_dir()).unwrap_or_else(|| here.to_path_buf())
    }

    /// The workspace's upstream corpus (`tests/corpus`): `upstream/` (the test files) and
    /// `generic/` (mlir-opt's generic form of them)
    pub fn corpus() -> PathBuf {
        Self::home().join("../../tests/corpus")
    }

    /// `upstream` and `generic` are the corpus's, the rest this crate's
    pub fn at(sub: &str) -> PathBuf {
        if matches!(sub, "upstream" | "generic") { Self::corpus() } else { Self::dir() }.join(sub)
    }

    pub fn anon(s: &str) -> String {
        let name = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.' | '-' | '#');
        let mut out = String::new();
        let mut it = s.chars().peekable();
        while let Some(c) = it.next() {
            out.push(c);
            if matches!(c, '%' | '^') {
                out.push('_');
                while it.peek().is_some_and(name) {
                    it.next();
                }
            }
            if out.ends_with("#map") {
                while it.peek().is_some_and(char::is_ascii_digit) {
                    it.next();
                }
            }
        }
        out
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    fn walk<'x, 'a>(ir: &'x Ir<'a>, ops: &'x [Operation<'a>], parent: Option<&'x Operation<'a>>, visible: bool, f: &mut impl FnMut(At<'x, 'a>, Option<&'x Operation<'a>>, bool)) {
        for op in ops {
            f(At { op, ir }, parent, visible);
            // the ops in the region of a linalg op or a vector.mask are its, not printed as their own
            let inner = visible && !op.name.starts_with("linalg.") && op.name != "vector.mask";
            op.regions.iter().flat_map(|r| ir.blocks(*r)).for_each(|b| Self::walk(ir, &ir.node(*b).ops, Some(op), inner, f));
        }
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    fn first_diff(a: &Tree<'_>, b: &Tree<'_>) -> String {
        let (x, y) = (format!("{a:#?}"), format!("{b:#?}"));
        let mut field = String::from("?");
        for (p, q) in x.lines().zip(y.lines()) {
            if let Some((name, _)) = p.trim().split_once(": ")
                && !name.is_empty()
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                field = String::from(name);
            }
            if p != q {
                return format!("{field} | 原 {} | 回 {}", p.trim(), q.trim());
            }
        }
        format!("{field} | 行数不同 {} vs {}", x.lines().count(), y.lines().count())
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    fn bare(op: &Operation<'_>) -> bool {
        op.operands.is_empty() && op.results.is_empty() && op.attributes.is_empty() && op.regions.is_empty()
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    fn generic_only(opt: &MlirOpt, ir: &Ir<'_>, op: &Operation<'_>) -> bool {
        let text = opt.print(op, Some(ir), &[], &moremath::ThreadSingle).unwrap();
        let body = if op.results.is_empty() { text.as_str() } else { text.split_once(" = ").map_or(text.as_str(), |(_, b)| b) };
        body.starts_with('"')
    }

    pub fn sample(dir: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "mlir")).collect();
        files.sort();
        files
    }

    pub fn files() -> Vec<PathBuf> {
        Self::sample(&Self::at("generic"))
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    pub fn map<T: Send>(f: impl Fn(&Path, At<'_, '_>, Option<&Operation<'_>>, bool, &str, &[(String, String)]) -> Option<T> + Sync) -> Vec<T> {
        Self::map_in(&MlirOpt::upstream(), &Self::files(), f)
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    /// [`Self::map`] over `files` (of `generic/`), read with `opt`
    pub fn map_in<T: Send>(opt: &MlirOpt, files: &[PathBuf], f: impl Fn(&Path, At<'_, '_>, Option<&Operation<'_>>, bool, &str, &[(String, String)]) -> Option<T> + Sync) -> Vec<T> {
        let next = AtomicUsize::new(0);
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut per_file: Vec<(usize, Vec<T>)> = std::thread::scope(|s| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut done = Vec::new();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(path) = files.get(i) else { break };
                            let src = fs::read_to_string(path).unwrap();
                            let custom = Self::anon(&fs::read_to_string(Self::dir().join("custom").join(path.file_name().unwrap())).unwrap());
                            let mut out = Vec::new();
                            for chunk in src.split("// -----") {
                                let Some(m) = Self::module(opt, path, chunk) else { continue };
                                let aliases = m.aliases();
                                let ops: Vec<_> = m.ops().cloned().collect();
                                Self::walk(&m.ir, &ops, None, true, &mut |at, parent, visible| out.extend(f(path, at, parent, visible, &custom, &aliases)));
                            }
                            done.push((i, out));
                        }
                        done
                    })
                })
                .collect();
            workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
        });
        per_file.sort_by_key(|(i, _)| *i);
        per_file.into_iter().flat_map(|(_, out)| out).collect()
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    /// The chunk read with the upstream dialects; none where it holds an op of none of them,
    /// which reads as an error
    pub fn module<'s>(opt: &MlirOpt, path: &Path, chunk: &'s str) -> Option<Module<'s>> {
        match opt.parse(chunk.trim_start_matches('-'), &moremath::ThreadSingle) {
            Ok(m) => Some(m),
            Err(e) if e.msg.starts_with("unregistered op") => None,
            Err(e) => panic!("{}: {e}", path.display()),
        }
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    pub fn each(mut f: impl FnMut(&Path, At<'_, '_>, bool, &str)) {
        let opt = MlirOpt::upstream();
        for path in Self::files() {
            let src = fs::read_to_string(&path).unwrap();
            let custom = Self::anon(&fs::read_to_string(Self::dir().join("custom").join(path.file_name().unwrap())).unwrap());
            for chunk in src.split("// -----") {
                let Some(m) = Self::module(&opt, &path, chunk) else { continue };
                let ops: Vec<_> = m.ops().cloned().collect();
                Self::walk(&m.ir, &ops, None, true, &mut |at, _, visible| f(&path, at, visible, &custom));
            }
        }
    }

    /// Where chunk `k` of a reference file starts: its `// -----` split, the separator line's own
    /// `\n` left off
    pub fn outputs(text: &str) -> Vec<&str> {
        text.split("// -----").enumerate().map(|(k, s)| if k == 0 { s } else { s.strip_prefix('\n').unwrap_or(s) }).collect()
    }

    /// `tests/fixtures/rejected/<file>.txt`: the chunks `mlir-opt` rejects (to parse or to verify)
    pub fn rejected(file: &str) -> BTreeSet<usize> {
        let path = Self::dir().join("rejected").join(Path::new(file).with_extension("txt"));
        let Ok(text) = fs::read_to_string(path) else { return BTreeSet::new() };
        text.lines().filter_map(|l| l.split('\t').next()?.parse().ok()).collect()
    }

    /// The upstream chunks with an op of dialect `ns` (in their generic form, `"ns.`): read with
    /// every upstream dialect and printed, each is `mlir-opt`'s custom form, byte for byte (P1-5,
    /// dialect by dialect)
    pub fn check_dialect(ns: &str) {
        Self::check_dialect_with(ns, &Self::excluded(), |chunk| {
            let (ssa, aliases) = mlirformat::parse::<Upstream<'_>>(chunk).map_err(|e| format!("parse: {e}"))?;
            mlirformat::print(&ssa, &aliases, false).map_err(|_| "the printer failed".to_string())
        })
    }

    /// [`Self::check_dialect`] with `read` (a chunk read and printed in the custom form) of a
    /// registry of one's own and the chunks it leaves out: the upstream dialects and the test
    /// dialect, say
    pub fn check_dialect_with(ns: &str, excluded: &BTreeMap<String, BTreeSet<usize>>, read: impl Fn(&str) -> Result<String, String>) {
        let needle = format!("\"{ns}.");
        let (mut compared, mut failures) = (0, Vec::new());
        for path in Self::sample(&Self::at("upstream")) {
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            let Ok(generic) = fs::read_to_string(Self::at("generic").join(&file)) else { continue };
            let generic = Self::outputs(&generic);
            let custom = fs::read_to_string(Self::dir().join("custom").join(&file)).unwrap();
            let custom = Self::outputs(&custom);
            let (skip, rejected) = (excluded.get(&format!("upstream/{file}")), Self::rejected(&file));
            let src = fs::read_to_string(&path).unwrap();
            for (k, chunk) in src.split("// -----").enumerate() {
                if !generic.get(k).is_some_and(|g| g.contains(&needle)) || rejected.contains(&k) || skip.is_some_and(|s| s.contains(&k)) {
                    continue;
                }
                compared += 1;
                let got = read(chunk.trim_start_matches('-')).map(|t| t + "\n");
                match got {
                    Ok(got) if got == custom[k] => {}
                    Ok(got) => {
                        let at = got.lines().zip(custom[k].lines()).position(|(a, b)| a != b).unwrap_or(0);
                        failures.push(format!("{file}#{k}: line {}: got `{}` / want `{}`", at + 1, got.lines().nth(at).unwrap_or("<end>").trim(), custom[k].lines().nth(at).unwrap_or("<end>").trim()));
                    }
                    Err(e) => failures.push(format!("{file}#{k}: {}", e.lines().next().unwrap_or(""))),
                }
            }
        }
        println!("{ns}: {}/{compared} chunks", compared - failures.len());
        assert!(failures.is_empty(), "{ns}: {} of {compared} failed:\n{}", failures.len(), failures.join("\n"));
    }

    #[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
    pub fn judge(opt: &MlirOpt, at: At<'_, '_>, parent: Option<&Operation<'_>>, visible: bool, custom: &str, aliases: &[(String, String)]) -> Verdict {
        let (op, ir) = (at.op, at.ir);
        if opt.template(&op.name).is_none() {
            return Verdict::Unknown;
        }
        let text = opt.print(op, Some(ir), aliases, &moremath::ThreadSingle).unwrap();
        let body = if op.results.is_empty() { text.as_str() } else { text.split_once(" = ").map_or(text.as_str(), |(_, b)| b) };
        if body.starts_with('"') {
            return Verdict::Generic;
        }
        let mut plain = Tree::of(op, ir);
        Elided::optional_defaults(opt, &mut plain);
        let reread = opt.parse_op(aliases, &text, &moremath::ThreadSingle).map(|m| Tree::of(m.first_op().expect("an op"), &m.ir)).map(|mut back| {
            Elided::optional_defaults(opt, &mut back);
            back
        });
        match reread {
            Ok(back) if back == plain || Elided::same(&plain, &back, aliases) => {}
            Ok(back) => return Verdict::Broken(format!("往返不一致 [{}]: {text}", Self::first_diff(&plain, &back))),
            Err(e) => return Verdict::Broken(format!("{e}: {text}")),
        }
        if !visible || text.contains('\n') {
            return Verdict::Reparsed;
        }
        if Self::bare(op) && parent.is_some_and(|par| !opt.print(par, Some(ir), aliases, &moremath::ThreadSingle).unwrap().contains(&*op.name)) {
            return Verdict::Reparsed;
        }
        let last = |par: &Operation<'_>| par.regions.iter().flat_map(|r| ir.blocks(*r)).any(|b| ir.node(*b).ops.last().is_some_and(|l| core::ptr::eq(l, op)));
        if !op.attributes.is_empty() && Self::bare(&Operation { attributes: Vec::new(), ..op.clone() }) && parent.is_some_and(last) {
            return Verdict::Reparsed;
        }
        if parent.is_some_and(|par| Self::generic_only(opt, ir, par) && last(par)) {
            return Verdict::Reparsed;
        }
        if parent.is_some_and(|par| par.name == "spirv.SpecConstantOperation") {
            return Verdict::Reparsed;
        }
        let (full, short) = (&*op.name, op.name.split_once('.').map_or(&*op.name, |(_, n)| n));
        let long = if body.starts_with(full) { body.to_string() } else { body.replacen(short, full, 1) };
        let brief = long.replacen(full, short, 1);
        if custom.contains(&Self::anon(&long)) || custom.contains(&Self::anon(&brief)) { Verdict::Matched } else { Verdict::Mismatch(text.clone()) }
    }
}

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
pub struct Elided;

#[cfg(any())] // phase 4: gated (old IR: Operation/Ir/MlirOpt), to port onto the SSA
impl Elided {
    pub fn normalize(op: &mut Tree<'_>, aliases: &[(String, String)]) {
        // discardable segment sizes, which printers leave out
        op.attributes.retain(|a| !matches!(&*a.name, "operandSegmentSizes" | "resultSegmentSizes"));
        if let Some(Attribute::Dict(props)) = &mut op.properties {
            props.retain(|a| !(matches!(&*a.name, "arg_attrs" | "res_attrs") && matches!(&a.value, Some(Attribute::Array(xs)) if xs.is_empty())));
        }
        if op.name == "gpu.func" && let Some(i) = op.attributes.iter().position(|a| a.name == "gpu.kernel") {
            op.attributes.remove(i);
            let props = op.properties.get_or_insert_with(|| Attribute::Dict(Vec::new()));
            if let Attribute::Dict(props) = props
                && !props.iter().any(|a| a.name == "kernel")
            {
                props.push(mlircontext::NamedAttr { name: "kernel".into(), value: None });
                props.sort_by(|a, b| a.name.cmp(&b.name));
            }
        }
        // `unnamed_addr` of none, which the C++ of their custom form sets where the generic form
        // has it not
        if matches!(&*op.name, "llvm.func" | "llvm.mlir.global")
            && let Some(Attribute::Dict(props)) = &mut op.properties
        {
            props.retain(|a| !(a.name == "unnamed_addr" && a.value.as_ref().is_some_and(|v| v.int().ok() == Some(0))));
        }
        if matches!(&*op.name, "vector.mask" | "emitc.expression" | "spirv.SpecConstantOperation") {
            Self::rename(op);
        }
        if op.name.starts_with("linalg.") {
            Self::rename(op);
            Self::expand(op, aliases);
            op.attributes.retain(|a| a.name != "linalg.memoized_indexing_maps");
        }
        for b in op.blocks_mut() {
            for o in &mut b.ops {
                Self::normalize(o, aliases);
            }
        }
    }

    pub fn optional_defaults(opt: &MlirOpt, op: &mut Tree<'_>) {
        if let Some(schema) = opt.template(&op.name).map(|t| (t.schema)())
            && let Some(Attribute::Dict(props)) = &mut op.properties
        {
            // an integer of no type, `i64` (as MLIR reads it, and writes it in a dictionary)
            for a in props.iter_mut() {
                if let Some(Attribute::Int { ty: ty @ None, .. }) = &mut a.value {
                    *ty = Some(mlircontext::Type::int(64));
                }
            }
            // a property of its default (which C++ holds where the text has it not)
            props.retain(|a| !schema.field(&a.name).is_some_and(|fd| matches!(fd.role, Role::Prop { .. }) && fd.default_attr().is_some() && a.value.as_ref() == fd.default_attr().as_ref()));
            if props.is_empty() {
                op.properties = None;
            }
        }
        for b in op.blocks_mut() {
            for o in &mut b.ops {
                Self::optional_defaults(opt, o);
            }
        }
    }

    /// The trees of `m`'s top ops, normalized
    pub fn module<'a>(m: &Module<'a>) -> Vec<Tree<'a>> {
        let aliases = m.aliases();
        m.ops().map(|op| {
            let mut t = Tree::of(op, &m.ir);
            Self::normalize(&mut t, &aliases);
            t
        }).collect()
    }

    /// `%x#1` without its index
    fn base(v: &str) -> &str {
        v.split_once('#').map_or(v, |(n, _)| n)
    }

    fn rename(op: &mut Tree<'_>) {
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        for b in op.blocks() {
            for (i, a) in b.args.iter().enumerate() {
                names.insert(Self::base(&a.0).to_string(), format!("%__a{i}"));
            }
            for (k, o) in b.ops.iter().enumerate() {
                for res in &o.results {
                    names.insert(Self::base(res).to_string(), format!("%__v{k}"));
                }
            }
        }
        let renamed = |v: &str| {
            let (base, index) = v.split_once('#').map_or((v, None), |(n, k)| (n, Some(k)));
            names.get(base).map(|n| index.map_or_else(|| n.clone(), |k| format!("{n}#{k}")))
        };
        for b in op.blocks_mut() {
            for a in &mut b.args {
                a.0 = renamed(&a.0).unwrap_or_else(|| a.0.clone());
                a.2 = None;
            }
            for o in &mut b.ops {
                Self::rename_uses(o, &renamed);
                for res in &mut o.results {
                    *res = renamed(res).unwrap_or_else(|| res.clone());
                }
            }
        }
    }

    fn rename_uses(op: &mut Tree<'_>, renamed: &dyn Fn(&str) -> Option<String>) {
        for v in &mut op.operands {
            if let Some(n) = renamed(v) {
                *v = n;
            }
        }
        op.loc = None;
        for b in op.blocks_mut() {
            for o in &mut b.ops {
                Self::rename_uses(o, renamed);
            }
        }
    }

    fn expand(op: &mut Tree<'_>, aliases: &[(String, String)]) {
        let Some(mlircontext::Attribute::Dict(props)) = &mut op.properties else { return };
        for p in props.iter_mut().filter(|p| p.name == "indexing_maps") {
            let Some(mlircontext::Attribute::Array(maps)) = &mut p.value else { continue };
            for m in maps.iter_mut() {
                let text = match &*m {
                    mlircontext::Attribute::Extended { ext, .. } if ext.body.is_none() => aliases.iter().find(|(n, _)| *n == *ext.name).map(|(_, t)| t.clone()),
                    _ => None,
                };
                if let Some(attr) = text.and_then(|t| mlircontext::Attribute::from_text(t.as_str()).ok().map(|a| a.owned())) {
                    *m = attr;
                }
            }
        }
    }

    pub fn same(a: &Tree<'_>, b: &Tree<'_>, aliases: &[(String, String)]) -> bool {
        let (mut a, mut b) = (a.clone(), b.clone());
        Self::normalize(&mut a, aliases);
        Self::normalize(&mut b, aliases);
        a == b
    }
}
