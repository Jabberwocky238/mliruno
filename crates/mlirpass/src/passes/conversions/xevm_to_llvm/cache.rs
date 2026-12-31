//! 缓存控制注解（上游 `applyCacheControlAnnotation` / `annotatePtrWithCacheControl`）：
//! 指针依次套上 `llvm.intr.ptr.annotation`，注解串 `{6442:"<级>,<值>"}`（读）/ `{6443:...}`（写）放进
//! `llvm.metadata` 段的私有常量全局；同内容的全局复用。

use mlircontext::AttrTrait;
use mlircontext::TypeTrait;
use mlirformat::dialects::xevm;
use crate::consts::CtxBuild;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId, Ty, ValueId, Context};
use mlircontext::At;
use mlirformat::dialects::llvm;

use super::table_block;
use crate::PassRewriter;

/// 注解串全局的编号（同上游 `globalNameCounter`，这里按一次 pass 计）
#[derive(Default)]
pub(super) struct Annotator {
    next: usize,
}

/// 缓存控制注解的 (L1, L3) 控制值；缺省（`Use_Default`、没写）为 `None`
#[derive(Clone, Copy, Default)]
pub(super) struct Levels(Option<(i64, i64)>);

impl Levels {
    pub(super) fn load(cc: xevm::LoadCacheControl) -> Self {
        use xevm::LoadCacheControl as L;
        Self(Some(match cc {
            L::Use_Default => return Self(None),
            L::ir => (3, 3),
            L::L1uc_L2uc_L3uc | L::L1uc_L2c_L3uc => (0, 0),
            L::L1uc_L2uc_L3c | L::L1uc_L2c_L3c => (0, 1),
            L::L1c_L2uc_L3uc | L::L1c_L2c_L3uc => (1, 0),
            L::L1c_L2uc_L3c | L::L1c_L2c_L3c => (1, 1),
            L::L1s_L2uc_L3uc | L::L1s_L2c_L3uc => (2, 0),
            L::L1s_L2uc_L3c | L::L1s_L2c_L3c => (2, 1),
        }))
    }

    pub(super) fn store(cc: xevm::StoreCacheControl) -> Self {
        use xevm::StoreCacheControl as S;
        Self(Some(match cc {
            S::Use_Default => return Self(None),
            S::L1uc_L2uc_L3uc | S::L1uc_L2wb_L3uc => (0, 0),
            S::L1uc_L2uc_L3wb | S::L1uc_L2wb_L3wb => (0, 2),
            S::L1wt_L2uc_L3uc | S::L1wt_L2wb_L3uc => (1, 0),
            S::L1wt_L2uc_L3wb | S::L1wt_L2wb_L3wb => (1, 2),
            S::L1wb_L2uc_L3uc | S::L1wb_L2wb_L3uc => (2, 0),
            S::L1wb_L2uc_L3wb => (2, 2),
            S::L1s_L2uc_L3uc | S::L1s_L2wb_L3uc => (3, 0),
            S::L1s_L2uc_L3wb | S::L1s_L2wb_L3wb => (3, 2),
        }))
    }
}

fn ptr1(ctx: &Context) -> Ty {
    llvm::LlvmPtr { space: 1 }.ty(ctx)
}

impl Annotator {
    /// 指向内容为 `text`（末尾补 `\0`）的元数据串全局
    fn string(&mut self, rw: &mut PassRewriter<'_, '_>, op: OpId, text: &str, hint: &str, at: At) -> Option<ValueId> {
        let ctx = rw.ctx();
        let top = table_block(rw.ssa(), op)?;
        let mut full = String::from(text);
        full.push('\0');
        let found = rw.ssa().block(top).ops().find_map(|g| {
            let g = rw.ssa().op(g).get::<llvm::GlobalOp>()?;
            let meta = matches!(g.section.map(|x| ctx.attr_data(x)), Some(AttrData::Str { text: lit, .. }) if ctx.sym_str(*lit) == "llvm.metadata");
            let same = matches!(g.value.map(|x| ctx.attr_data(x)), Some(AttrData::Str { text: lit, .. }) if ctx.sym_str(*lit) == full);
            (meta && same).then(|| g.sym_name.clone())
        });
        let name = match found {
            Some(n) => n,
            None => {
                let name = format!("{hint}.{}", self.next);
                self.next += 1;
                let g = llvm::GlobalOp {
                    global_type: llvm::LlvmArray { len: full.len() as u64, elem: Ty::I8 }.ty(ctx),
                    constant: true,
                    sym_name: name.clone(),
                    linkage: mlirformat::Linkage::Private,
                    value: Some(ctx.str_attr(&full)),
                    alignment: Some(ctx.attr(AttrData::int(1.into(), Some(Ty::I64)))),
                    addr_space: Some(ctx.attr(AttrData::int(1.into(), Some(Ty::I32)))),
                    unnamed_addr: Some(llvm::UnnamedAddr::UnnamedAddr),
                    section: Some(ctx.str_attr("llvm.metadata")),
                    ..Default::default()
                };
                rw.create_at(&g, At::Start(top));
                name
            }
        };
        Some(rw.new_value(&llvm::AddressOfOp { global_name: ctx.symbol_ref(&name), res: ptr1(ctx), ..Default::default() }, at))
    }

    /// 按缓存控制 `cc` 给 `ptr` 套注解；无须注解时原样返回
    pub(super) fn annotate(&mut self, rw: &mut PassRewriter<'_, '_>, op: OpId, ptr: ValueId, cc: Levels, load: bool, at: At) -> ValueId {
        let ctx = rw.ctx();
        let Some((l1, l3)) = cc.0 else { return ptr };
        let key = if load { 6442 } else { 6443 };
        let mut payloads: Vec<String> = Vec::new();
        for p in [format!("{{{key}:\"0,{l1}\"}}"), format!("{{{key}:\"1,{l3}\"}}")] {
            if !payloads.contains(&p) {
                payloads.push(p);
            }
        }
        let Some(file) = self.string(rw, op, "", ".str.file", at) else { return ptr };
        let line = rw.llvm_const_bits(ctx, 32, 0, at);
        let null = rw.new_value(&llvm::ZeroOp { res: ptr1(ctx), ..Default::default() }, at);
        let ty = rw.ty_of(ptr);
        let mut cur = ptr;
        for p in payloads {
            let Some(s) = self.string(rw, op, &p, ".str.cachecontrol", at) else { return cur };
            cur = rw.new_value(&llvm::PtrAnnotation { ptr: cur, annotation: s, file_name: file, line, attr: null, res: ty, ..Default::default() }, at);
        }
        cur
    }

    /// 带 `cache_control` 的 `llvm.load` / `llvm.store`：改用注解过的指针，去掉该属性（上游 `LLVMLoadStoreToOCLPattern`）
    pub(super) fn load_store(&mut self, rw: &mut PassRewriter<'_, '_>, o: OpId) -> bool {
        let ctx = rw.ctx();
        let (load, idx) = if rw.ssa().op(o).is::<llvm::LoadOp>() {
            (true, 0)
        } else if rw.ssa().op(o).is::<llvm::StoreOp>() {
            (false, 1)
        } else {
            return false;
        };
        let Some(cc) = rw.ssa().op(o).data().attr(rw.ctx(), "cache_control") else { return false };
        let cc = if load { xevm::LoadCacheControl::of(cc, ctx).map_or_else(Levels::default, Levels::load) } else { xevm::StoreCacheControl::of(cc, ctx).map_or_else(Levels::default, Levels::store) };
        let ptr = rw.ssa().op(o).operands()[idx];
        let np = self.annotate(rw, o, ptr, cc, load, At::Before(o));
        rw.set_operand(o, idx, np);
        rw.edit_op(o, |op, ctx| op.remove_attr(ctx.sym("cache_control")));
        true
    }
}
