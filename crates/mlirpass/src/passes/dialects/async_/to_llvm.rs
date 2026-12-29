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

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Sym, Ty, ValueId};
use mlirformat::dialects::{arith, async_, builtin, func, llvm};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::{Cursor, SymbolOp, Table};

use super::to_runtime::module_body;
use crate::passes::conversions::{Build, LlvmTypes};
use crate::{Pass, PassCx, PassError};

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

fn kind(t: Ty) -> Option<Kind> {
    let TypeData::Extended(e) = t else { return None };
    match &*e.name {
        "async.token" => Some(Kind::Token),
        "async.value" => Some(Kind::Value),
        "async.group" => Some(Kind::Group),
        _ => None,
    }
}

fn ptr() -> Ty {
    Cursor::fixed_type("!llvm.ptr")
}

/// 内建的 `token` 类型（上游 `mlir::TokenType`）
fn token() -> Ty {
    TypeData::Token
}

/// 上游 `AsyncRuntimeTypeConverter::convertAsyncTypes`
fn convert_async(t: Ty) -> Option<Ty> {
    let TypeData::Extended(e) = t else { return None };
    match &*e.name {
        "async.token" | "async.group" | "async.value" | "async.coro.handle" => Some(ptr()),
        "async.coro.id" | "async.coro.state" => Some(token()),
        _ => None,
    }
}

fn sym(name: &str) -> Attr {
    AttrData::SymbolRef(alloc::vec![Str::from(String::from(name))])
}

/// `convert-async-to-llvm`
#[derive(Default)]
pub struct ConvertAsyncToLlvm;

impl ConvertAsyncToLlvm {
    pub fn new() -> Self {
        Self
    }
}

struct Conv<'c> {
    cx: PassCx<'c>,
    module: OpId,
    body: mlircontext::BlockId,
    types: LlvmTypes,
}

impl<'c> Conv<'c> {
    fn b<'s, 'a>(&self, ssa: &'s mut StaticSingleAssignment<'_>) -> Build<'s, 'a>
    where
        'c: 's,
    {
        Build::new(ssa, self.cx.dialects())
    }

    fn has_symbol(&self, ssa: &StaticSingleAssignment<'_>, name: &str) -> bool {
        let symbols = Table::<dyn SymbolOp>::symbols();
        ssa.block(self.body).ops().any(|o| symbols.symbol_name(ssa.op(o)).is_some_and(|n| n == name))
    }

    /// 上游 `addAsyncRuntimeApiDeclarations`
    fn declare_api(&self, ssa: &mut StaticSingleAssignment<'_>) {
        let (p, i1, i64) = (ptr(), Ty::I1, Ty::I64);
        let decls: [(&str, Vec<Ty>, Vec<Ty>); 22] = [
            (ADD_REF, alloc::vec![p.clone(), i64.clone()], alloc::vec![]),
            (DROP_REF, alloc::vec![p.clone(), i64.clone()], alloc::vec![]),
            (CREATE_TOKEN, alloc::vec![], alloc::vec![p.clone()]),
            (CREATE_VALUE, alloc::vec![i64.clone()], alloc::vec![p.clone()]),
            (CREATE_GROUP, alloc::vec![i64.clone()], alloc::vec![p.clone()]),
            (EMPLACE_TOKEN, alloc::vec![p.clone()], alloc::vec![]),
            (EMPLACE_VALUE, alloc::vec![p.clone()], alloc::vec![]),
            (SET_TOKEN_ERROR, alloc::vec![p.clone()], alloc::vec![]),
            (SET_VALUE_ERROR, alloc::vec![p.clone()], alloc::vec![]),
            (IS_TOKEN_ERROR, alloc::vec![p.clone()], alloc::vec![i1.clone()]),
            (IS_VALUE_ERROR, alloc::vec![p.clone()], alloc::vec![i1.clone()]),
            (IS_GROUP_ERROR, alloc::vec![p.clone()], alloc::vec![i1.clone()]),
            (AWAIT_TOKEN, alloc::vec![p.clone()], alloc::vec![]),
            (AWAIT_VALUE, alloc::vec![p.clone()], alloc::vec![]),
            (AWAIT_GROUP, alloc::vec![p.clone()], alloc::vec![]),
            (EXECUTE, alloc::vec![p.clone(), p.clone()], alloc::vec![]),
            (GET_VALUE_STORAGE, alloc::vec![p.clone()], alloc::vec![p.clone()]),
            (ADD_TOKEN_TO_GROUP, alloc::vec![p.clone(), p.clone()], alloc::vec![i64.clone()]),
            (AWAIT_TOKEN_AND_EXECUTE, alloc::vec![p.clone(), p.clone(), p.clone()], alloc::vec![]),
            (AWAIT_VALUE_AND_EXECUTE, alloc::vec![p.clone(), p.clone(), p.clone()], alloc::vec![]),
            (AWAIT_ALL_AND_EXECUTE, alloc::vec![p.clone(), p.clone(), p.clone()], alloc::vec![]),
            (GET_NUM_WORKER_THREADS, alloc::vec![], alloc::vec![Ty::INDEX]),
        ];
        for (name, inputs, results) in decls {
            if self.has_symbol(ssa, name) {
                continue;
            }
            self.b(ssa).op(
                &func::FuncOp { sym_name: String::from(name), function_type: TypeData::Function(Box::new(FunctionType { inputs, results })), sym_visibility: Some(String::from("private")), ..Default::default() },
                At::End(self.body),
            );
        }
    }

    /// 上游 `addResumeFunction`
    fn resume_fn(&self, ssa: &mut StaticSingleAssignment<'_>) {
        if self.has_symbol(ssa, RESUME) {
            return;
        }
        let fty = Cursor::fixed_type("!llvm.func<void (ptr)>");
        let f = self.b(ssa).op(
            &llvm::LLVMFuncOp {
                sym_name: AttrData::Str { lit: Str::from(RESUME), ty: None },
                function_type: AttrData::Type(fty),
                sym_visibility: Some(AttrData::Str { lit: Str::from("private"), ty: None }),
                ..Default::default()
            },
            At::End(self.body),
        );
        let r = ssa.op(f).regions()[0];
        let entry = ssa.region_mut(r).add_block();
        let h_ty = ssa.cfg().interners().legacy_ty(&ptr());
        let h = ssa.block_mut(entry).add_arg(h_ty, None);
        let mut b = self.b(ssa);
        b.op(&llvm::CoroResumeOp { handle: h, ..Default::default() }, At::End(entry));
        b.op(&llvm::ReturnOp::default(), At::End(entry));
    }

    /// `llvm.func @name : ty` 声明放到模块开头（上游 `lookupOrCreateFn`）
    fn llvm_decl(&self, ssa: &mut StaticSingleAssignment<'_>, name: &str, ty: &str) {
        if self.has_symbol(ssa, name) {
            return;
        }
        self.b(ssa).op(&llvm::LLVMFuncOp { sym_name: AttrData::Str { lit: Str::from(String::from(name)), ty: None }, function_type: AttrData::Type(Cursor::fixed_type(ty)), ..Default::default() }, At::Start(self.body));
    }

    fn call(&self, ssa: &mut StaticSingleAssignment<'_>, callee: &str, operands: Vec<ValueId>, results: Vec<Ty>, at: At) -> OpId {
        let results = results.iter().map(|t| ssa.cfg().interners().legacy_ty(t)).collect();
        self.b(ssa).op(&func::Call { callee: sym(callee), operands, results, ..Default::default() }, at)
    }

    fn llvm_const(&self, ssa: &mut StaticSingleAssignment<'_>, value: Attr, res: Ty, at: At) -> ValueId {
        let h4 = ssa.cfg().interners().legacy_ty(&res);
        self.b(ssa).value(&llvm::ConstantOp { value, res: h4, ..Default::default() }, at)
    }

    fn resume_ptr(&self, ssa: &mut StaticSingleAssignment<'_>, at: At) -> ValueId {
        self.resume_fn(ssa);
        let h3 = ssa.cfg().interners().legacy_ty(&ptr());
        self.b(ssa).value(&llvm::AddressOfOp { global_name: sym(RESUME), res: h3, ..Default::default() }, at)
    }

    /// 走 LLVM 类型转换器的操作数（上游 `ConvertOpToLLVMPattern` 的 adaptor）：类型要变时接 `unrealized_conversion_cast`
    fn llvm_operand(&self, ssa: &mut StaticSingleAssignment<'_>, v: ValueId, at: At) -> ValueId {
        let ty = ssa.value(v).ty();
        let conv = self.types.convert(ty);
        if conv == *ty {
            return v;
        }
        let h2 = ssa.cfg().interners().legacy_ty(&conv);
        self.b(ssa).value(&builtin::UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![h2], ..Default::default() }, at)
    }

    /// 用 `v` 顶替 `op` 唯一的结果并删掉 `op`
    fn replace(ssa: &mut StaticSingleAssignment<'_>, op: OpId, vs: &[ValueId]) {
        ssa.op_mut(op).replace(vs);
    }

    /// 改写一个 op（上游各个 `*Lowering` / `*Conversion`）
    fn lower(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
        let at = At::Before(op);
        let ty_of = |ssa: &StaticSingleAssignment<'_>, v: ValueId| kind(ssa.value(v).ty());
        if ssa.op(op).is::<async_::CoroIdOp>() {
            let c0 = self.llvm_const(ssa, Attribute::of_int(0, Ty::I32), Ty::I32, at);
            let h2 = ssa.cfg().interners().legacy_ty(&ptr());
            let null = self.b(ssa).value(&llvm::ZeroOp { res: h2, ..Default::default() }, at);
            let h_res = ssa.cfg().interners().legacy_ty(&token());
            let v = self.b(ssa).value(&llvm::CoroIdOp { align: c0, promise: null, coroaddr: null, fnaddrs: null, res: h_res, ..Default::default() }, at);
            Self::replace(ssa, op, &[v]);
        } else if let Some(c) = ssa.op(op).get::<async_::CoroBeginOp>() {
            let i64 = Ty::I64;
            let mut b = self.b(ssa);
            let h_res = b.ssa.cfg().interners().legacy_ty(&i64);
            let size = b.value(&llvm::CoroSizeOp { res: h_res, ..Default::default() }, at);
            let h_res = b.ssa.cfg().interners().legacy_ty(&i64);
            let align = b.value(&llvm::CoroAlignOp { res: h_res, ..Default::default() }, at);
            let h_res = b.ssa.cfg().interners().legacy_ty(&i64);
            let sum = b.value(&llvm::AddOp { lhs: size, rhs: align, res: h_res, ..Default::default() }, at);
            let one = self.llvm_const(ssa, Attribute::of_int(1, i64.clone()), i64.clone(), at);
            let h_res = ssa.cfg().interners().legacy_ty(&i64);
            let less = self.b(ssa).value(&llvm::SubOp { lhs: sum, rhs: one, res: h_res, ..Default::default() }, at);
            let zero = self.llvm_const(ssa, Attribute::of_int(0, i64.clone()), i64.clone(), at);
            let h_res = ssa.cfg().interners().legacy_ty(&i64);
            let neg = self.b(ssa).value(&llvm::SubOp { lhs: zero, rhs: align, res: h_res, ..Default::default() }, at);
            let h_res = ssa.cfg().interners().legacy_ty(&i64);
            let rounded = self.b(ssa).value(&llvm::AndOp { lhs: less, rhs: neg, res: h_res, ..Default::default() }, at);
            self.llvm_decl(ssa, "aligned_alloc", "!llvm.func<ptr (i64, i64)>");
            let h_ptr = ssa.cfg().interners().legacy_ty(&ptr());
            let alloc = self.b(ssa).value(
                &llvm::CallOp { callee: Some(sym("aligned_alloc")), callee_operands: alloc::vec![align, rounded], op_bundle_sizes: Attribute::dense_i32::<usize>(&[]), result: alloc::vec![h_ptr], ..Default::default() },
                at,
            );
            let h_res = ssa.cfg().interners().legacy_ty(&ptr());
            let v = self.b(ssa).value(&llvm::CoroBeginOp { token: c.id, mem: alloc, res: h_res, ..Default::default() }, at);
            Self::replace(ssa, op, &[v]);
        } else if let Some(c) = ssa.op(op).get::<async_::CoroFreeOp>() {
            let h_res = ssa.cfg().interners().legacy_ty(&ptr());
            let mem = self.b(ssa).value(&llvm::CoroFreeOp { id: c.id, handle: c.handle, res: h_res, ..Default::default() }, at);
            self.llvm_decl(ssa, "free", "!llvm.func<void (ptr)>");
            self.b(ssa).op(&llvm::CallOp { callee: Some(sym("free")), callee_operands: alloc::vec![mem], op_bundle_sizes: Attribute::dense_i32::<usize>(&[]), ..Default::default() }, at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::CoroEndOp>() {
            let f = self.llvm_const(ssa, AttrData::Bool(false), Ty::I1, at);
            let h_res = ssa.cfg().interners().legacy_ty(&token());
            let none = self.b(ssa).value(&llvm::NoneTokenOp { res: h_res, ..Default::default() }, at);
            self.b(ssa).op(&llvm::CoroEndOp { handle: c.handle, unwind: f, retvals: none, res: Ty::I1, ..Default::default() }, at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::CoroSaveOp>() {
            let h_res = ssa.cfg().interners().legacy_ty(&token());
            let v = self.b(ssa).value(&llvm::CoroSaveOp { handle: c.handle, res: h_res, ..Default::default() }, at);
            Self::replace(ssa, op, &[v]);
        } else if let Some(c) = ssa.op(op).get::<async_::CoroSuspendOp>() {
            let f = self.llvm_const(ssa, AttrData::Bool(false), Ty::I1, at);
            let s = self.b(ssa).value(&llvm::CoroSuspendOp { save: c.state, final_: f, res: mlircontext::Ty::I8, ..Default::default() }, at);
            let ext = self.b(ssa).value(&llvm::SExtOp { arg: s, res: mlircontext::Ty::I32, ..Default::default() }, at);
            self.b(ssa).op(
                &llvm::SwitchOp {
                    value: ext,
                    case_values: Some(AttrData::Builtin { name: "dense".into(), body: "<[0, 1]>".into(), ty: Some(Cursor::fixed_type("vector<2xi32>")) }),
                    case_operand_segments: Attribute::dense_i32::<usize>(&[0, 0]),
                    default_destination: c.suspend_dest,
                    case_destinations: alloc::vec![c.resume_dest, c.cleanup_dest],
                    ..Default::default()
                },
                at,
            );
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeCreateOp>() {
            // 新调用先保留 async 类型（后面的 op 还要按类型选 API），最后统一换成 `!llvm.ptr`
            if kind(ssa.cfg().interners().legacy_type(c.result)) == Some(Kind::Token) {
                let call = self.call(ssa, CREATE_TOKEN, Vec::new(), alloc::vec![ssa.cfg().interners().legacy_type(c.result).clone()], at);
                let r = ssa.op(call).result(0);
                Self::replace(ssa, op, &[r]);
            } else {
                // 值的字节数：`ptrtoint (gep null[1])`
                let inner = value_inner(ssa.cfg().interners().legacy_type(c.result)).unwrap_or(Ty::I8);
                let stored = self.types.convert(&inner);
                let h1 = ssa.cfg().interners().legacy_ty(&ptr());
                let null = self.b(ssa).value(&llvm::ZeroOp { res: h1, ..Default::default() }, at);
                let h_res = ssa.cfg().interners().legacy_ty(&ptr());
                let gep = self.b(ssa).value(
                    &llvm::GEPOp {
                        base: null,
                        raw_constant_indices: Attribute::dense_array(32, &[1]),
                        elem_type: AttrData::Type(stored),
                        res: h_res,
                        ..Default::default()
                    },
                    at,
                );
                let size = self.b(ssa).value(&llvm::PtrToIntOp { arg: gep, res: mlircontext::Ty::I64, ..Default::default() }, at);
                let call = self.call(ssa, CREATE_VALUE, alloc::vec![size], alloc::vec![ssa.cfg().interners().legacy_type(c.result).clone()], at);
                let r = ssa.op(call).result(0);
                Self::replace(ssa, op, &[r]);
            }
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeCreateGroupOp>() {
            let size = self.llvm_operand(ssa, c.size, at);
            let call = self.call(ssa, CREATE_GROUP, alloc::vec![size], alloc::vec![ssa.cfg().interners().legacy_type(c.result).clone()], at);
            let r = ssa.op(call).result(0);
            Self::replace(ssa, op, &[r]);
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeSetAvailableOp>() {
            let f = if ty_of(ssa, c.operand) == Some(Kind::Token) { EMPLACE_TOKEN } else { EMPLACE_VALUE };
            self.call(ssa, f, alloc::vec![c.operand], Vec::new(), at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeSetErrorOp>() {
            let f = if ty_of(ssa, c.operand) == Some(Kind::Token) { SET_TOKEN_ERROR } else { SET_VALUE_ERROR };
            self.call(ssa, f, alloc::vec![c.operand], Vec::new(), at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeIsErrorOp>() {
            let f = match ty_of(ssa, c.operand) {
                Some(Kind::Token) => IS_TOKEN_ERROR,
                Some(Kind::Group) => IS_GROUP_ERROR,
                _ => IS_VALUE_ERROR,
            };
            let call = self.call(ssa, f, alloc::vec![c.operand], alloc::vec![Ty::I1], at);
            let r = ssa.op(call).result(0);
            Self::replace(ssa, op, &[r]);
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeAwaitOp>() {
            let f = match ty_of(ssa, c.operand) {
                Some(Kind::Token) => AWAIT_TOKEN,
                Some(Kind::Group) => AWAIT_GROUP,
                _ => AWAIT_VALUE,
            };
            self.call(ssa, f, alloc::vec![c.operand], Vec::new(), at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeAwaitAndResumeOp>() {
            let f = match ty_of(ssa, c.operand) {
                Some(Kind::Token) => AWAIT_TOKEN_AND_EXECUTE,
                Some(Kind::Group) => AWAIT_ALL_AND_EXECUTE,
                _ => AWAIT_VALUE_AND_EXECUTE,
            };
            let resume = self.resume_ptr(ssa, at);
            self.call(ssa, f, alloc::vec![c.operand, c.handle, resume], Vec::new(), at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeResumeOp>() {
            let resume = self.resume_ptr(ssa, at);
            self.call(ssa, EXECUTE, alloc::vec![c.handle, resume], Vec::new(), at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeStoreOp>() {
            let call = self.call(ssa, GET_VALUE_STORAGE, alloc::vec![c.storage], alloc::vec![ptr()], at);
            let p = ssa.op(call).result(0);
            let value = self.llvm_operand(ssa, c.value, at);
            self.b(ssa).op(&llvm::StoreOp { value, addr: p, ..Default::default() }, at);
            ssa.op_mut(op).erase();
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeLoadOp>() {
            let call = self.call(ssa, GET_VALUE_STORAGE, alloc::vec![c.storage], alloc::vec![ptr()], at);
            let p = ssa.op(call).result(0);
            let ty = self.types.convert(ssa.cfg().interners().legacy_type(c.result));
            let h_res = ssa.cfg().interners().legacy_ty(&ty);
            let v = self.b(ssa).value(&llvm::LoadOp { addr: p, res: h_res, ..Default::default() }, at);
            Self::replace(ssa, op, &[v]);
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeAddToGroupOp>() {
            let call = self.call(ssa, ADD_TOKEN_TO_GROUP, alloc::vec![c.operand, c.group], alloc::vec![Ty::I64], at);
            let r = ssa.op(call).result(0);
            let old = ssa.op(op).result(0);
            let v = if ssa.value(old).has_uses() {
                // 结果原是 index：同上游的类型转换，接一个 unrealized_conversion_cast
                let h1 = mlircontext::Ty::INDEX;
                self.b(ssa).value(&builtin::UnrealizedConversionCast { inputs: alloc::vec![r], outputs: alloc::vec![h1], ..Default::default() }, at)
            } else {
                r
            };
            Self::replace(ssa, op, &[v]);
        } else if ssa.op(op).is::<async_::RuntimeNumWorkerThreadsOp>() {
            let call = self.call(ssa, GET_NUM_WORKER_THREADS, Vec::new(), alloc::vec![Ty::INDEX], at);
            let r = ssa.op(call).result(0);
            Self::replace(ssa, op, &[r]);
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeAddRefOp>() {
            self.ref_count(ssa, op, ADD_REF, c.operand, &c.count);
        } else if let Some(c) = ssa.op(op).get::<async_::RuntimeDropRefOp>() {
            self.ref_count(ssa, op, DROP_REF, c.operand, &c.count);
        }
    }

    /// 上游 `RefCountingOpLowering`
    fn ref_count(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, f: &str, operand: ValueId, count: Attr) {
        let at = At::Before(op);
        let n = count.as_i64().map_or(1, i128::from);
        let h1 = mlircontext::Ty::I64;
        let c = self.b(ssa).value(&arith::Constant { value: Attribute::of_int(n, Ty::I64), result: h1, ..Default::default() }, at);
        self.call(ssa, f, alloc::vec![operand, c], Vec::new(), at);
        ssa.op_mut(op).erase();
    }

    /// 剩下的 async 类型原地换掉：块参数、op 结果、`func.func` 的签名
    fn retype(&self, ssa: &mut StaticSingleAssignment<'_>) {
        for o in ssa.op(self.module).preorder().collect::<Vec<_>>() {
            for v in ssa.op(o).results().to_vec() {
                if let Some(t) = convert_async(ssa.value(v).ty()) {
                    let h_ty = ssa.cfg().interners().legacy_ty(&t);
                    ssa.value_mut(v).set_ty(h_ty);
                }
            }
            for r in ssa.op(o).regions().to_vec() {
                for b in ssa.region(r).blocks().to_vec() {
                    for a in ssa.block(b).args().to_vec() {
                        if let Some(t) = convert_async(ssa.value(a).ty()) {
                            let h_ty = ssa.cfg().interners().legacy_ty(&t);
                            ssa.value_mut(a).set_ty(h_ty);
                        }
                    }
                }
            }
            if let Some(mut f) = ssa.op(o).get::<func::FuncOp>() {
                if let TypeData::Function(t) = &f.function_type {
                    let conv = |ts: &[Ty]| ts.iter().map(|t| convert_async(t).unwrap_or_else(|| t.clone())).collect::<Vec<_>>();
                    let nt = FunctionType { inputs: conv(&t.inputs), results: conv(&t.results) };
                    if nt.inputs != t.inputs || nt.results != t.results {
                        f.function_type = TypeData::Function(Box::new(nt));
                        ssa.op_mut(o).update(&f).expect("同一个 func.func");
                    }
                }
            }
        }
    }
}

/// `!async.value<T>` 的 `T`
fn value_inner(t: Ty) -> Option<Ty> {
    let TypeData::Extended(e) = t else { return None };
    if let Some(AttrData::Type(t)) = e.params.first() {
        return Some(t.clone().into_static());
    }
    let body = e.body.as_deref()?.trim();
    Some(Cursor::fixed_type(body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body)))
}

impl Pass for ConvertAsyncToLlvm {
    fn name(&self) -> &str {
        "convert-async-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let Some(body) = module_body(ssa, root) else { return Ok(()) };
        let c = Conv { cx, module: root, body, types: LlvmTypes::default() };
        c.declare_api(ssa);
        for op in ssa.op(root).preorder().collect::<Vec<_>>() {
            if ssa.op(op).exists() {
                c.lower(ssa, op);
            }
        }
        if let Some(o) = ssa.op(root).preorder().find(|&o| ssa.op(o).dialect() == "async") {
            return Err(PassError::new(self.name(), alloc::format!("`{}` 没能转换", ssa.op(o).name())).at(o));
        }
        c.retype(ssa);
        Ok(())
    }
}
