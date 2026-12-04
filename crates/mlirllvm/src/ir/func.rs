//! Functions (LLVM's `Function` and `BasicBlock`): parameters, and blocks of instructions kept in
//! two arenas, the blocks' order apart.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::inst::{Inst, InstId, Op};
use super::ty::{FunctionType, Type};
use super::value::{Constant, Value};

/// A block of a function: an index into its `blocks`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

/// A basic block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    /// Its label; `None` for a numbered one.
    pub name: Option<String>,
    pub insts: Vec<InstId>,
}

/// A parameter's or result's attribute: those code generation reads by kind, the others as
/// written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Attr {
    SignExt,
    ZeroExt,
    InReg,
    NoUndef,
    Align(u64),
    SRet(Type),
    ByVal(Type),
    Other(String),
}

/// LLVM's order of the attribute kinds (`Attribute::AttrKind`), the one it writes them in.
const ORDER: &[&str] = &[
    "allocalign", "allocptr", "alwaysinline", "builtin", "cold", "convergent",
    "coro_only_destroy_when_complete", "coro_elide_safe", "dead_on_unwind",
    "disable_sanitizer_instrumentation", "flatten", "fn_ret_thunk_extern", "hot",
    "hybrid_patchable", "immarg", "inreg", "inlinehint", "jumptable", "minsize", "mustprogress",
    "naked", "nest", "noalias", "nobuiltin", "nocallback", "nocf_check", "nocreateundeforpoison",
    "nodivergencesource", "noduplicate", "noext", "nofree", "noipa", "noimplicitfloat", "noinline",
    "nomerge", "nooutline", "noprofile", "norecurse", "noredzone", "noreturn", "nosanitize_bounds",
    "nosanitize_coverage", "nosync", "noundef", "nounwind", "nonlazybind", "nonnull",
    "null_pointer_is_valid", "optforfuzzing", "optdebug", "optsize", "optnone",
    "presplitcoroutine", "readnone", "readonly", "returned", "returns_twice", "signext",
    "safestack", "sanitize_address", "sanitize_alloc_token", "sanitize_hwaddress",
    "sanitize_memtag", "sanitize_memory", "sanitize_numerical_stability", "sanitize_realtime",
    "sanitize_realtime_blocking", "sanitize_thread", "sanitize_type", "shadowcallstack",
    "skipprofile", "speculatable", "speculative_load_hardening", "ssp", "sspreq", "sspstrong",
    "strictfp", "swiftasync", "swifterror", "swiftself", "willreturn", "writable", "writeonly",
    "zeroext", "byref", "byval", "elementtype", "inalloca", "preallocated", "sret", "align",
    "allockind", "allocsize", "captures", "dead_on_return", "denormal_fpenv", "dereferenceable",
    "dereferenceable_or_null", "memory", "nofpclass", "alignstack", "uwtable", "vscale_range",
    "range", "initializes",
];

impl Attr {
    /// The attribute's keyword (`align` of `align 8`, `dereferenceable` of
    /// `dereferenceable(4)`).
    pub(super) fn keyword(&self) -> &str {
        match self {
            Attr::SignExt => "signext",
            Attr::ZeroExt => "zeroext",
            Attr::InReg => "inreg",
            Attr::NoUndef => "noundef",
            Attr::Align(_) => "align",
            Attr::SRet(_) => "sret",
            Attr::ByVal(_) => "byval",
            Attr::Other(w) => w.split(['(', ' ', '=']).next().unwrap_or(w),
        }
    }

    /// Its place in LLVM's order; a string attribute's after all.
    pub(super) fn rank(&self) -> usize {
        let k = self.keyword();
        ORDER.iter().position(|w| *w == k).unwrap_or(ORDER.len())
    }
}

/// A parameter's or result's attributes, in the order they are written.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ParamAttrs(pub Vec<Attr>);

impl ParamAttrs {
    /// `a` added where LLVM writes it, in place of one of its kind.
    pub fn add(&mut self, a: Attr) {
        let k = a.keyword();
        if let Some(old) = self.0.iter_mut().find(|x| x.keyword() == k) {
            *old = a;
            return;
        }
        let r = a.rank();
        let at = self.0.iter().position(|x| x.rank() > r).unwrap_or(self.0.len());
        self.0.insert(at, a);
    }

    /// The attribute of the kind of `keyword`, if any.
    pub fn get(&self, keyword: &str) -> Option<&Attr> {
        self.0.iter().find(|x| x.keyword() == keyword)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn has(&self, a: &Attr) -> bool {
        self.0.contains(a)
    }

    pub fn signext(&self) -> bool {
        self.has(&Attr::SignExt)
    }

    pub fn zeroext(&self) -> bool {
        self.has(&Attr::ZeroExt)
    }

    pub fn inreg(&self) -> bool {
        self.has(&Attr::InReg)
    }

    pub fn align(&self) -> Option<u64> {
        self.0.iter().find_map(|a| if let Attr::Align(n) = a { Some(*n) } else { None })
    }

    pub fn sret(&self) -> Option<&Type> {
        self.0.iter().find_map(|a| if let Attr::SRet(t) = a { Some(t) } else { None })
    }

    pub fn byval(&self) -> Option<&Type> {
        self.0.iter().find_map(|a| if let Attr::ByVal(t) = a { Some(t) } else { None })
    }
}

/// The attributes at a call site: of each argument, of the result, of the call.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CallAttrs {
    pub args: Vec<ParamAttrs>,
    pub ret: ParamAttrs,
    /// The function attributes written on the call (`nounwind`, `memory(none)`), as written.
    pub func: Vec<String>,
    /// The attribute groups of the call (`#0`), by their numbers.
    pub groups: Vec<String>,
}

/// A parameter.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub ty: Type,
    pub attrs: ParamAttrs,
    /// `None` for a numbered one.
    pub name: Option<String>,
}

/// A function: a declaration when it has no blocks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Function {
    pub name: String,
    /// `internal`, `linkonce_odr`...: `None` is `external`.
    pub linkage: Option<String>,
    /// What is written between the linkage and the result (`dso_local`, `hidden`, `fastcc`), as
    /// written.
    pub prefix: Vec<String>,
    pub ret: Type,
    pub ret_attrs: ParamAttrs,
    pub params: Vec<Param>,
    pub vararg: bool,
    /// What is written after the parameters (`unnamed_addr`, `nounwind`, `section "x"`), as
    /// written; attribute groups (`#0`) are in `groups`.
    pub suffix: Vec<String>,
    /// The attribute groups of the function (`#0`), by their numbers.
    pub groups: Vec<String>,
    pub personality: Option<Constant>,
    /// Every block made, in no order: [`Function::layout`] is the order.
    pub blocks: Vec<Block>,
    /// The blocks in order: the first is the entry.
    pub layout: Vec<BlockId>,
    /// Every instruction made, in no order: a block's `insts` is its order.
    pub insts: Vec<Inst>,
    /// The last number a name was made unique with (LLVM's `ValueSymbolTable::LastUnique`): it
    /// only grows, as the function lives ([`Function::unique_name`]).
    pub last_unique: u32,
}

impl Function {
    pub fn is_declaration(&self) -> bool {
        self.layout.is_empty()
    }

    /// Its type.
    pub fn ty(&self) -> FunctionType {
        FunctionType { ret: self.ret.clone(), params: self.params.iter().map(|p| p.ty.clone()).collect(), vararg: self.vararg }
    }

    pub fn entry(&self) -> Option<BlockId> {
        self.layout.first().copied()
    }

    pub fn inst(&self, i: InstId) -> &Inst {
        &self.insts[i.0 as usize]
    }

    pub fn inst_mut(&mut self, i: InstId) -> &mut Inst {
        &mut self.insts[i.0 as usize]
    }

    pub fn block(&self, b: BlockId) -> &Block {
        &self.blocks[b.0 as usize]
    }

    pub fn block_mut(&mut self, b: BlockId) -> &mut Block {
        &mut self.blocks[b.0 as usize]
    }

    /// A new block, not yet in the layout.
    pub fn new_block(&mut self, name: Option<String>) -> BlockId {
        self.blocks.push(Block { name, insts: Vec::new() });
        BlockId(self.blocks.len() as u32 - 1)
    }

    /// A new block at the end of the layout.
    pub fn append_block(&mut self, name: Option<String>) -> BlockId {
        let b = self.new_block(name);
        self.layout.push(b);
        b
    }

    /// A new instruction, in no block.
    pub fn new_inst(&mut self, inst: Inst) -> InstId {
        self.insts.push(inst);
        InstId(self.insts.len() as u32 - 1)
    }

    /// A new instruction at the end of `b`.
    pub fn push(&mut self, b: BlockId, inst: Inst) -> InstId {
        let i = self.new_inst(inst);
        self.block_mut(b).insts.push(i);
        i
    }

    /// `b`'s last instruction, if it ends the block.
    pub fn terminator(&self, b: BlockId) -> Option<InstId> {
        self.block(b).insts.last().copied().filter(|&i| self.inst(i).op.is_terminator())
    }

    /// The blocks `b` branches to.
    pub fn successors(&self, b: BlockId) -> Vec<BlockId> {
        self.terminator(b).map(|t| self.inst(t).op.successors()).unwrap_or_default()
    }

    /// Each block's predecessors, by `BlockId` (a block once per edge).
    pub fn predecessors(&self) -> Vec<Vec<BlockId>> {
        let mut preds = alloc::vec![Vec::new(); self.blocks.len()];
        for &b in &self.layout {
            for s in self.successors(b) {
                preds[s.0 as usize].push(b);
            }
        }
        preds
    }

    /// The type of a value of this function.
    pub fn value_type(&self, v: &Value) -> Type {
        match v {
            Value::Inst(i) => self.inst(*i).ty.clone(),
            Value::Arg(n) => self.params[*n as usize].ty.clone(),
            Value::Const(c) => c.ty.clone(),
        }
    }

    /// The instructions in layout order, each with its block.
    pub fn walk(&self) -> impl Iterator<Item = (BlockId, InstId)> + '_ {
        self.layout.iter().flat_map(move |&b| self.block(b).insts.iter().map(move |&i| (b, i)))
    }

    /// Every operand that is `from` becomes `to`, in every instruction in a block.
    pub fn replace_all_uses(&mut self, from: &Value, to: &Value) {
        for bi in 0..self.layout.len() {
            let b = self.layout[bi];
            for ii in 0..self.block(b).insts.len() {
                let i = self.block(b).insts[ii];
                for a in &mut self.insts[i.0 as usize].args {
                    if a == from {
                        *a = to.clone();
                    }
                }
            }
        }
    }

    /// The instructions in a block that use `v`.
    pub fn users(&self, v: &Value) -> Vec<InstId> {
        self.walk().filter(|&(_, i)| self.inst(i).args.contains(v)).map(|(_, i)| i).collect()
    }

    /// Removes `i` from `b` (it stays in the arena, unreachable).
    pub fn remove(&mut self, b: BlockId, i: InstId) {
        self.block_mut(b).insts.retain(|&x| x != i);
    }

    /// The name of `v`, as LLVM's `getName` (empty for a numbered one or a constant).
    pub(crate) fn value_name(&self, v: &Value) -> String {
        match v {
            Value::Inst(i) => self.inst(*i).name.clone().unwrap_or_default(),
            Value::Arg(k) => self.params.get(*k as usize).and_then(|p| p.name.clone()).unwrap_or_default(),
            Value::Const(_) => String::new(),
        }
    }

    /// The names of the function's parameters, blocks and instructions, as its symbol table has
    /// them (what is in no block is gone).
    pub fn names(&self) -> BTreeSet<String> {
        let params = self.params.iter().filter_map(|p| p.name.clone());
        let blocks = self.layout.iter().filter_map(|&b| self.block(b).name.clone());
        let insts = self.walk().filter_map(|(_, i)| self.inst(i).name.clone());
        params.chain(blocks).chain(insts).collect()
    }

    /// `base`, or (taken in `names`) `base` and the next number not taken, as LLVM's
    /// `ValueSymbolTable::makeUniqueName` makes a local value's name; added to `names`.
    pub fn unique_name(&mut self, base: &str, names: &mut BTreeSet<String>) -> String {
        let mut name = String::from(base);
        while names.contains(&name) {
            self.last_unique += 1;
            name = alloc::format!("{base}{}", self.last_unique);
        }
        names.insert(name.clone());
        name
    }

    /// Whether `i` is a `phi`.
    pub fn is_phi(&self, i: InstId) -> bool {
        matches!(self.inst(i).op, Op::Phi { .. })
    }
}
