//! `opt`：对应 mlir-opt。读入 IR 文字，按管线跑 pass，再打印。
//!
//! 选项见 `opt --help`（clap 解析）。canonicalize 的选项：`region-simplify=normal|aggressive`。
//!
//! 管线写法同 mlir-opt：`builtin.module(func.func(canonicalize,cse))`，op 名带括号表示嵌套（对这类子 op 并行）。
//! 输入没有写外层 `module` 时（顶层直接是 `func.func` 等），`builtin.module(..)` 指的就是顶层。

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser};

use mliruno::context::Context;
use mliruno::format::dialects::{aarch64, arith, bufferization, builtin, cf, complex, func, gpu, index, linalg, llvm, math, memref, riscv, scf, sparse_tensor, tensor, ub, vector};
use mliruno::format::{Dialect, Dialects};
use mliruno::moremath::{ThreadMulti, ThreadSingle};
use mliruno::pass::{Canonicalize, CommonSubexpressionElimination, DeadCodeElimination, Exec, Pass, PassCx, PassManager, RegionSimplify};

const SPLIT_MARKER: &str = "// -----";

/// 命令行
#[derive(Parser)]
#[command(name = "opt", about = "读入 IR 文字，按管线运行 pass 并打印（对应 mlir-opt）")]
struct Cli {
    /// 输入文件（缺省或 `-` 为 stdin）
    input: Option<String>,
    /// 输出文件（缺省或 `-` 为 stdout）
    #[arg(short = 'o', value_name = "文件")]
    output: Option<String>,
    /// pass 管线，如 "builtin.module(func.func(canonicalize,cse))"
    #[arg(long, value_name = "管线", conflicts_with_all = PASSES)]
    pass_pipeline: Option<String>,
    /// 规范化；选项写在 `=` 后，如 --canonicalize="region-simplify=aggressive"
    #[arg(long, value_name = "选项", num_args = 0..=1, require_equals = true, default_missing_value = "", action = clap::ArgAction::Append)]
    canonicalize: Vec<String>,
    /// 公共子表达式消除
    #[arg(long, value_name = "选项", num_args = 0..=1, require_equals = true, default_missing_value = "", action = clap::ArgAction::Append)]
    cse: Vec<String>,
    /// 死代码消除
    #[arg(long, value_name = "选项", num_args = 0..=1, require_equals = true, default_missing_value = "", action = clap::ArgAction::Append)]
    dce: Vec<String>,
    /// 用通用格式打印
    #[arg(long = "mlir-print-op-generic")]
    generic: bool,
    /// 按 `// -----` 切成多段分别处理
    #[arg(long = "split-input-file")]
    split: bool,
    /// 单线程执行（缺省线程池）
    #[arg(long = "mlir-disable-threading")]
    single_thread: bool,
}

/// 可以单独作为选项给出的 pass（也是 clap 的参数名）
const PASSES: [&str; 3] = ["canonicalize", "cse", "dce"];

/// 整理好的选项
struct Options {
    input: Option<String>,
    output: Option<String>,
    /// 单独给出的 pass，按命令行顺序：（名字，选项）
    passes: Vec<(String, String)>,
    pipeline: Option<String>,
    generic: bool,
    split: bool,
    single_thread: bool,
}

impl Options {
    /// 单独给出的 pass 按它们在命令行上的位置排序
    fn new(cli: Cli, m: &ArgMatches) -> Self {
        let mut passes: Vec<(usize, String, String)> = Vec::new();
        for id in PASSES {
            let (Some(idx), Some(vals)) = (m.indices_of(id), m.get_many::<String>(id)) else { continue };
            passes.extend(idx.zip(vals).map(|(i, v)| (i, id.to_string(), v.trim_matches('"').to_string())));
        }
        passes.sort_by_key(|p| p.0);
        Options {
            input: cli.input,
            output: cli.output,
            passes: passes.into_iter().map(|(_, n, o)| (n, o)).collect(),
            pipeline: cli.pass_pipeline,
            generic: cli.generic,
            split: cli.split,
            single_thread: cli.single_thread,
        }
    }
}

/// 按名字建一个 pass；`opts` 是 `k=v` 以空格分隔的选项
fn pass_by_name(name: &str, opts: &str) -> Result<Box<dyn Pass>, String> {
    let kv: Vec<(&str, &str)> = opts
        .split_whitespace()
        .map(|s| s.split_once('=').ok_or_else(|| format!("{name} 的选项 `{s}` 应写成 k=v")))
        .collect::<Result<_, _>>()?;
    let no_opts = |kv: &[(&str, &str)]| match kv.first() {
        Some((k, _)) => Err(format!("{name} 没有选项 {k}")),
        None => Ok(()),
    };
    match name {
        "canonicalize" => {
            let mut level = RegionSimplify::default();
            for (k, v) in kv {
                match (k, v) {
                    ("region-simplify", "normal") => level = RegionSimplify::Normal,
                    ("region-simplify", "aggressive") => level = RegionSimplify::Aggressive,
                    _ => return Err(format!("canonicalize 不认识选项 {k}={v}")),
                }
            }
            Ok(Box::new(Canonicalize::new().region_simplify(level)))
        }
        "cse" => no_opts(&kv).map(|()| Box::new(CommonSubexpressionElimination::new()) as Box<dyn Pass>),
        "dce" => no_opts(&kv).map(|()| Box::new(DeadCodeElimination::new()) as Box<dyn Pass>),
        _ => Err(format!("未知 pass {name}")),
    }
}

/// 把 `Box<dyn Pass>` 加进管线
struct Boxed(Box<dyn Pass>);

impl Pass for Boxed {
    fn name(&self) -> &str {
        self.0.name()
    }

    fn anchor(&self) -> Option<&str> {
        self.0.anchor()
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut mliruno::format::SsaCfg<'a>, op: mliruno::context::OpId, exec: &dyn Exec) -> Result<(), mliruno::pass::PassError> {
        self.0.run(cx, ssa, op, exec)
    }
}

/// 管线文字的读游标：`元素 (',' 元素)*`，元素是 `op名(子管线)` 或 `pass名{选项}`
struct PipelineCursor<'s> {
    src: &'s str,
    pos: usize,
}

/// 管线里的一项
enum Item {
    Pass(Box<dyn Pass>),
    /// 嵌套：锚点 op 名与它的子管线
    Nest(String, Vec<Item>),
}

impl<'s> PipelineCursor<'s> {
    fn ws(&mut self) {
        while self.src[self.pos..].starts_with(char::is_whitespace) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.ws();
        if self.src[self.pos..].starts_with(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("管线第 {} 个字符：{msg}", self.pos + 1))
    }

    fn list(&mut self) -> Result<Vec<Item>, String> {
        let mut items = Vec::new();
        self.ws();
        if self.pos == self.src.len() || self.src[self.pos..].starts_with(')') {
            return Ok(items);
        }
        loop {
            items.push(self.item()?);
            if !self.eat(',') {
                return Ok(items);
            }
        }
    }

    fn item(&mut self) -> Result<Item, String> {
        self.ws();
        let start = self.pos;
        let len = self.src[start..].find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))).unwrap_or(self.src.len() - start);
        if len == 0 {
            return self.err("这里应是 op 名或 pass 名");
        }
        self.pos += len;
        let name = &self.src[start..self.pos];
        if self.eat('(') {
            let inner = self.list()?;
            if !self.eat(')') {
                return self.err("缺少 `)`");
            }
            return Ok(Item::Nest(name.to_string(), inner));
        }
        let mut opts = "";
        if self.eat('{') {
            let Some(end) = self.src[self.pos..].find('}') else {
                return self.err("缺少 `}`");
            };
            opts = &self.src[self.pos..self.pos + end];
            self.pos += end + 1;
        }
        Ok(Item::Pass(pass_by_name(name, opts)?))
    }
}

/// 把管线项装进 `pm`
fn fill(mut pm: PassManager, items: Vec<Item>) -> PassManager {
    for it in items {
        pm = match it {
            Item::Pass(p) => pm.add(Boxed(p)),
            Item::Nest(anchor, inner) => pm.nest(anchor, fill(PassManager::new(), inner)),
        };
    }
    pm
}

/// 建整条管线，返回依次运行的若干条。
///
/// 最外层的 `op名(..)` 是根锚点。根锚点是 `builtin.module` 而输入没有外层 module（`implicit_module`）时，
/// 管线里的项直接作用在顶层：`func.func(..)` 成为锚定在顶层 `func.func` 上的管线（并行），单个 pass 跑在每个顶层 op 上。
fn build_pipeline(o: &Options, implicit_module: bool) -> Result<Vec<PassManager>, String> {
    let Some(text) = &o.pipeline else {
        let mut pm = PassManager::new();
        for (name, opts) in &o.passes {
            pm = pm.add(Boxed(pass_by_name(name, opts)?));
        }
        return Ok(vec![pm]);
    };
    let mut c = PipelineCursor { src: text.trim_matches('"'), pos: 0 };
    let items = c.list()?;
    c.ws();
    if c.pos != c.src.len() {
        return c.err("多余的内容");
    }
    match <[Item; 1]>::try_from(items) {
        Ok([Item::Nest(anchor, inner)]) if anchor == "builtin.module" && implicit_module => Ok(inner
            .into_iter()
            .map(|it| match it {
                Item::Nest(a, inner) => fill(PassManager::on(a), inner),
                p @ Item::Pass(_) => fill(PassManager::new(), vec![p]),
            })
            .collect()),
        Ok([Item::Nest(anchor, inner)]) => Ok(vec![fill(PassManager::on(anchor), inner)]),
        Ok([p]) => Ok(vec![fill(PassManager::new(), vec![p])]),
        Err(items) => Ok(vec![fill(PassManager::new(), items)]),
    }
}

/// 字节偏移 → `行:列`（从 1 数）
fn line_col(src: &str, offset: usize) -> (usize, usize) {
    let before = &src[..offset.min(src.len())];
    let line = before.matches('\n').count() + 1;
    let col = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
    (line, col)
}

/// 处理一段输入，返回打印结果
fn process(o: &Options, dialects: &Dialects, ctx: &Context, exec: &dyn Exec, name: &str, src: &str, line0: usize) -> Result<String, String> {
    let mut ssa = mliruno::format::parse(dialects, ctx, src).map_err(|e| {
        let (l, c) = line_col(src, e.offset());
        format!("{name}:{}:{c}: error: {}", l + line0, e.message())
    })?;
    let implicit_module = !ssa.block_ops(ssa.top()).any(|op| &**ssa.op(op).name() == "builtin.module");
    for pm in build_pipeline(o, implicit_module)? {
        pm.run(PassCx::new(ctx, dialects), &mut ssa, exec).map_err(|e| format!("{name}: error: {e}"))?;
    }
    Ok(mliruno::format::print(dialects, ctx, &ssa, o.generic))
}

fn run(o: &Options) -> Result<(), String> {
    let (name, src) = match o.input.as_deref() {
        None | Some("-") => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).map_err(|e| format!("读 stdin 失败：{e}"))?;
            ("<stdin>".to_string(), s)
        }
        Some(path) => (path.to_string(), fs::read_to_string(path).map_err(|e| format!("读 {path} 失败：{e}"))?),
    };
    let dialects = registered();
    let mut ctx = Context::new();
    dialects.declare_traits(&mut ctx);
    // 管线写错时尽早报错（每段输入还会按有没有外层 module 重新建一次）
    build_pipeline(o, false)?;

    // 入口选择执行器（SPEC 第 3 节）
    let multi;
    let exec: &dyn Exec = if o.single_thread {
        &ThreadSingle
    } else {
        multi = ThreadMulti::default();
        &multi
    };

    let mut out = String::new();
    let mut failed = Vec::new();
    if o.split {
        let mut line0 = 0;
        let chunks: Vec<&str> = split_chunks(&src);
        for (i, chunk) in chunks.iter().enumerate() {
            if i > 0 {
                out.push_str(SPLIT_MARKER);
                out.push('\n');
            }
            match process(o, &dialects, &ctx, exec, &name, chunk, line0) {
                Ok(s) => out.push_str(&s),
                Err(e) => failed.push(e),
            }
            line0 += chunk.matches('\n').count() + 1;
        }
    } else {
        match process(o, &dialects, &ctx, exec, &name, &src, 0) {
            Ok(s) => out = s,
            Err(e) => failed.push(e),
        }
    }

    match o.output.as_deref() {
        None | Some("-") => io::stdout().write_all(out.as_bytes()).map_err(|e| format!("写 stdout 失败：{e}"))?,
        Some(path) => fs::write(path, out).map_err(|e| format!("写 {path} 失败：{e}"))?,
    }
    if failed.is_empty() { Ok(()) } else { Err(failed.join("\n")) }
}

/// 按独占一行的 `// -----` 切段（标记所在行不属于任何一段）
fn split_chunks(src: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut pos = 0;
    for line in src.split_inclusive('\n') {
        if line.trim_end() == SPLIT_MARKER {
            chunks.push(&src[start..pos]);
            start = pos + line.len();
        }
        pos += line.len();
    }
    chunks.push(&src[start..]);
    chunks
}

fn main() -> ExitCode {
    let m = Cli::command().get_matches();
    let cli = Cli::from_arg_matches(&m).unwrap_or_else(|e| e.exit());
    let o = Options::new(cli, &m);
    if let Err(e) = o.passes.iter().try_for_each(|(n, opts)| pass_by_name(n, opts).map(drop)) {
        eprintln!("opt: {e}");
        return ExitCode::FAILURE;
    }
    match run(&o) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// 已登记的全部方言：上游方言逐个登记 op（同 mlirformat 的 fixture 测试），目标方言 `default()` 自带全部 op
fn registered() -> Dialects {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    b.register_op::<builtin::UnrealizedConversionCast>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    f.register_op::<func::Call>();
    f.register_op::<func::CallIndirect>();
    f.register_op::<func::Constant>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::AddF>();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::AddUIExtended>();
    a.register_op::<arith::AndI>();
    a.register_op::<arith::Bitcast>();
    a.register_op::<arith::CeilDivSI>();
    a.register_op::<arith::CeilDivUI>();
    a.register_op::<arith::CmpF>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::ConvertF>();
    a.register_op::<arith::DivF>();
    a.register_op::<arith::DivSI>();
    a.register_op::<arith::DivUI>();
    a.register_op::<arith::ExtF>();
    a.register_op::<arith::ExtSI>();
    a.register_op::<arith::ExtUI>();
    a.register_op::<arith::FPToSI>();
    a.register_op::<arith::FPToUI>();
    a.register_op::<arith::FloorDivSI>();
    a.register_op::<arith::FlushDenormals>();
    a.register_op::<arith::IndexCast>();
    a.register_op::<arith::IndexCastUI>();
    a.register_op::<arith::MaxNumF>();
    a.register_op::<arith::MaxSI>();
    a.register_op::<arith::MaxUI>();
    a.register_op::<arith::MaximumF>();
    a.register_op::<arith::MinNumF>();
    a.register_op::<arith::MinSI>();
    a.register_op::<arith::MinUI>();
    a.register_op::<arith::MinimumF>();
    a.register_op::<arith::MulF>();
    a.register_op::<arith::MulI>();
    a.register_op::<arith::MulSIExtended>();
    a.register_op::<arith::MulUIExtended>();
    a.register_op::<arith::NegF>();
    a.register_op::<arith::OrI>();
    a.register_op::<arith::RemF>();
    a.register_op::<arith::RemSI>();
    a.register_op::<arith::RemUI>();
    a.register_op::<arith::SIToFP>();
    a.register_op::<arith::ScalingExtF>();
    a.register_op::<arith::ScalingTruncF>();
    a.register_op::<arith::Select>();
    a.register_op::<arith::ShLI>();
    a.register_op::<arith::ShRSI>();
    a.register_op::<arith::ShRUI>();
    a.register_op::<arith::SubF>();
    a.register_op::<arith::SubI>();
    a.register_op::<arith::SubUIExtended>();
    a.register_op::<arith::TruncF>();
    a.register_op::<arith::TruncI>();
    a.register_op::<arith::UIToFP>();
    a.register_op::<arith::XOrI>();
    let mut g = gpu::GpuDialect::default();
    g.register_op::<gpu::Func>();
    g.register_op::<gpu::LaunchFunc>();
    g.register_op::<gpu::LaunchOp>();
    g.register_op::<gpu::WarpExecuteOnLane0Op>();
    g.register_op::<gpu::AllReduceOp>();
    g.register_op::<gpu::BallotOp>();
    g.register_op::<gpu::BarrierOp>();
    g.register_op::<gpu::BinaryOp>();
    g.register_op::<gpu::BlockDimOp>();
    g.register_op::<gpu::BlockIdOp>();
    g.register_op::<gpu::ClusterBlockIdOp>();
    g.register_op::<gpu::ClusterDimOp>();
    g.register_op::<gpu::ClusterDimBlocksOp>();
    g.register_op::<gpu::ClusterIdOp>();
    g.register_op::<gpu::Create2To4SpMatOp>();
    g.register_op::<gpu::CreateBsrOp>();
    g.register_op::<gpu::CreateCooOp>();
    g.register_op::<gpu::CreateCooAoSOp>();
    g.register_op::<gpu::CreateCscOp>();
    g.register_op::<gpu::CreateCsrOp>();
    g.register_op::<gpu::CreateDnTensorOp>();
    g.register_op::<gpu::DeallocOp>();
    g.register_op::<gpu::DestroyDnTensorOp>();
    g.register_op::<gpu::DestroySpMatOp>();
    g.register_op::<gpu::DynamicSharedMemoryOp>();
    g.register_op::<gpu::GlobalIdOp>();
    g.register_op::<gpu::GridDimOp>();
    g.register_op::<gpu::HostRegisterOp>();
    g.register_op::<gpu::HostUnregisterOp>();
    g.register_op::<gpu::InitializeNamedBarrierOp>();
    g.register_op::<gpu::LaneIdOp>();
    g.register_op::<gpu::MemcpyOp>();
    g.register_op::<gpu::MemsetOp>();
    g.register_op::<gpu::GPUModuleOp>();
    g.register_op::<gpu::NumSubgroupsOp>();
    g.register_op::<gpu::AllocOp>();
    g.register_op::<gpu::PrintfOp>();
    g.register_op::<gpu::ReturnOp>();
    g.register_op::<gpu::RotateOp>();
    g.register_op::<gpu::SDDMMOp>();
    g.register_op::<gpu::SDDMMBufferSizeOp>();
    g.register_op::<gpu::SetCsrPointersOp>();
    g.register_op::<gpu::SetDefaultDeviceOp>();
    g.register_op::<gpu::ShuffleOp>();
    g.register_op::<gpu::SpGEMMCopyOp>();
    g.register_op::<gpu::SpGEMMCreateDescrOp>();
    g.register_op::<gpu::SpGEMMDestroyDescrOp>();
    g.register_op::<gpu::SpGEMMWorkEstimationOrComputeOp>();
    g.register_op::<gpu::SpMatGetSizeOp>();
    g.register_op::<gpu::SpMMOp>();
    g.register_op::<gpu::SpMMBufferSizeOp>();
    g.register_op::<gpu::SpMVOp>();
    g.register_op::<gpu::SpMVBufferSizeOp>();
    g.register_op::<gpu::SubgroupBroadcastOp>();
    g.register_op::<gpu::SubgroupIdOp>();
    g.register_op::<gpu::SubgroupMmaComputeOp>();
    g.register_op::<gpu::SubgroupMmaConstantMatrixOp>();
    g.register_op::<gpu::SubgroupMmaElementwiseOp>();
    g.register_op::<gpu::SubgroupMmaExtractThreadLocalOp>();
    g.register_op::<gpu::SubgroupMmaInsertThreadLocalOp>();
    g.register_op::<gpu::SubgroupMmaLoadMatrixOp>();
    g.register_op::<gpu::SubgroupMmaStoreMatrixOp>();
    g.register_op::<gpu::SubgroupReduceOp>();
    g.register_op::<gpu::SubgroupSizeOp>();
    g.register_op::<gpu::TerminatorOp>();
    g.register_op::<gpu::ThreadIdOp>();
    g.register_op::<gpu::WaitOp>();
    g.register_op::<gpu::YieldOp>();
    let mut l = linalg::LinalgDialect::default();
    l.register_op::<linalg::Matmul>();
    l.register_op::<linalg::Fill>();
    l.register_op::<linalg::Copy>();
    l.register_op::<linalg::Yield>();
    l.register_op::<linalg::Generic>();
    l.register_op::<linalg::Contract>();
    l.register_op::<linalg::Conv1d>();
    l.register_op::<linalg::Conv1dNcwFcw>();
    l.register_op::<linalg::Conv1dNwcWcf>();
    l.register_op::<linalg::Conv2d>();
    l.register_op::<linalg::Conv2dNchwFchw>();
    l.register_op::<linalg::Conv2dNchwFchwQ>();
    l.register_op::<linalg::Conv2dNgchwFgchw>();
    l.register_op::<linalg::Conv2dNgchwGfchw>();
    l.register_op::<linalg::Conv2dNgchwGfchwQ>();
    l.register_op::<linalg::Conv2dNhwcFhwc>();
    l.register_op::<linalg::Conv2dNhwcFhwcQ>();
    l.register_op::<linalg::Conv2dNhwcHwcf>();
    l.register_op::<linalg::Conv2dNhwcHwcfQ>();
    l.register_op::<linalg::Conv2dNhwgcGfhwc>();
    l.register_op::<linalg::Conv2dNhwgcGfhwcQ>();
    l.register_op::<linalg::Conv3d>();
    l.register_op::<linalg::Conv3dNcdhwFcdhw>();
    l.register_op::<linalg::Conv3dNdhwcDhwcf>();
    l.register_op::<linalg::Conv3dNdhwcDhwcfQ>();
    l.register_op::<linalg::DepthwiseConv1dNcwCw>();
    l.register_op::<linalg::DepthwiseConv1dNwcWc>();
    l.register_op::<linalg::DepthwiseConv1dNwcWcm>();
    l.register_op::<linalg::DepthwiseConv2dNchwChw>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwc>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwcQ>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwcm>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwcmQ>();
    l.register_op::<linalg::DepthwiseConv3dNcdhwCdhw>();
    l.register_op::<linalg::DepthwiseConv3dNdhwcDhwc>();
    l.register_op::<linalg::DepthwiseConv3dNdhwcDhwcm>();
    l.register_op::<linalg::PoolingNchwMax>();
    l.register_op::<linalg::PoolingNchwSum>();
    l.register_op::<linalg::PoolingNcwMax>();
    l.register_op::<linalg::PoolingNcwSum>();
    l.register_op::<linalg::PoolingNdhwcMax>();
    l.register_op::<linalg::PoolingNdhwcMin>();
    l.register_op::<linalg::PoolingNdhwcSum>();
    l.register_op::<linalg::PoolingNhwcMax>();
    l.register_op::<linalg::PoolingNhwcMaxUnsigned>();
    l.register_op::<linalg::PoolingNhwcMin>();
    l.register_op::<linalg::PoolingNhwcMinUnsigned>();
    l.register_op::<linalg::PoolingNhwcSum>();
    l.register_op::<linalg::PoolingNwcMax>();
    l.register_op::<linalg::PoolingNwcMaxUnsigned>();
    l.register_op::<linalg::PoolingNwcMin>();
    l.register_op::<linalg::PoolingNwcMinUnsigned>();
    l.register_op::<linalg::PoolingNwcSum>();
    l.register_op::<linalg::Map>();
    l.register_op::<linalg::Reduce>();
    l.register_op::<linalg::PackOp>();
    l.register_op::<linalg::UnPackOp>();
    l.register_op::<linalg::Transpose>();
    l.register_op::<linalg::Broadcast>();
    l.register_op::<linalg::IndexOp>();
    l.register_op::<linalg::WinogradInputTransformOp>();
    l.register_op::<linalg::WinogradOutputTransformOp>();
    l.register_op::<linalg::WinogradFilterTransformOp>();
    l.register_op::<linalg::SoftmaxOp>();
    l.register_op::<linalg::BatchMatmul>();
    l.register_op::<linalg::BatchReduceMatmul>();
    l.register_op::<linalg::BatchMatvec>();
    l.register_op::<linalg::BatchVecmat>();
    l.register_op::<linalg::BatchMmt4D>();
    l.register_op::<linalg::Mmt4D>();
    l.register_op::<linalg::Matvec>();
    l.register_op::<linalg::Vecmat>();
    l.register_op::<linalg::Dot>();
    l.register_op::<linalg::QuantizedMatmul>();
    l.register_op::<linalg::QuantizedBatchMatmul>();
    l.register_op::<linalg::Abs>();
    l.register_op::<linalg::Add>();
    l.register_op::<linalg::Ceil>();
    l.register_op::<linalg::Div>();
    l.register_op::<linalg::DivUnsigned>();
    l.register_op::<linalg::Erf>();
    l.register_op::<linalg::Exp>();
    l.register_op::<linalg::Floor>();
    l.register_op::<linalg::Log>();
    l.register_op::<linalg::Max>();
    l.register_op::<linalg::Min>();
    l.register_op::<linalg::Mul>();
    l.register_op::<linalg::Negf>();
    l.register_op::<linalg::Powf>();
    l.register_op::<linalg::Reciprocal>();
    l.register_op::<linalg::Round>();
    l.register_op::<linalg::Rsqrt>();
    l.register_op::<linalg::Select>();
    l.register_op::<linalg::Sqrt>();
    l.register_op::<linalg::Square>();
    l.register_op::<linalg::Sub>();
    l.register_op::<linalg::Tanh>();
    let mut c = cf::CfDialect::default();
    c.register_op::<cf::Assert>();
    c.register_op::<cf::Br>();
    c.register_op::<cf::CondBr>();
    c.register_op::<cf::Switch>();
    let mut s = scf::ScfDialect::default();
    s.register_op::<scf::ConditionOp>();
    s.register_op::<scf::ExecuteRegion>();
    s.register_op::<scf::ForallOp>();
    s.register_op::<scf::InParallelOp>();
    s.register_op::<scf::For>();
    s.register_op::<scf::If>();
    s.register_op::<scf::IndexSwitch>();
    s.register_op::<scf::ParallelOp>();
    s.register_op::<scf::ReduceOp>();
    s.register_op::<scf::ReduceReturnOp>();
    s.register_op::<scf::While>();
    s.register_op::<scf::YieldOp>();
    let mut m = math::MathDialect::default();
    m.register_op::<math::AbsF>();
    m.register_op::<math::AbsIOp>();
    m.register_op::<math::AcosOp>();
    m.register_op::<math::AcoshOp>();
    m.register_op::<math::AsinOp>();
    m.register_op::<math::AsinhOp>();
    m.register_op::<math::AtanOp>();
    m.register_op::<math::Atan2Op>();
    m.register_op::<math::AtanhOp>();
    m.register_op::<math::CbrtOp>();
    m.register_op::<math::CeilOp>();
    m.register_op::<math::ClampFOp>();
    m.register_op::<math::CopySignOp>();
    m.register_op::<math::CosOp>();
    m.register_op::<math::CoshOp>();
    m.register_op::<math::CountLeadingZerosOp>();
    m.register_op::<math::CtPopOp>();
    m.register_op::<math::CountTrailingZerosOp>();
    m.register_op::<math::ErfOp>();
    m.register_op::<math::ErfcOp>();
    m.register_op::<math::ExpOp>();
    m.register_op::<math::Exp2Op>();
    m.register_op::<math::ExpM1Op>();
    m.register_op::<math::FloorOp>();
    m.register_op::<math::FmaOp>();
    m.register_op::<math::FPowIOp>();
    m.register_op::<math::IPowIOp>();
    m.register_op::<math::IsFiniteOp>();
    m.register_op::<math::IsInfOp>();
    m.register_op::<math::IsNaNOp>();
    m.register_op::<math::IsNormalOp>();
    m.register_op::<math::LogOp>();
    m.register_op::<math::Log10Op>();
    m.register_op::<math::Log1pOp>();
    m.register_op::<math::Log2Op>();
    m.register_op::<math::PowFOp>();
    m.register_op::<math::RoundOp>();
    m.register_op::<math::RoundEvenOp>();
    m.register_op::<math::RsqrtOp>();
    m.register_op::<math::SinOp>();
    m.register_op::<math::SincosOp>();
    m.register_op::<math::SinhOp>();
    m.register_op::<math::SqrtOp>();
    m.register_op::<math::TanOp>();
    m.register_op::<math::TanhOp>();
    m.register_op::<math::TruncOp>();
    let mut mr = memref::MemrefDialect::default();
    mr.register_op::<memref::AllocaScopeReturnOp>();
    mr.register_op::<memref::AssumeAlignmentOp>();
    mr.register_op::<memref::AtomicYieldOp>();
    mr.register_op::<memref::CastOp>();
    mr.register_op::<memref::CollapseShapeOp>();
    mr.register_op::<memref::CopyOp>();
    mr.register_op::<memref::DeallocOp>();
    mr.register_op::<memref::DimOp>();
    mr.register_op::<memref::DistinctObjectsOp>();
    mr.register_op::<memref::ExpandShapeOp>();
    mr.register_op::<memref::ExtractAlignedPointerAsIndexOp>();
    mr.register_op::<memref::ExtractStridedMetadataOp>();
    mr.register_op::<memref::GetGlobalOp>();
    mr.register_op::<memref::GlobalOp>();
    mr.register_op::<memref::MemorySpaceCastOp>();
    mr.register_op::<memref::RankOp>();
    mr.register_op::<memref::ReallocOp>();
    mr.register_op::<memref::ReinterpretCastOp>();
    mr.register_op::<memref::ReshapeOp>();
    mr.register_op::<memref::SubViewOp>();
    let mut ve = vector::VectorDialect::default();
    ve.register_op::<vector::BitCastOp>();
    ve.register_op::<vector::BroadcastOp>();
    ve.register_op::<vector::ConstantMaskOp>();
    ve.register_op::<vector::CreateMaskOp>();
    ve.register_op::<vector::DeinterleaveOp>();
    ve.register_op::<vector::ExtractOp>();
    ve.register_op::<vector::ExtractStridedSliceOp>();
    ve.register_op::<vector::FMAOp>();
    ve.register_op::<vector::FromElementsOp>();
    ve.register_op::<vector::InsertOp>();
    ve.register_op::<vector::InsertStridedSliceOp>();
    ve.register_op::<vector::InterleaveOp>();
    ve.register_op::<vector::MultiDimReductionOp>();
    ve.register_op::<vector::PrintOp>();
    ve.register_op::<vector::ReductionOp>();
    ve.register_op::<vector::ScanOp>();
    ve.register_op::<vector::ShapeCastOp>();
    ve.register_op::<vector::StepOp>();
    ve.register_op::<vector::ToElementsOp>();
    ve.register_op::<vector::TransposeOp>();
    ve.register_op::<vector::TypeCastOp>();
    ve.register_op::<vector::VectorScaleOp>();
    ve.register_op::<vector::YieldOp>();
    let mut te = tensor::TensorDialect::default();
    te.register_op::<tensor::BitcastOp>();
    te.register_op::<tensor::CastOp>();
    te.register_op::<tensor::CollapseShapeOp>();
    te.register_op::<tensor::ConcatOp>();
    te.register_op::<tensor::DimOp>();
    te.register_op::<tensor::EmptyOp>();
    te.register_op::<tensor::ExpandShapeOp>();
    te.register_op::<tensor::ExtractSliceOp>();
    te.register_op::<tensor::FromElementsOp>();
    te.register_op::<tensor::GenerateOp>();
    te.register_op::<tensor::InsertSliceOp>();
    te.register_op::<tensor::PadOp>();
    te.register_op::<tensor::ParallelInsertSliceOp>();
    te.register_op::<tensor::RankOp>();
    te.register_op::<tensor::ReshapeOp>();
    te.register_op::<tensor::YieldOp>();
    te.register_op::<tensor::ExtractOp>();
    te.register_op::<tensor::GatherOp>();
    te.register_op::<tensor::InsertOp>();
    te.register_op::<tensor::ScatterOp>();
    te.register_op::<tensor::SplatOp>();
    ve.register_op::<vector::TransferReadOp>();
    ve.register_op::<vector::TransferWriteOp>();
    ve.register_op::<vector::ContractionOp>();
    ve.register_op::<vector::MaskOp>();
    ve.register_op::<vector::Shuffle>();
    ve.register_op::<vector::OuterProductOp>();
    mr.register_op::<memref::AllocaScopeOp>();
    mr.register_op::<memref::DmaStartOp>();
    mr.register_op::<memref::GenericAtomicRMWOp>();
    mr.register_op::<memref::PrefetchOp>();
    mr.register_op::<memref::TransposeOp>();
    let mut cx = complex::ComplexDialect::default();
    cx.register_op::<complex::AbsOp>();
    cx.register_op::<complex::AddOp>();
    cx.register_op::<complex::AngleOp>();
    cx.register_op::<complex::Atan2Op>();
    cx.register_op::<complex::BitcastOp>();
    cx.register_op::<complex::ConjOp>();
    cx.register_op::<complex::ConstantOp>();
    cx.register_op::<complex::CosOp>();
    cx.register_op::<complex::CreateOp>();
    cx.register_op::<complex::DivOp>();
    cx.register_op::<complex::EqualOp>();
    cx.register_op::<complex::ExpOp>();
    cx.register_op::<complex::Expm1Op>();
    cx.register_op::<complex::ImOp>();
    cx.register_op::<complex::LogOp>();
    cx.register_op::<complex::Log1pOp>();
    cx.register_op::<complex::MulOp>();
    cx.register_op::<complex::NegOp>();
    cx.register_op::<complex::NotEqualOp>();
    cx.register_op::<complex::PowOp>();
    cx.register_op::<complex::PowiOp>();
    cx.register_op::<complex::ReOp>();
    cx.register_op::<complex::RsqrtOp>();
    cx.register_op::<complex::SignOp>();
    cx.register_op::<complex::SinOp>();
    cx.register_op::<complex::SqrtOp>();
    cx.register_op::<complex::SubOp>();
    cx.register_op::<complex::TanOp>();
    cx.register_op::<complex::TanhOp>();
    let mut u = ub::UbDialect::default();
    u.register_op::<ub::PoisonOp>();
    u.register_op::<ub::UnreachableOp>();
    let mut ix = index::IndexDialect::default();
    ix.register_op::<index::AddOp>();
    ix.register_op::<index::AndOp>();
    ix.register_op::<index::BoolConstantOp>();
    ix.register_op::<index::CastSOp>();
    ix.register_op::<index::CastUOp>();
    ix.register_op::<index::CeilDivSOp>();
    ix.register_op::<index::CeilDivUOp>();
    ix.register_op::<index::CmpOp>();
    ix.register_op::<index::ConstantOp>();
    ix.register_op::<index::DivSOp>();
    ix.register_op::<index::DivUOp>();
    ix.register_op::<index::FloorDivSOp>();
    ix.register_op::<index::MaxSOp>();
    ix.register_op::<index::MaxUOp>();
    ix.register_op::<index::MinSOp>();
    ix.register_op::<index::MinUOp>();
    ix.register_op::<index::MulOp>();
    ix.register_op::<index::OrOp>();
    ix.register_op::<index::RemSOp>();
    ix.register_op::<index::RemUOp>();
    ix.register_op::<index::ShlOp>();
    ix.register_op::<index::ShrSOp>();
    ix.register_op::<index::ShrUOp>();
    ix.register_op::<index::SizeOfOp>();
    ix.register_op::<index::SubOp>();
    ix.register_op::<index::XOrOp>();
    let mut bz = bufferization::BufferizationDialect::default();
    bz.register_op::<bufferization::AllocTensorOp>();
    bz.register_op::<bufferization::CloneOp>();
    bz.register_op::<bufferization::DeallocOp>();
    bz.register_op::<bufferization::DeallocTensorOp>();
    bz.register_op::<bufferization::MaterializeInDestinationOp>();
    bz.register_op::<bufferization::ToBufferOp>();
    bz.register_op::<bufferization::ToTensorOp>();
    let mut d = Dialects::new();
    d.add(aarch64::Aarch64::default());
    d.add(riscv::Riscv::default());
    d.add(bz);
    d.add(ix);
    d.add(u);
    d.add(cx);
    d.add(b);
    d.add(c);
    d.add(s);
    d.add(m);
    d.add(l);
    d.add(g);
    d.add(f);
    d.add(a);
    d.add(mr);
    d.add(ve);
    d.add(te);
    // 只带别名规则（op 尚未搬入）
    d.add(sparse_tensor::SparseTensorDialect::default());
    d.add(llvm::LlvmDialect::default());
    d
}
