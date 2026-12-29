//! `EnableArmStreaming`：给 `func.func` 标上 SME 的流模式与 ZA 存储属性
//! （MLIR 的 `-enable-arm-streaming`，`EnableArmStreaming.cpp`）。
//!
//! - 加 `llvm.<流模式>`（`arm_streaming` / `arm_locally_streaming` / `arm_streaming_compatible`），模式 `disabled` 不加；
//! - ZA 模式不是 `disabled` 时再加 `llvm.<ZA 模式>`（`arm_new_za` / `arm_in_za` / …）；
//! - `if-required-by-ops`：只标用到 SME 瓦片 op（`arm.sme.*`，`streaming_vl` 除外）的函数；
//! - `if-scalable-and-supported`：只标用到可伸缩向量、且没有 `vector.gather` / `vector.scatter` 的函数；与上一个互斥；
//! - 带 `enable_arm_streaming_ignore` 的函数不动。
//!
//! 属性按名字排序插入（同 MLIR 属性字典的次序）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, Sym, OpId, Ty, TypeData, Context};
use mlirformat::Shaped;
use mlirformat::dialects::func;
use mlircontext::StaticSingleAssignment;

use crate::{Pass, PassCx, PassError};

/// 函数级的流模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArmStreamingMode {
    Disabled,
    /// 调用方在进出时切换 PSTATE.SM
    #[default]
    Streaming,
    /// 函数自己切换
    StreamingLocally,
    /// 两种模式都能跑
    StreamingCompatible,
}

impl ArmStreamingMode {
    /// 选项值（`streaming-mode=` 后面的写法）
    pub fn parse(v: &str) -> Option<Self> {
        Some(match v {
            "disabled" => Self::Disabled,
            "streaming" => Self::Streaming,
            "streaming-locally" => Self::StreamingLocally,
            "streaming-compatible" => Self::StreamingCompatible,
            _ => return None,
        })
    }

    /// 函数属性名（`llvm.` 之后）
    const fn attr(self) -> Option<&'static str> {
        match self {
            Self::Disabled => None,
            Self::Streaming => Some("arm_streaming"),
            Self::StreamingLocally => Some("arm_locally_streaming"),
            Self::StreamingCompatible => Some("arm_streaming_compatible"),
        }
    }
}

/// 函数级的 ZA 存储模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArmZaMode {
    #[default]
    Disabled,
    /// 进入时新建、退出时销毁
    NewZa,
    /// 共享 ZA，只读入
    InZa,
    /// 共享 ZA，只写出
    OutZa,
    /// 共享 ZA，读入并写出
    InoutZa,
    /// 共享 ZA，不改动
    PreservesZa,
}

impl ArmZaMode {
    /// 选项值（`za-mode=` 后面的写法）
    pub fn parse(v: &str) -> Option<Self> {
        Some(match v {
            "disabled" => Self::Disabled,
            "new-za" => Self::NewZa,
            "in-za" => Self::InZa,
            "out-za" => Self::OutZa,
            "inout-za" => Self::InoutZa,
            "preserves-za" => Self::PreservesZa,
            _ => return None,
        })
    }

    /// 函数属性名（`llvm.` 之后）
    const fn attr(self) -> Option<&'static str> {
        match self {
            Self::Disabled => None,
            Self::NewZa => Some("arm_new_za"),
            Self::InZa => Some("arm_in_za"),
            Self::OutZa => Some("arm_out_za"),
            Self::InoutZa => Some("arm_inout_za"),
            Self::PreservesZa => Some("arm_preserves_za"),
        }
    }
}

/// 有这个属性的函数不动（同 MLIR `kEnableArmStreamingIgnoreAttr`）
const IGNORE: &str = "enable_arm_streaming_ignore";

/// enable-arm-streaming
#[derive(Debug, Clone, Copy, Default)]
pub struct EnableArmStreaming {
    /// 流模式
    pub streaming: ArmStreamingMode,
    /// ZA 存储模式
    pub za: ArmZaMode,
    /// 只标用到 SME 瓦片 op 的函数
    pub if_required_by_ops: bool,
    /// 只标用到可伸缩向量（且没有 gather / scatter）的函数
    pub if_scalable_and_supported: bool,
}

impl EnableArmStreaming {
    /// 这个函数要不要标
    fn wanted(&self, ssa: &StaticSingleAssignment<'_>, f: OpId) -> bool {
        let ctx = ssa.ctx();
        let ops: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
        if self.if_required_by_ops && !ops.iter().any(|&o| is_tile_op(ssa.op(o).name())) {
            return false;
        }
        if self.if_scalable_and_supported {
            if ops.iter().any(|&o| matches!(ssa.op(o).name(), "vector.gather" | "vector.scatter")) {
                return false;
            }
            let scalable = |t: Ty| Shaped::vector(t, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_)))));
            let uses = ops.iter().any(|&o| {
                let op = ssa.op(o);
                op.operands().iter().any(|&v| scalable(ssa.value(v).ty())) || op.results().iter().any(|&v| scalable(ssa.value(v).ty()))
            });
            if !uses {
                return false;
            }
        }
        !ssa.op(f).data().has_attr(ssa.ctx(), IGNORE)
    }
}

/// SME 瓦片 op（上游实现了 `ArmSMETileOpInterface` 的那些）
fn is_tile_op(name: &str) -> bool {
    name.strip_prefix("arm.sme.").is_some_and(|n| n != "streaming_vl")
}

/// 按名字排序插入一个单元属性（已有的不重复加）
/// 单元属性 `name`
fn unit(ctx: &Context, name: &str) -> (Sym, Attr) {
    (ctx.sym(&alloc::string::String::from(name)), Attr::UNIT)
}

impl Pass for EnableArmStreaming {
    fn name(&self) -> &str {
        "enable-arm-streaming"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if self.if_required_by_ops && self.if_scalable_and_supported {
            return Err(PassError::new(self.name(), "`if-required-by-ops` and `if-scalable-and-supported` are mutually exclusive"));
        }
        let Some(streaming) = self.streaming.attr() else { return Ok(()) };
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            if !self.wanted(ssa, f) {
                continue;
            }
            let za = self.za.attr();
            ssa.op_mut(f).edit(|o, ctx| {
                o.insert_attr_sorted(ctx, unit(ctx, &alloc::format!("llvm.{streaming}")).0, unit(ctx, &alloc::format!("llvm.{streaming}")).1);
                if let Some(za) = za {
                    o.insert_attr_sorted(ctx, unit(ctx, &alloc::format!("llvm.{za}")).0, unit(ctx, &alloc::format!("llvm.{za}")).1);
                }
            });
        }
        Ok(())
    }
}
