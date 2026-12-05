//! `-O0` .. `-O3` on LLVM IR (LLVM's `opt` and `PassBuilder`): passes over a function or the
//! whole module, a [`Passes`] registry of them by name (as `-passes=` names them), and the
//! pipeline of each [`OptLevel`].
//!
//! A pipeline runs its passes in order; consecutive function passes run as a group on each
//! function (LLVM's function pass manager under the module one), the functions spread over an
//! executor: a pass sees one function and the rest of the module, so the result is the same on
//! one thread or many.
//!
//! Each pass is one file, its tests the output of LLVM 23.1.5's `opt -passes=<pass>` on the
//! inputs under `tests/opt/<pass>/` (`scripts/opt/expect.sh` writes the expected files).

mod basicaa;
mod dom;
mod earlycse;
mod effects;
mod fold;
mod gvn;
mod instcombine;
mod known;
mod instsimplify;
mod licm;
mod loops;
mod loopsimplify;
mod mem2reg;
mod poison;
mod range;
mod sccp;
mod simplify;
mod simplifycfg;
mod sroa;
mod tailcallelim;
mod uses;

use alloc::boxed::Box;
use core::cell::RefCell;
use alloc::format;
use alloc::vec::Vec;

use crate::codegen::{Layout, OptLevel};
use crate::ir::{ConstKind, Constant, Error, Function, Module, Op, Type};

pub use earlycse::EarlyCse;
pub use gvn::Gvn;
pub use instcombine::InstCombine;
pub use instsimplify::InstSimplify;
pub use licm::Licm;
pub use mem2reg::Mem2Reg;
pub use sccp::Sccp;
pub use simplifycfg::SimplifyCfg;
pub use sroa::Sroa;
pub use tailcallelim::TailCallElim;

/// What a function pass sees of the module besides its function: everything but the functions
/// with bodies (they are being worked on, each by its own pass run); the declarations are
/// there. One for each function: what its passes declare is added to the module after them.
pub struct Context<'m> {
    pub module: &'m Module,
    /// The module's data layout (LLVM's defaults when it has none).
    pub layout: &'m Layout,
    /// The module's `blockaddress`es before the passes ([`Module::block_addresses`]).
    addresses: &'m [(alloc::string::String, alloc::string::String, alloc::string::String)],
    /// The functions declared on the way, in the order declared.
    declared: RefCell<Vec<Function>>,
    /// The strings made globals on the way ([`Context::global_string`]), in the order made.
    strings: RefCell<Vec<Vec<u8>>>,
    /// The blocks gone whose address was taken: the function, the block, the block its address
    /// is now of, if any ([`Context::block_gone`]).
    blocks: RefCell<Vec<(alloc::string::String, alloc::string::String, Option<alloc::string::String>)>>,
}

impl<'m> Context<'m> {
    /// `layout` is `module`'s ([`Context::layout_of`]); `addresses` its `blockaddress`es
    /// ([`Module::block_addresses`]).
    pub(crate) fn new(module: &'m Module, layout: &'m Layout, addresses: &'m [(alloc::string::String, alloc::string::String, alloc::string::String)]) -> Context<'m> {
        Context { module, layout, addresses, declared: RefCell::new(Vec::new()), strings: RefCell::new(Vec::new()), blocks: RefCell::new(Vec::new()) }
    }

    /// The data layout of `module`.
    pub fn layout_of(module: &Module) -> Layout {
        Layout::new(module.datalayout.as_deref().unwrap_or("e"), 64, &module.types)
    }

    /// Declares `f` (a declaration) in the module unless it has a function of its name, as
    /// LLVM's `getOrInsertFunction` does when a pass first calls it: added at the module's end
    /// after the passes on this function ran (a function pass cannot change the module), in
    /// the order declared; the attributes after its parameters (`suffix`) are written as an
    /// attribute group. A library function the module has gets the attributes LLVM infers of
    /// it then (`inferNonMandatoryLibFuncAttrs`).
    pub fn declare(&self, f: Function) {
        if self.module.function(&f.name).is_some() && f.name.starts_with("llvm.") {
            return;
        }
        let mut declared = self.declared.borrow_mut();
        if !declared.iter().any(|d| d.name == f.name) {
            declared.push(f);
        }
    }

    /// A global of the string `s` (a `NUL` added) a pass refers to, as LLVM's
    /// `IRBuilder::CreateGlobalString(s, "str")` makes one: `private unnamed_addr constant`,
    /// aligned as `i8` is preferred, at the end of the module's globals, named `str` made unique. The name given
    /// stands for it in the function until the passes on it ran (a function pass cannot change
    /// the module); then the global is made, in the order of the functions, and the name
    /// replaced.
    pub(crate) fn global_string(&self, s: &[u8]) -> alloc::string::String {
        let mut strings = self.strings.borrow_mut();
        strings.push(s.to_vec());
        format!("\u{1}str{}", strings.len() - 1)
    }

    /// Whether block `b` of `f` has its address taken (LLVM's `hasAddressTaken`): a
    /// `blockaddress` of it in `f`, in a global or in another function.
    pub(crate) fn address_taken(&self, f: &Function, b: crate::ir::BlockId) -> bool {
        let Some(name) = f.block(b).name.as_deref() else { return false };
        self.addresses.iter().any(|(w, func, block)| *w != f.name && *func == f.name && block == name)
            || f.walk().any(|(_, i)| f.inst(i).args.iter().any(|a| matches!(a, crate::ir::Value::Const(c) if c.has_block_address(&f.name, name))))
    }

    /// The names of `f`'s blocks whose address is taken ([`Context::address_taken`]), with one
    /// walk of `f`.
    pub(crate) fn addresses_taken(&self, f: &Function) -> Vec<alloc::string::String> {
        // (a pass makes no `blockaddress`: none in the module, none in `f`)
        if self.addresses.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<alloc::string::String> =
            self.addresses.iter().filter(|(w, func, _)| *w != f.name && *func == f.name).map(|(_, _, b)| b.clone()).collect();
        let mut found = Vec::new();
        for (_, i) in f.walk() {
            for a in &f.inst(i).args {
                if let crate::ir::Value::Const(c) = a {
                    c.block_addresses(&mut found);
                }
            }
        }
        out.extend(found.into_iter().filter(|(func, _)| *func == f.name).map(|(_, b)| b));
        out.sort();
        out.dedup();
        out
    }

    /// Block `block` of `func`, whose address was taken, gone: the `blockaddress`es of it in the
    /// module's globals and other functions made of `to`, or with none `inttoptr (i32 1 to ptr)`,
    /// after the passes on this function ran (a function pass cannot change the module).
    pub(crate) fn block_gone(&self, func: &str, block: &str, to: Option<&str>) {
        self.blocks.borrow_mut().push((func.into(), block.into(), to.map(Into::into)));
    }

    /// What `see` makes of the function `name` as declared on the way (for one the module has,
    /// with the attributes LLVM infers of it then).
    pub(crate) fn declared<R>(&self, name: &str, see: impl FnOnce(&Function) -> R) -> Option<R> {
        self.declared.borrow().iter().find(|d| d.name == name).map(see)
    }

    /// What `see` makes of the function `name`, of the module or declared on the way.
    pub fn function<R>(&self, name: &str, see: impl FnOnce(&Function) -> R) -> Option<R> {
        match self.module.function(name) {
            Some(f) => Some(see(f)),
            None => self.declared.borrow().iter().find(|d| d.name == name).map(see),
        }
    }
}

/// A pass over one function at a time.
pub trait FunctionPass: Sync {
    /// Its name in `-passes=`.
    fn name(&self) -> &str;

    /// Runs on `f`: whether it changed it.
    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool;
}

/// A pass over the whole module (one that looks across functions: inlining, dead functions).
pub trait ModulePass: Sync {
    fn name(&self) -> &str;

    fn run(&self, m: &mut Module) -> bool;
}

/// A pass of either kind.
pub enum Pass<'p> {
    Function(Box<dyn FunctionPass + 'p>),
    Module(Box<dyn ModulePass + 'p>),
}

impl Pass<'_> {
    pub fn name(&self) -> &str {
        match self {
            Pass::Function(p) => p.name(),
            Pass::Module(p) => p.name(),
        }
    }
}

/// The passes known by name.
pub struct Passes<'p> {
    passes: Vec<Pass<'p>>,
}

impl<'p> Passes<'p> {
    /// mlirllvm's own.
    pub fn builtin() -> Self {
        let mut p = Passes { passes: Vec::new() };
        p.register(Pass::Function(Box::new(Mem2Reg)));
        p.register(Pass::Function(Box::new(InstSimplify)));
        p.register(Pass::Function(Box::new(EarlyCse)));
        p.register(Pass::Function(Box::new(SimplifyCfg)));
        p.register(Pass::Function(Box::new(Licm)));
        p.register(Pass::Function(Box::new(TailCallElim)));
        p.register(Pass::Function(Box::new(Sccp)));
        p.register(Pass::Function(Box::new(Gvn)));
        p.register(Pass::Function(Box::new(InstCombine)));
        p.register(Pass::Function(Box::new(Sroa)));
        p
    }

    /// Adds a pass (replacing one of its name).
    pub fn register(&mut self, p: Pass<'p>) -> &mut Self {
        self.passes.retain(|q| q.name() != p.name());
        self.passes.push(p);
        self
    }

    pub fn get(&self, name: &str) -> Option<&Pass<'p>> {
        self.passes.iter().find(|p| p.name() == name)
    }

    /// The pipeline `-passes=a,b,c` names.
    pub fn parse(&self, text: &str) -> Result<Pipeline<'_, 'p>, Error> {
        let steps = text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|n| self.get(n).ok_or_else(|| Error(format!("no pass {n:?}")))).collect::<Result<Vec<_>, _>>()?;
        Ok(Pipeline { steps })
    }

    /// The pipeline of a level (LLVM's `buildPerModuleDefaultPipeline`, with the passes there
    /// are).
    pub fn level(&self, level: OptLevel) -> Pipeline<'_, 'p> {
        let names: &[&str] = match level {
            OptLevel::O0 => &[],
            OptLevel::O1 => &["sroa", "mem2reg", "early-cse", "tailcallelim", "simplifycfg", "licm", "sccp", "instcombine", "simplifycfg"],
            // and GVN after the loop passes, as LLVM's O2 and O3 have it
            OptLevel::O2 | OptLevel::O3 => &["sroa", "mem2reg", "early-cse", "tailcallelim", "simplifycfg", "licm", "gvn", "sccp", "instcombine", "simplifycfg"],
        };
        Pipeline { steps: names.iter().filter_map(|n| self.get(n)).collect() }
    }
}

/// Passes in order.
pub struct Pipeline<'r, 'p> {
    steps: Vec<&'r Pass<'p>>,
}

impl Pipeline<'_, '_> {
    /// Runs on `m`, a group of function passes on each function as a task of `x`.
    pub fn run<X: moremath::Executor + Sync>(&self, m: &mut Module, x: &X) {
        let mut k = 0;
        while k < self.steps.len() {
            if let Pass::Module(p) = self.steps[k] {
                p.run(m);
                k += 1;
                continue;
            }
            let start = k;
            while k < self.steps.len() && matches!(self.steps[k], Pass::Function(_)) {
                k += 1;
            }
            let group: Vec<&dyn FunctionPass> = self.steps[start..k]
                .iter()
                .filter_map(|p| match p {
                    Pass::Function(f) => Some(&**f),
                    Pass::Module(_) => None,
                })
                .collect();
            let addresses = m.block_addresses();
            // the definitions out, the declarations and the definitions' headers (their types and
            // attributes) left for the passes to see
            let mut fs = Vec::new();
            let mut defined = Vec::new();
            for f in core::mem::take(&mut m.functions) {
                defined.push(!f.is_declaration());
                if f.is_declaration() {
                    m.functions.push(f);
                } else {
                    m.functions.push(header(&f));
                    fs.push(f);
                }
            }
            let layout = Context::layout_of(m);
            #[allow(clippy::type_complexity, reason = "what each task hands back")]
            let made: Vec<(Vec<Function>, Vec<Vec<u8>>, Vec<(alloc::string::String, alloc::string::String, Option<alloc::string::String>)>)> = {
                let (m, layout, group, addresses) = (&*m, &layout, &group, &addresses[..]);
                let tasks: Vec<_> = fs
                    .iter_mut()
                    .map(|f| {
                        move || {
                            let cx = Context::new(m, layout, addresses);
                            for p in group {
                                p.run(f, &cx);
                            }
                            (cx.declared.into_inner(), cx.strings.into_inner(), cx.blocks.into_inner())
                        }
                    })
                    .collect();
                moremath::Executor::execute(x, tasks)
            };
            // the strings made globals, in the order of the functions
            let mut declared = Vec::new();
            let mut gone = Vec::new();
            for (f, (d, strings, blocks)) in fs.iter_mut().zip(made) {
                declared.push(d);
                gone.extend(blocks);
                for (k, s) in strings.into_iter().enumerate() {
                    let name = m.unique_global_name("str");
                    let mut bytes = s;
                    bytes.push(0);
                    let ty = Type::Array(bytes.len() as u64, alloc::boxed::Box::new(Type::Int(8)));
                    m.globals.push(crate::ir::Global {
                        name: name.clone(),
                        linkage: Some(alloc::string::String::from("private")),
                        prefix: alloc::vec![alloc::string::String::from("unnamed_addr")],
                        constant: true,
                        ty: ty.clone(),
                        init: Some(Constant { ty, kind: ConstKind::Str(bytes) }),
                        align: Some(layout.pref_align(&Type::Int(8)).unwrap_or(1)),
                        ..Default::default()
                    });
                    rename_global(f, &format!("\u{1}str{k}"), &name);
                }
            }
            let (mut decls, mut defs) = (core::mem::take(&mut m.functions).into_iter(), fs.into_iter());
            m.functions = defined
                .iter()
                .filter_map(|&d| {
                    let decl = decls.next();
                    if d { defs.next() } else { decl }
                })
                .collect();
            for f in declared.into_iter().flatten() {
                m.declare(f);
            }
            // the blockaddresses of blocks gone, in the globals and the functions
            for (func, block, to) in &gone {
                for g in &mut m.globals {
                    if let Some(c) = &mut g.init {
                        c.retarget_block(func, block, to.as_deref());
                    }
                }
                for f in &mut m.functions {
                    for inst in &mut f.insts {
                        for a in &mut inst.args {
                            if let crate::ir::Value::Const(c) = a {
                                c.retarget_block(func, block, to.as_deref());
                            }
                        }
                    }
                }
            }
            declare_intrinsics(m);
            m.renumber_groups();
        }
    }
}

/// Every reference to the global `from` in `f` made one to `to`.
fn rename_global(f: &mut Function, from: &str, to: &str) {
    fn constant(c: &mut Constant, from: &str, to: &str) {
        match &mut c.kind {
            ConstKind::Global(n) if n == from => *n = alloc::string::String::from(to),
            ConstKind::Aggregate(es) => es.iter_mut().for_each(|e| constant(e, from, to)),
            ConstKind::Splat(e) => constant(e, from, to),
            ConstKind::Expr(e) => match &mut **e {
                crate::ir::ConstExpr::Gep { base, indices, .. } => {
                    constant(base, from, to);
                    indices.iter_mut().for_each(|e| constant(e, from, to));
                }
                crate::ir::ConstExpr::Cast { v, .. } => constant(v, from, to),
                crate::ir::ConstExpr::Bin { a, b, .. } | crate::ir::ConstExpr::ICmp { a, b, .. } | crate::ir::ConstExpr::FCmp { a, b, .. } => {
                    constant(a, from, to);
                    constant(b, from, to);
                }
            },
            _ => {}
        }
    }
    for inst in f.insts.iter_mut() {
        for a in inst.args.iter_mut() {
            if let crate::ir::Value::Const(c) = a {
                constant(c, from, to);
            }
        }
    }
}

/// A definition's header, the function without its body: what a pass on another function sees
/// of it.
fn header(f: &Function) -> Function {
    Function {
        name: f.name.clone(),
        linkage: f.linkage.clone(),
        prefix: f.prefix.clone(),
        ret: f.ret.clone(),
        ret_attrs: f.ret_attrs.clone(),
        params: f.params.clone(),
        vararg: f.vararg,
        suffix: f.suffix.clone(),
        groups: f.groups.clone(),
        ..Function::default()
    }
}

/// The intrinsics the functions call that the module does not declare, declared at its end in
/// the order the functions call them: those a pass called without declaring them
/// ([`Context::declare`]).
fn declare_intrinsics(m: &mut Module) {
    let mut new: Vec<Function> = Vec::new();
    for f in &m.functions {
        for (_, i) in f.walk() {
            let inst = f.inst(i);
            let Op::Call(c) = &inst.op else { continue };
            let Some(Constant { kind: ConstKind::Global(name), .. }) = inst.args.first().and_then(|a| a.as_const()) else { continue };
            if !name.starts_with("llvm.") || m.function(name).is_some() || new.iter().any(|d| d.name == *name) {
                continue;
            }
            let Type::Function(ft) = &c.fty else { continue };
            new.push(crate::ir::declaration(name, ft));
        }
    }
    for f in new {
        m.declare(f);
    }
}

/// `opt`'s output for a test: `input` through `pipeline` on one thread and on many (the same,
/// or it panics), printed as `expected` is once read back; `expected` is `opt`'s (the source
/// file's name dropped from both).
#[cfg(test)]
fn check(pipeline: &str, input: &str, expected: &str) {
    use alloc::string::ToString;
    let passes = Passes::builtin();
    let pipe = passes.parse(pipeline).unwrap();
    let read = |s: &str| {
        let mut m = crate::ir::parse(s).unwrap_or_else(|e| panic!("{}", e.0));
        m.source_filename = None;
        m
    };
    // attribute groups are not compared: opt numbers them anew and gives its own to the
    // declarations it makes
    let ungrouped = |mut m: crate::ir::Module| {
        m.attr_groups.clear();
        for g in &mut m.globals {
            g.groups.clear();
        }
        for f in &mut m.functions {
            f.groups.clear();
            for i in &mut f.insts {
                if let crate::ir::Op::Call(c) | crate::ir::Op::Invoke { call: c, .. } = &mut i.op {
                    c.attrs.groups.clear();
                }
            }
        }
        m.to_string()
    };
    let mut one = read(input);
    pipe.run(&mut one, &moremath::ThreadSingle);
    let mut many = read(input);
    pipe.run(&mut many, &moremath::ThreadMulti::default());
    let (one, many) = (ungrouped(one), ungrouped(many));
    assert_eq!(one, many, "{pipeline}: one thread and many differ");
    let want = ungrouped(read(expected));
    if one != want {
        panic!("{pipeline}: not opt's\n--- got\n{one}\n--- opt\n{want}");
    }
}
