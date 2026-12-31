//! `ConvertAsyncToLlvm`（`convert-async-to-llvm`）：async 运行时 op 与协程 op 降成对 C 运行时 API 的调用与 LLVM 协程
//! 内建（上游 `AsyncToLLVM.cpp`）。
//!
//! - 类型：`!async.token` / `!async.group` / `!async.value<T>` / `!async.coro.handle` → `!llvm.ptr`，
//!   `!async.coro.id` / `!async.coro.state` → `!llvm.token`。函数签名、块参数、op 结果原地改类型（上游经类型转换器与
//!   `func` 签名转换得到同样的结果）。
//! - 模块末尾补上运行时 API 的 `func.func` 声明（`mlirAsyncRuntime*`，已有的不加）；用到 resume 时加
//!   `llvm.func @__resume`（`llvm.intr.coro.resume`）。
//! - 协程 op → `llvm.intr.coro.*`（`coro.begin` 用 `aligned_alloc` 分配帧，`coro.free` 后 `free`；`coro.suspend`
//!   → `llvm.intr.coro.suspend` 加 `llvm.switch`）；运行时 op → `func.call` 对应的 API（值的读写经
//!   `mlirAsyncRuntimeGetValueStorage` 拿到存储指针后 `llvm.load` / `llvm.store`）。

use crate::consts::{CtxBuild, Signature};
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId, Context, TypeTrait};
use mlirformat::dialects::{async_, builtin, func, llvm};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::{Cursor, SymbolOp, Table};

use super::to_runtime::module_body;
use crate::passes::conversions::LlvmTypes;
use crate::{Pass, PassError, PassRewriter};

const ADD_REF: &str = "mlirAsyncRuntimeAddRef";
const DROP_REF: &str = "mlirAsyncRuntimeDropRef";
const CREATE_TOKEN: &str = "mlirAsyncRuntimeCreateToken";
const CREATE_VALUE: &str = "mlirAsyncRuntimeCreateValue";
const CREATE_GROUP: &str = "mlirAsyncRuntimeCreateGroup";
const EMPLACE_TOKEN: &str = "mlirAsyncRuntimeEmplaceToken";
const EMPLACE_VALUE: &str = "mlirAsyncRuntimeEmplaceValue";
const SET_TOKEN_ERROR: &str = "mlirAsyncRuntimeSetTokenError";
const SET_VALUE_ERROR: &str = "mlirAsyncRuntimeSetValueError";
const IS_TOKEN_ERROR: &str = "mlirAsyncRuntimeIsTokenError";
const IS_VALUE_ERROR: &str = "mlirAsyncRuntimeIsValueError";
const IS_GROUP_ERROR: &str = "mlirAsyncRuntimeIsGroupError";
const AWAIT_TOKEN: &str = "mlirAsyncRuntimeAwaitToken";
const AWAIT_VALUE: &str = "mlirAsyncRuntimeAwaitValue";
const AWAIT_GROUP: &str = "mlirAsyncRuntimeAwaitAllInGroup";
const EXECUTE: &str = "mlirAsyncRuntimeExecute";
const GET_VALUE_STORAGE: &str = "mlirAsyncRuntimeGetValueStorage";
const ADD_TOKEN_TO_GROUP: &str = "mlirAsyncRuntimeAddTokenToGroup";
const AWAIT_TOKEN_AND_EXECUTE: &str = "mlirAsyncRuntimeAwaitTokenAndExecute";
const AWAIT_VALUE_AND_EXECUTE: &str = "mlirAsyncRuntimeAwaitValueAndExecute";
const AWAIT_ALL_AND_EXECUTE: &str = "mlirAsyncRuntimeAwaitAllInGroupAndExecute";
const GET_NUM_WORKER_THREADS: &str = "mlirAsyncRuntimGetNumWorkerThreads";
const RESUME: &str = "__resume";

/// async 值的种类
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Token,
    Value,
    Group,
}

fn kind(ctx: &Context, t: Ty) -> Option<Kind> {
    if async_::TokenType::of(t, ctx).is_some() {
        return Some(Kind::Token);
    }
    if async_::GroupType::of(t, ctx).is_some() {
        return Some(Kind::Group);
    }
    async_::ValueType::of(t, ctx).map(|_| Kind::Value)
}

fn ptr(ctx: &Context) -> Ty {
    llvm::LlvmPtr::default().ty(ctx)
}

/// 内建的 `token` 类型（上游 `mlir::TokenType`）
fn token(ctx: &Context) -> Ty {
    ctx.ty(TypeData::Token)
}

/// 上游 `AsyncRuntimeTypeConverter::convertAsyncTypes`
fn convert_async(ctx: &Context, t: Ty) -> Option<Ty> {
    if kind(ctx, t).is_some() || async_::CoroHandleType::of(t, ctx).is_some() {
        return Some(ptr(ctx));
    }
    (async_::CoroIdType::of(t, ctx).is_some() || async_::CoroStateType::of(t, ctx).is_some()).then(|| token(ctx))
}

/// `convert-async-to-llvm`
#[derive(Default)]
pub struct ConvertAsyncToLlvm;

impl ConvertAsyncToLlvm {
    pub fn new() -> Self {
        Self
    }
}

struct Conv {
    module: OpId,
    body: mlircontext::BlockId,
    types: LlvmTypes,
}

impl Conv {
    fn has_symbol(&self, ssa: &StaticSingleAssignment<'_>, name: &str) -> bool {
        let symbols = Table::<dyn SymbolOp>::symbols();
        ssa.block(self.body).ops().any(|o| symbols.symbol_name(ssa, o).is_some_and(|n| n == name))
    }

    /// 上游 `addAsyncRuntimeApiDeclarations`
    fn declare_api(&self, rw: &mut PassRewriter<'_, '_>) {
        let ctx = rw.ctx();
        let (p, i1, i64) = (ptr(ctx), Ty::I1, Ty::I64);
        let decls: [(&str, Vec<Ty>, Vec<Ty>); 22] = [
            (ADD_REF, alloc::vec![p, i64], alloc::vec![]),
            (DROP_REF, alloc::vec![p, i64], alloc::vec![]),
            (CREATE_TOKEN, alloc::vec![], alloc::vec![p]),
            (CREATE_VALUE, alloc::vec![i64], alloc::vec![p]),
            (CREATE_GROUP, alloc::vec![i64], alloc::vec![p]),
            (EMPLACE_TOKEN, alloc::vec![p], alloc::vec![]),
            (EMPLACE_VALUE, alloc::vec![p], alloc::vec![]),
            (SET_TOKEN_ERROR, alloc::vec![p], alloc::vec![]),
            (SET_VALUE_ERROR, alloc::vec![p], alloc::vec![]),
            (IS_TOKEN_ERROR, alloc::vec![p], alloc::vec![i1]),
            (IS_VALUE_ERROR, alloc::vec![p], alloc::vec![i1]),
            (IS_GROUP_ERROR, alloc::vec![p], alloc::vec![i1]),
            (AWAIT_TOKEN, alloc::vec![p], alloc::vec![]),
            (AWAIT_VALUE, alloc::vec![p], alloc::vec![]),
            (AWAIT_GROUP, alloc::vec![p], alloc::vec![]),
            (EXECUTE, alloc::vec![p, p], alloc::vec![]),
            (GET_VALUE_STORAGE, alloc::vec![p], alloc::vec![p]),
            (ADD_TOKEN_TO_GROUP, alloc::vec![p, p], alloc::vec![i64]),
            (AWAIT_TOKEN_AND_EXECUTE, alloc::vec![p, p, p], alloc::vec![]),
            (AWAIT_VALUE_AND_EXECUTE, alloc::vec![p, p, p], alloc::vec![]),
            (AWAIT_ALL_AND_EXECUTE, alloc::vec![p, p, p], alloc::vec![]),
            (GET_NUM_WORKER_THREADS, alloc::vec![], alloc::vec![Ty::INDEX]),
        ];
        for (name, inputs, results) in decls {
            if self.has_symbol(rw.ssa(), name) {
                continue;
            }
            rw.create_at(
                &func::FuncOp { sym_name: String::from(name), function_type: ctx.ty(TypeData::Function { inputs: inputs.into(), results: results.into() }), sym_visibility: Some(String::from("private")), ..Default::default() },
                At::End(self.body),
            );
        }
    }

    /// 上游 `addResumeFunction`
    fn resume_fn(&self, rw: &mut PassRewriter<'_, '_>) {
        let ctx = rw.ctx();
        if self.has_symbol(rw.ssa(), RESUME) {
            return;
        }
        let fty = Cursor::fixed_type(ctx, "!llvm.func<void (ptr)>");
        let f = rw.create_at(
            &llvm::LLVMFuncOp {
                sym_name: ctx.str_attr(RESUME),
                function_type: ctx.attr(AttrData::Type(fty)),
                sym_visibility: Some(ctx.str_attr("private")),
                ..Default::default()
            },
            At::End(self.body),
        );
        let r = rw.ssa().op(f).regions()[0];
        let entry = rw.add_block(r);
        let h = rw.add_arg(entry, ptr(ctx));
        rw.create_at(&llvm::CoroResumeOp { handle: h, ..Default::default() }, At::End(entry));
        rw.create_at(&llvm::ReturnOp::default(), At::End(entry));
    }

    /// `llvm.func @name : ty` 声明放到模块开头（上游 `lookupOrCreateFn`）
    fn llvm_decl(&self, rw: &mut PassRewriter<'_, '_>, name: &str, ty: &str) {
        let ctx = rw.ctx();
        if self.has_symbol(rw.ssa(), name) {
            return;
        }
        rw.create_at(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(name), function_type: ctx.attr(AttrData::Type(Cursor::fixed_type(ctx, ty))), ..Default::default() }, At::Start(self.body));
    }

    fn call(&self, rw: &mut PassRewriter<'_, '_>, callee: &str, operands: Vec<ValueId>, results: Vec<Ty>, at: At) -> OpId {
        let ctx = rw.ctx();
        rw.create_at(&func::Call { callee: ctx.symbol_ref(callee), operands, results, ..Default::default() }, at)
    }

    fn resume_ptr(&self, rw: &mut PassRewriter<'_, '_>, at: At) -> ValueId {
        let ctx = rw.ctx();
        self.resume_fn(rw);
        rw.new_value(&llvm::AddressOfOp { global_name: ctx.symbol_ref(RESUME), res: ptr(ctx), ..Default::default() }, at)
    }

    /// 走 LLVM 类型转换器的操作数（上游 `ConvertOpToLLVMPattern` 的 adaptor）：类型要变时接 `unrealized_conversion_cast`
    fn llvm_operand(&self, rw: &mut PassRewriter<'_, '_>, v: ValueId, at: At) -> ValueId {
        let ctx = rw.ctx();
        let ty = rw.ssa().value(v).ty();
        let conv = self.types.convert(ctx, ty);
        if conv == ty {
            return v;
        }
        rw.new_value(&builtin::UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![conv], ..Default::default() }, at)
    }

    /// 改写一个 op（上游各个 `*Lowering` / `*Conversion`）
    fn lower(&self, rw: &mut PassRewriter<'_, '_>, op: OpId) {
        let ctx = rw.ctx();
        let at = At::Before(op);
        let ty_of = |ssa: &StaticSingleAssignment<'_>, v: ValueId| kind(ctx, ssa.value(v).ty());
        if rw.ssa().op(op).is::<async_::CoroIdOp>() {
            let c0 = rw.llvm_const_bits(ctx, 32, 0, at);
            let null = rw.new_value(&llvm::ZeroOp { res: ptr(ctx), ..Default::default() }, at);
            let v = rw.new_value(&llvm::CoroIdOp { align: c0, promise: null, coroaddr: null, fnaddrs: null, res: token(ctx), ..Default::default() }, at);
            rw.replace(op, &[v]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::CoroBeginOp>() {
            let i64 = Ty::I64;
            let size = rw.new_value(&llvm::CoroSizeOp { res: i64, ..Default::default() }, at);
            let align = rw.new_value(&llvm::CoroAlignOp { res: i64, ..Default::default() }, at);
            let sum = rw.new_value(&llvm::AddOp { lhs: size, rhs: align, res: i64, ..Default::default() }, at);
            let one = rw.llvm_const_bits(ctx, 64, 1, at);
            let less = rw.new_value(&llvm::SubOp { lhs: sum, rhs: one, res: i64, ..Default::default() }, at);
            let zero = rw.llvm_const_bits(ctx, 64, 0, at);
            let neg = rw.new_value(&llvm::SubOp { lhs: zero, rhs: align, res: i64, ..Default::default() }, at);
            let rounded = rw.new_value(&llvm::AndOp { lhs: less, rhs: neg, res: i64, ..Default::default() }, at);
            self.llvm_decl(rw, "aligned_alloc", "!llvm.func<ptr (i64, i64)>");
            let alloc = rw.new_value(
                &llvm::CallOp { callee: Some(ctx.symbol_ref("aligned_alloc")), callee_operands: alloc::vec![align, rounded], op_bundle_sizes: ctx.dense_array::<usize>(32, &[]), result: alloc::vec![ptr(ctx)], ..Default::default() },
                at,
            );
            let v = rw.new_value(&llvm::CoroBeginOp { token: c.id, mem: alloc, res: ptr(ctx), ..Default::default() }, at);
            rw.replace(op, &[v]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::CoroFreeOp>() {
            let mem = rw.new_value(&llvm::CoroFreeOp { id: c.id, handle: c.handle, res: ptr(ctx), ..Default::default() }, at);
            self.llvm_decl(rw, "free", "!llvm.func<void (ptr)>");
            rw.create_at(&llvm::CallOp { callee: Some(ctx.symbol_ref("free")), callee_operands: alloc::vec![mem], op_bundle_sizes: ctx.dense_array::<usize>(32, &[]), ..Default::default() }, at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::CoroEndOp>() {
            let f = rw.llvm_const_bits(ctx, 1, 0, at);
            let none = rw.new_value(&llvm::NoneTokenOp { res: token(ctx), ..Default::default() }, at);
            rw.create_at(&llvm::CoroEndOp { handle: c.handle, unwind: f, retvals: none, res: Ty::I1, ..Default::default() }, at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::CoroSaveOp>() {
            let v = rw.new_value(&llvm::CoroSaveOp { handle: c.handle, res: token(ctx), ..Default::default() }, at);
            rw.replace(op, &[v]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::CoroSuspendOp>() {
            let f = rw.llvm_const_bits(ctx, 1, 0, at);
            let s = rw.new_value(&llvm::CoroSuspendOp { save: c.state, final_: f, res: mlircontext::Ty::I8, ..Default::default() }, at);
            let ext = rw.new_value(&llvm::SExtOp { arg: s, res: mlircontext::Ty::I32, ..Default::default() }, at);
            rw.create_at(
                &llvm::SwitchOp {
                    value: ext,
                    case_values: Some(ctx.attr(AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym("<[0, 1]>"), ty: Some(Cursor::fixed_type(ctx, "vector<2xi32>")) })),
                    case_operand_segments: ctx.dense_array::<usize>(32, &[0, 0]),
                    default_destination: c.suspend_dest,
                    case_destinations: alloc::vec![c.resume_dest, c.cleanup_dest],
                    ..Default::default()
                },
                at,
            );
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeCreateOp>() {
            // 新调用先保留 async 类型（后面的 op 还要按类型选 API），最后统一换成 `!llvm.ptr`
            if kind(ctx, c.result) == Some(Kind::Token) {
                let call = self.call(rw, CREATE_TOKEN, Vec::new(), alloc::vec![c.result], at);
                let r = rw.ssa().op(call).results()[0];
                rw.replace(op, &[r]);
            } else {
                // 值的字节数：`ptrtoint (gep null[1])`
                let inner = super::to_runtime::value_inner(ctx, c.result).unwrap_or(Ty::I8);
                let stored = self.types.convert(ctx, inner);
                let null = rw.new_value(&llvm::ZeroOp { res: ptr(ctx), ..Default::default() }, at);
                let gep = rw.new_value(
                    &llvm::GEPOp {
                        base: null,
                        raw_constant_indices: ctx.dense_array(32, &[1]),
                        elem_type: ctx.attr(AttrData::Type(stored)),
                        res: ptr(ctx),
                        ..Default::default()
                    },
                    at,
                );
                let size = rw.new_value(&llvm::PtrToIntOp { arg: gep, res: mlircontext::Ty::I64, ..Default::default() }, at);
                let call = self.call(rw, CREATE_VALUE, alloc::vec![size], alloc::vec![c.result], at);
                let r = rw.ssa().op(call).results()[0];
                rw.replace(op, &[r]);
            }
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeCreateGroupOp>() {
            let size = self.llvm_operand(rw, c.size, at);
            let call = self.call(rw, CREATE_GROUP, alloc::vec![size], alloc::vec![c.result], at);
            let r = rw.ssa().op(call).results()[0];
            rw.replace(op, &[r]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeSetAvailableOp>() {
            let f = if ty_of(rw.ssa(), c.operand) == Some(Kind::Token) { EMPLACE_TOKEN } else { EMPLACE_VALUE };
            self.call(rw, f, alloc::vec![c.operand], Vec::new(), at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeSetErrorOp>() {
            let f = if ty_of(rw.ssa(), c.operand) == Some(Kind::Token) { SET_TOKEN_ERROR } else { SET_VALUE_ERROR };
            self.call(rw, f, alloc::vec![c.operand], Vec::new(), at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeIsErrorOp>() {
            let f = match ty_of(rw.ssa(), c.operand) {
                Some(Kind::Token) => IS_TOKEN_ERROR,
                Some(Kind::Group) => IS_GROUP_ERROR,
                _ => IS_VALUE_ERROR,
            };
            let call = self.call(rw, f, alloc::vec![c.operand], alloc::vec![Ty::I1], at);
            let r = rw.ssa().op(call).results()[0];
            rw.replace(op, &[r]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeAwaitOp>() {
            let f = match ty_of(rw.ssa(), c.operand) {
                Some(Kind::Token) => AWAIT_TOKEN,
                Some(Kind::Group) => AWAIT_GROUP,
                _ => AWAIT_VALUE,
            };
            self.call(rw, f, alloc::vec![c.operand], Vec::new(), at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeAwaitAndResumeOp>() {
            let f = match ty_of(rw.ssa(), c.operand) {
                Some(Kind::Token) => AWAIT_TOKEN_AND_EXECUTE,
                Some(Kind::Group) => AWAIT_ALL_AND_EXECUTE,
                _ => AWAIT_VALUE_AND_EXECUTE,
            };
            let resume = self.resume_ptr(rw, at);
            self.call(rw, f, alloc::vec![c.operand, c.handle, resume], Vec::new(), at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeResumeOp>() {
            let resume = self.resume_ptr(rw, at);
            self.call(rw, EXECUTE, alloc::vec![c.handle, resume], Vec::new(), at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeStoreOp>() {
            let call = self.call(rw, GET_VALUE_STORAGE, alloc::vec![c.storage], alloc::vec![ptr(ctx)], at);
            let p = rw.ssa().op(call).results()[0];
            let value = self.llvm_operand(rw, c.value, at);
            rw.create_at(&llvm::StoreOp { value, addr: p, ..Default::default() }, at);
            rw.erase(op);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeLoadOp>() {
            let call = self.call(rw, GET_VALUE_STORAGE, alloc::vec![c.storage], alloc::vec![ptr(ctx)], at);
            let p = rw.ssa().op(call).results()[0];
            let ty = self.types.convert(ctx, c.result);
            let v = rw.new_value(&llvm::LoadOp { addr: p, res: ty, ..Default::default() }, at);
            rw.replace(op, &[v]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeAddToGroupOp>() {
            let call = self.call(rw, ADD_TOKEN_TO_GROUP, alloc::vec![c.operand, c.group], alloc::vec![Ty::I64], at);
            let r = rw.ssa().op(call).results()[0];
            let old = rw.ssa().op(op).results()[0];
            let v = if rw.ssa().value(old).has_uses() {
                // 结果原是 index：同上游的类型转换，接一个 unrealized_conversion_cast
                rw.new_value(&builtin::UnrealizedConversionCast { inputs: alloc::vec![r], outputs: alloc::vec![mlircontext::Ty::INDEX], ..Default::default() }, at)
            } else {
                r
            };
            rw.replace(op, &[v]);
        } else if rw.ssa().op(op).is::<async_::RuntimeNumWorkerThreadsOp>() {
            let call = self.call(rw, GET_NUM_WORKER_THREADS, Vec::new(), alloc::vec![Ty::INDEX], at);
            let r = rw.ssa().op(call).results()[0];
            rw.replace(op, &[r]);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeAddRefOp>() {
            self.ref_count(rw, op, ADD_REF, c.operand, c.count);
        } else if let Some(c) = rw.ssa().op(op).get::<async_::RuntimeDropRefOp>() {
            self.ref_count(rw, op, DROP_REF, c.operand, c.count);
        }
    }

    /// 上游 `RefCountingOpLowering`
    fn ref_count(&self, rw: &mut PassRewriter<'_, '_>, op: OpId, f: &str, operand: ValueId, count: Attr) {
        let ctx = rw.ctx();
        let at = At::Before(op);
        let c = rw.int_const(ctx, 64, ctx.attr_data(count).as_i64().unwrap_or(1), at);
        self.call(rw, f, alloc::vec![operand, c], Vec::new(), at);
        rw.erase(op);
    }

    /// 剩下的 async 类型原地换掉：块参数、op 结果、`func.func` 的签名
    fn retype(&self, rw: &mut PassRewriter<'_, '_>) {
        let ctx = rw.ctx();
        for o in rw.ssa().op(self.module).preorder().collect::<Vec<_>>() {
            for v in rw.ssa().op(o).results().to_vec() {
                if let Some(t) = convert_async(ctx, rw.ssa().value(v).ty()) {
                    rw.set_type(v, t);
                }
            }
            for r in rw.ssa().op(o).regions().to_vec() {
                for b in rw.ssa().region(r).blocks().to_vec() {
                    for a in rw.ssa().block(b).args().to_vec() {
                        if let Some(t) = convert_async(ctx, rw.ssa().value(a).ty()) {
                            rw.set_type(a, t);
                        }
                    }
                }
            }
            if let Some(mut f) = rw.ssa().op(o).get::<func::FuncOp>() {
                if let Some(t) = Signature::of(ctx, f.function_type) {
                    let conv = |ts: &[Ty]| ts.iter().map(|t| convert_async(ctx, *t).unwrap_or(*t)).collect::<Vec<_>>();
                    let nt = Signature { inputs: conv(&t.inputs), results: conv(&t.results) };
                    if nt.inputs != t.inputs || nt.results != t.results {
                        f.function_type = nt.ty(ctx);
                        assert!(rw.update(o, &f), "同一个 func.func");
                    }
                }
            }
        }
    }
}

impl<E: Executor + Sync> Pass<E> for ConvertAsyncToLlvm {
    fn name(&self) -> &str {
        "convert-async-to-llvm"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let Some(body) = module_body(rw.ssa(), root) else { return Ok(()) };
        let c = Conv { module: root, body, types: LlvmTypes::default() };
        c.declare_api(rw);
        for op in rw.ssa().op(root).preorder().collect::<Vec<_>>() {
            if rw.ssa().op(op).exists() {
                c.lower(rw, op);
            }
        }
        if let Some(o) = rw.ssa().op(root).preorder().find(|&o| rw.ssa().op(o).dialect() == "async") {
            return Err(PassError::new(Pass::<E>::name(self), alloc::format!("`{}` 没能转换", rw.ssa().op(o).name())).at(o));
        }
        c.retype(rw);
        Ok(())
    }
}
