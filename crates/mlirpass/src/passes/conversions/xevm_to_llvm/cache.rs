//! 缓存控制注解（上游 `applyCacheControlAnnotation` / `annotatePtrWithCacheControl`）：
//! 指针依次套上 `llvm.intr.ptr.annotation`，注解串 `{6442:"<级>,<值>"}`（读）/ `{6443:...}`（写）放进
//! `llvm.metadata` 段的私有常量全局；同内容的全局复用。

use crate::consts::CtxBuild;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Sym, Ty, TypeData, ValueId, Context};
use mlircontext::At;
use mlirformat::dialects::llvm;

use crate::passes::conversions::Build;
use super::{ext, table_block};

/// 注解串全局的编号（同上游 `globalNameCounter`，这里按一次 pass 计）
#[derive(Default)]
pub(super) struct Annotator {
    next: usize,
}

/// `#xevm.load_cache_control<..>` / `#xevm.store_cache_control<..>` 的 (L1, L3) 控制值；缺省（`Use_Default`）为 `None`
fn levels(cc: Attr, load: bool) -> Option<(i64, i64)> {
    let s = cc.inner()?.trim();
    if s == "Use_Default" {
        return None;
    }
    if load && s == "ir" {
        return Some((3, 3));
    }
    let mut parts = s.split('_');
    let l1 = parts.next()?.strip_prefix("L1")?;
    let l3 = parts.nth(1)?.strip_prefix("L3")?;
    Some(if load {
        (
            match l1 {
                "c" => 1,
                "s" => 2,
                _ => 0,
            },
            i64::from(l3 == "c"),
        )
    } else {
        (
            match l1 {
                "wt" => 1,
                "wb" => 2,
                "s" => 3,
                _ => 0,
            },
            if l3 == "wb" { 2 } else { 0 },
        )
    })
}

fn ptr1(ctx: &Context) -> Ty {
    mlirformat::Cursor::fixed_type(ctx, "!llvm.ptr<1>")
}

impl Annotator {
    /// 指向内容为 `text`（末尾补 `\0`）的元数据串全局
    fn string(&mut self, b: &mut Build<'_, '_>, op: OpId, text: &str, hint: &str, at: At) -> Option<ValueId> {
        let ctx = &b.ssa.ctx().clone();
        let top = table_block(b.ssa, op)?;
        let mut full = String::from(text);
        full.push('\0');
        let found = b.ssa.block(top).ops().find_map(|g| {
            let g = b.ssa.op(g).get::<llvm::GlobalOp>()?;
            let meta = matches!(g.section.map(|x| ctx.attr_data(x)), Some(AttrData::Str { text: lit, .. }) if *lit == *"llvm.metadata");
            let same = matches!(g.value.map(|x| ctx.attr_data(x)), Some(AttrData::Str { text: lit, .. }) if *lit == *full);
            (meta && same).then(|| g.sym_name.clone())
        });
        let name = match found {
            Some(n) => n,
            None => {
                let name = format!("{hint}.{}", self.next);
                self.next += 1;
                let g = llvm::GlobalOp {
                    global_type: mlirformat::Cursor::fixed_type(ctx, &format!("!llvm.array<{} x i8>", full.len())),
                    constant: true,
                    sym_name: name.clone(),
                    linkage: ext(ctx, "llvm.linkage", "<private>"),
                    value: Some(ctx.str_attr(&full)),
                    alignment: Some(ctx.attr(AttrData::int(1.into(), Some(Ty::I64)))),
                    addr_space: Some(ctx.attr(AttrData::int(1.into(), Some(Ty::I32)))),
                    unnamed_addr: Some(llvm::UnnamedAddr::UnnamedAddr),
                    section: Some(ctx.str_attr("llvm.metadata")),
                    ..Default::default()
                };
                b.op(&g, At::Start(top));
                name
            }
        };
        Some(b.value(&llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name)]).into())), res: ptr1(ctx), ..Default::default() }, at))
    }

    /// 按缓存控制 `cc` 给 `ptr` 套注解；无须注解时原样返回
    pub(super) fn annotate(&mut self, b: &mut Build<'_, '_>, op: OpId, ptr: ValueId, cc: Option<Attr>, load: bool, at: At) -> ValueId {
        let ctx = &b.ssa.ctx().clone();
        let Some((l1, l3)) = cc.and_then(|c| levels(c, load)) else { return ptr };
        let key = if load { 6442 } else { 6443 };
        let mut payloads: Vec<String> = Vec::new();
        for p in [format!("{{{key}:\"0,{l1}\"}}"), format!("{{{key}:\"1,{l3}\"}}")] {
            if !payloads.contains(&p) {
                payloads.push(p);
            }
        }
        let Some(file) = self.string(b, op, "", ".str.file", at) else { return ptr };
        let h_res = mlircontext::Ty::I32;
        let line = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(0.into(), Some(Ty::I32))), res: h_res, ..Default::default() }, at);
        let h_res = ptr1(ctx);
        let null = b.value(&llvm::ZeroOp { res: h_res, ..Default::default() }, at);
        let ty = b.ty(ptr);
        let mut cur = ptr;
        for p in payloads {
            let Some(s) = self.string(b, op, &p, ".str.cachecontrol", at) else { return cur };
            cur = b.value(&llvm::PtrAnnotation { ptr: cur, annotation: s, file_name: file, line, attr: null, res: ty, ..Default::default() }, at);
        }
        cur
    }

    /// 带 `cache_control` 的 `llvm.load` / `llvm.store`：改用注解过的指针，去掉该属性（上游 `LLVMLoadStoreToOCLPattern`）
    pub(super) fn load_store(&mut self, b: &mut Build<'_, '_>, o: OpId) -> bool {
        let ctx = &b.ssa.ctx().clone();
        let (load, idx) = if b.ssa.op(o).is::<llvm::LoadOp>() {
            (true, 0)
        } else if b.ssa.op(o).is::<llvm::StoreOp>() {
            (false, 1)
        } else {
            return false;
        };
        let Some(cc) = b.ssa.op(o).data().attr(b.ssa.ctx(), "cache_control").cloned() else { return false };
        let cc = Some(cc);
        let ptr = b.ssa.op(o).operands()[idx];
        let np = self.annotate(b, o, ptr, cc.as_ref(), load, At::Before(o));
        let mut m = b.ssa.op_mut(o);
        m.set_operand(idx, np);
        b.ssa.op_mut(o).edit(|op, ctx| op.remove_attr(ctx.sym("cache_control")));
        true
    }
}
