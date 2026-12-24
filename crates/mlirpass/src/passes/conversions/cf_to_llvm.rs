//! `CfToLlvm`：cf 方言 → llvm 方言（对应 MLIR 的 `-convert-cf-to-llvm`）。
//!
//! - 先把各跳转的后继块的参数改成转换后的类型（[`LlvmTypes`]），还没转换的使用者经转换拿回原类型；
//! - `cf.br` / `cf.cond_br` / `cf.switch` → `llvm.br` / `llvm.cond_br` / `llvm.switch`，传给后继的值转成新类型；
//! - `cf.assert`：同 MLIR 的 `AssertOpLowering`——在 assert 处拆块，`llvm.cond_br %c, ^继续, ^失败`；`^失败` 里
//!   把消息（`\0` 结尾的 `!llvm.array<N x i8>` 私有常量全局 `@assert_msg*`）经 `llvm.call @puts` 打出来，
//!   再 `llvm.call @abort` 与 `llvm.unreachable`；模块里没有 `puts` / `abort` 时补上声明。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`Split::run_with`]）。任务里取消息地址的
//! `llvm.mlir.addressof` 先指向占位名，连同消息交回；外层（模块）统一起不重名的全局名、建全局与声明，
//! 再把各 `addressof` 换成真名——任务之间不共享可变状态，不用锁。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attribute, BlockId, Extended, OpId, RegionId, Str, Type, ValueId};
use mlirformat::dialects::{cf, llvm};
use mlirformat::{At, SsaCfg};

use super::{Build, LlvmTypes, Split};
use crate::{Pass, PassCx, PassError};

/// cf → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct CfToLlvm {
    types: LlvmTypes,
}

impl CfToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types }
    }
}

impl Pass for CfToLlvm {
    fn name(&self) -> &str {
        "convert-cf-to-llvm"
    }

    /// 要往模块里加声明 / 全局，须在模块上跑（同 mlir-opt 的隐式 module）
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let name = self.name();
        let sites = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId], kids: Vec<Sites>| {
            let mut sites: Sites = kids.into_iter().flatten().collect();
            sites.extend(self.work(name, cx, ssa, root, skip)?);
            Ok(sites)
        })?;
        self.messages(cx, ssa, op, sites);
        Ok(())
    }
}

impl CfToLlvm {
    /// 一个任务：转换 `root` 内部（`skip` 的内部除外）的 cf op，交回各 assert 的消息地址与消息
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<Sites, PassError> {
        let mut sites = Sites::new();
        let before = super::casts_before(ssa, root, skip);
        // 不可达块里的不转（同 MLIR：转换驱动只走可达块）
        let mut live = Reachable::default();
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).name().starts_with("cf.") && live.has(ssa, o)).collect();
        let mut b = Build::new(ssa, cx.dialects()).keep_old_casts(&before);
        // 后继块的参数先换类型
        let mut dests: Vec<BlockId> = ops.iter().flat_map(|&o| b.ssa.op(o).successors().to_vec()).collect();
        dests.sort_unstable();
        dests.dedup();
        for d in dests {
            for a in b.ssa.block(d).args().to_vec() {
                let to = self.types.convert(b.ssa.value(a).ty());
                b.retype_arg(a, to);
            }
        }
        for o in ops {
            let at = At::Before(o);
            if let Some(x) = b.ssa.op(o).get::<cf::Br>() {
                let dest_operands = self.pass_to(&mut b, x.dest, &x.dest_operands, at);
                b.op(&llvm::BrOp { dest: x.dest, dest_operands, ..Default::default() }, at);
            } else if let Some(x) = b.ssa.op(o).get::<cf::CondBr>() {
                let true_dest_operands = self.pass_to(&mut b, x.true_dest, &x.true_dest_operands, at);
                let false_dest_operands = self.pass_to(&mut b, x.false_dest, &x.false_dest_operands, at);
                b.op(
                    &llvm::CondBrOp {
                        condition: x.condition,
                        true_dest: x.true_dest,
                        true_dest_operands,
                        false_dest: x.false_dest,
                        false_dest_operands,
                        branch_weights: x.branch_weights.clone(),
                        ..Default::default()
                    },
                    at,
                );
            } else if let Some(x) = b.ssa.op(o).get::<cf::Switch>() {
                self.switch(&mut b, &x, at);
            } else if let Some(x) = b.ssa.op(o).get::<cf::Assert>() {
                sites.push(self.assert(&mut b, o, x.arg, x.msg));
                continue;
            } else {
                continue;
            }
            b.ssa.op_mut(o).erase();
        }
        // 同 MLIR：部分转换、cf 不是非法方言，没转的（不可达块里的）原样留着
        let _ = pass;
        super::drop_dead_casts(ssa, root, skip, &before);
        Ok(sites)
    }

    /// 传给块 `dest` 的值转成它（已换过类型的）参数的类型
    fn pass_to(&self, b: &mut Build<'_, '_>, dest: BlockId, vs: &[ValueId], at: At) -> Vec<ValueId> {
        let args = b.ssa.block(dest).args().to_vec();
        vs.iter()
            .zip(args)
            .map(|(&v, a)| {
                let ty = b.ty(a);
                b.cast_to(v, &ty, at)
            })
            .collect()
    }

    fn switch(&self, b: &mut Build<'_, '_>, x: &cf::Switch, at: At) {
        let flag_ty = self.types.convert(b.ssa.value(x.flag).ty());
        let value = b.cast_to(x.flag, &flag_ty, at);
        let default_operands = self.pass_to(b, x.default_destination, &x.default_operands, at);
        let sizes = x.case_operand_segments.ints().unwrap_or_default();
        let mut case_operands = Vec::with_capacity(x.case_operands.len());
        let mut k = 0usize;
        for (i, &d) in x.case_destinations.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            case_operands.extend(self.pass_to(b, d, &x.case_operands[k..k + n], at));
            k += n;
        }
        // 分支值的元素类型跟着换（`vector<Nxindex>` → `vector<Nxi64>`）
        let case_values = x.case_values.as_ref().map(|a| match a {
            Attribute::Builtin { name, body, ty } => Attribute::Builtin {
                name: name.clone(),
                body: body.clone(),
                ty: ty.as_ref().map(|t| self.types.convert(t)),
            },
            a => a.clone(),
        });
        b.op(
            &llvm::SwitchOp {
                value,
                default_operands,
                case_operands,
                case_values,
                case_operand_segments: x.case_operand_segments.clone(),
                default_destination: x.default_destination,
                case_destinations: x.case_destinations.clone(),
                ..Default::default()
            },
            at,
        );
    }
}

/// 各 assert 交回的（取消息地址的 `addressof`，消息）
type Sites = Vec<(OpId, String)>;

/// 消息全局名的前缀（同 MLIR）
const MSG: &str = "assert_msg";

impl CfToLlvm {
    /// `cf.assert %c, "msg"`：从它这里拆块，`llvm.cond_br %c, ^ok, ^fail`；`^fail` 里 puts(msg) + abort + unreachable。
    /// 消息地址先指向占位名，交回给外层定名
    fn assert(&self, b: &mut Build<'_, '_>, op: OpId, cond: ValueId, msg: String) -> (OpId, String) {
        let pre = b.ssa.op(op).parent_block().expect("op 在块里");
        let region = b.ssa.block(pre).parent().expect("块在 region 里");
        let ok = match b.ssa.op(op).next() {
            Some(n) => b.ssa.op_mut(n).split_block(),
            None => {
                let i = b.index_of(pre) + 1;
                b.ssa.region_mut(region).insert_block(i)
            }
        };
        let i = b.index_of(ok) + 1;
        let fail = b.ssa.region_mut(region).insert_block(i);
        let at = At::End(fail);
        let ptr = self.types.ptr();
        let h_res = b.ssa.interners().legacy_ty(&ptr);
        let addr = b.op(&llvm::AddressOfOp { global_name: symbol(MSG), res: h_res, ..Default::default() }, at);
        let base = b.ssa.op(addr).result(0);
        let h_res = b.ssa.interners().legacy_ty(&ptr);
        let gep = b.value(
            &llvm::GEPOp {
                base,
                raw_constant_indices: Attribute::dense_array(32, &[0]),
                elem_type: Attribute::Type(msg_type(&msg)),
                res: h_res,
                ..Default::default()
            },
            at,
        );
        call(b, "puts", alloc::vec![gep], at);
        call(b, "abort", Vec::new(), at);
        b.op(&llvm::UnreachableOp::default(), at);
        b.op(&llvm::CondBrOp { condition: cond, true_dest: ok, false_dest: fail, ..Default::default() }, At::Before(op));
        b.ssa.op_mut(op).erase();
        (addr, msg)
    }

    /// 外层：各消息按所在的最近 `builtin.module`（没有就是 `root`）分组，分别放进那个模块（同 MLIR
    /// `getParentOfType<ModuleOp>`）
    fn messages(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, sites: Sites) {
        let mut groups: Vec<(OpId, Sites)> = Vec::new();
        for (addr, msg) in sites {
            let m = ssa.op(addr).ancestors().find(|&p| ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>()).unwrap_or(root);
            match groups.iter_mut().find(|(g, _)| *g == m) {
                Some((_, v)) => v.push((addr, msg)),
                None => groups.push((m, alloc::vec![(addr, msg)])),
            }
        }
        for (m, sites) in groups {
            self.messages_in(cx, ssa, m, sites);
        }
    }

    /// 模块 `root` 里：各消息建私有常量全局（名字不与已有符号重复），`addressof` 换成真名；补 `puts` / `abort` 声明
    fn messages_in(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, sites: Sites) {
        if sites.is_empty() {
            return;
        }
        let Some(&r) = ssa.op(root).regions().first() else { return };
        let Some(&top) = ssa.region(r).blocks().first() else { return };
        let mut taken: Vec<String> = ssa
            .block(top)
            .ops()
            .filter_map(|o| match ssa.op(o).data().attr(ssa.interners(), "sym_name")? {
                Attribute::Str { lit, .. } => Some(String::from(&**lit)),
                _ => None,
            })
            .collect();
        let has = |taken: &[String], n: &str| taken.iter().any(|t| t == n);
        let need_puts = !has(&taken, "puts");
        let need_abort = !has(&taken, "abort");
        let mut b = Build::new(ssa, cx.dialects());
        let mut counter = 0usize;
        for (addr, msg) in sites {
            let mut name = String::from(MSG);
            while has(&taken, &name) {
                name = alloc::format!("{MSG}_{counter}");
                counter += 1;
            }
            taken.push(name.clone());
            let mut bytes: Vec<String> = msg.bytes().map(|c| alloc::format!("{c}")).collect();
            bytes.push(String::from("0"));
            let global_type = msg_type(&msg);
            let data_ty = mlirformat::Cursor::fixed_type(&alloc::format!("tensor<{}xi8>", bytes.len()));
            b.op(
                &llvm::GlobalOp {
                    global_type,
                    constant: true,
                    sym_name: name.clone(),
                    linkage: Attribute::Extended {
                        ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<private>")), params: Vec::new() }),
                        ty: None,
                    },
                    value: Some(Attribute::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<[{}]>", bytes.join(", "))), ty: Some(data_ty) }),
                    ..Default::default()
                },
                At::Start(top),
            );
            let old = b.ssa.op(addr).result(0);
            let h_res = b.ssa.interners().legacy_ty(&self.types.ptr());
            let v = b.value(&llvm::AddressOfOp { global_name: symbol(&name), res: h_res, ..Default::default() }, At::Before(addr));
            b.ssa.value_mut(old).replace_all_uses(v);
            b.ssa.op_mut(addr).erase();
        }
        let t = self.types;
        if need_puts {
            let ty = t.func_type(&[t.ptr()], &[]);
            b.op(&llvm::LLVMFuncOp { sym_name: Attribute::Str { lit: Str::from("puts"), ty: None }, function_type: Attribute::Type(ty), ..Default::default() }, At::Start(top));
        }
        if need_abort {
            let ty = t.func_type(&[], &[]);
            b.op(&llvm::LLVMFuncOp { sym_name: Attribute::Str { lit: Str::from("abort"), ty: None }, function_type: Attribute::Type(ty), ..Default::default() }, At::Start(top));
        }
    }
}

/// 消息全局的类型：`!llvm.array<(字节数 + 1) x i8>`
fn msg_type(msg: &str) -> Type<'static> {
    mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.array<{} x i8>", msg.len() + 1))
}

fn symbol(name: &str) -> Attribute<'static> {
    Attribute::SymbolRef(alloc::vec![Str::from(String::from(name))])
}

/// `llvm.call @callee(args)`，无结果
fn call(b: &mut Build<'_, '_>, callee: &str, callee_operands: Vec<ValueId>, at: At) {
    b.op(
        &llvm::CallOp {
            callee_operands,
            callee: Some(symbol(callee)),
            op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
            ..Default::default()
        },
        at,
    );
}

/// 各 region 里从入口块走得到的块（按 region 算一次、记下）
#[derive(Default)]
struct Reachable {
    done: alloc::collections::BTreeSet<RegionId>,
    blocks: alloc::collections::BTreeSet<BlockId>,
}

impl Reachable {
    /// `op` 所在的块走得到
    fn has(&mut self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        let Some(blk) = ssa.op(op).parent_block() else { return true };
        let Some(r) = ssa.block(blk).parent() else { return true };
        if self.done.insert(r)
            && let Some(&entry) = ssa.region(r).blocks().first()
        {
            let mut work = alloc::vec![entry];
            self.blocks.insert(entry);
            while let Some(b) = work.pop() {
                let Some(t) = ssa.block(b).last_op() else { continue };
                for &s in ssa.op(t).successors() {
                    if self.blocks.insert(s) {
                        work.push(s);
                    }
                }
            }
        }
        self.blocks.contains(&blk)
    }
}
