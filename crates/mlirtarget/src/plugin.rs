//! Extending the whole compiler from outside, as MLIR's `--load-dialect-plugin` /
//! `--load-pass-plugin` do. A [`Plugin`] of this crate reaches every crate's extension points
//! through its [`Registry`]: mlirformat's dialects, mlirpass's passes and op interfaces,
//! mlirllvm's lowerings into llvm, mlirbytecode's formats, and backends ([`Backend`]) for the
//! target triples `--emit=obj` compiles for.
//!
//! Two ways in:
//!
//! * **Statically**: a program depending on these crates makes a [`Host`] and calls
//!   [`Host::plugin`] with its plugins.
//! * **Dynamically** (`std`): a plugin library (`crate-type = ["cdylib"]`) declares its plugin with
//!   [`plugin!`](crate::plugin); [`load`] opens it and registers it, and the `mlirpass` command
//!   line does so for `--load-plugin=<path>` (or MLIR's `--load-pass-plugin`,
//!   `--load-dialect-plugin`). Rust has no stable ABI: a library loads only if it was built with
//!   the same compiler, target, crate version and features as the host ([`PLUGIN_ABI`]), and
//!   its allocations go through the host's allocator ([`HostAlloc`]), so what it registers is
//!   freed by the host safely. A loaded library stays loaded until the process ends.

use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicPtr, Ordering};

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlirbytecode::Binaries;
use mlirformat::{Error, MlirOpt};
use mlirformat::OpId;
use mlirpass::{Body, Ctx, Exec, Interfaces, OptLevel, Passes};

/// What a plugin of this crate adds to: every crate's registry below, and the formats.
pub struct Registry<'r, 'i> {
    /// mlirllvm's registry: lowerings into llvm, and through it mlirpass's and mlirformat's.
    pub llvm: mlirllvm::Registry<'r, 'i>,
    /// mlirbytecode's formats read and written.
    pub binaries: &'r mut Binaries,
    /// Code generators for target triples: what `--emit=obj` writes.
    pub backends: &'r mut Backends,
}

impl<'i> Registry<'_, 'i> {
    /// Adds `plugin`'s dialects, passes, interfaces, lowerings and formats.
    pub fn plugin(&mut self, plugin: &'i dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }
}

/// What an outside crate adds to the compiler.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics.
    fn name(&self) -> &str;

    /// Adds what the plugin brings, at any level of the registry.
    fn register<'i>(&'i self, r: &mut Registry<'_, 'i>);
}

/// Everything a program on these crates registers into: the built-in dialects, passes,
/// interfaces and formats, and its plugins'.
pub struct Host {
    pub opt: MlirOpt,
    pub passes: Passes,
    pub interfaces: Interfaces<'static>,
    pub binaries: Binaries,
    pub backends: Backends,
}

impl Host {
    /// What the crates have built in.
    pub fn upstream() -> Self {
        Self { opt: MlirOpt::upstream(), passes: crate::passes(), interfaces: Interfaces::upstream(), binaries: Binaries::builtin(), backends: Backends::default() }
    }

    /// The registry a plugin adds to.
    pub fn registry(&mut self) -> Registry<'_, 'static> {
        let pass = mlirpass::Registry { format: &mut self.opt, passes: &mut self.passes, interfaces: &mut self.interfaces };
        Registry { llvm: mlirllvm::Registry { pass }, binaries: &mut self.binaries, backends: &mut self.backends }
    }

    /// Adds `plugin`.
    pub fn plugin(&mut self, plugin: &'static dyn Plugin) -> &mut Self {
        self.registry().plugin(plugin);
        self
    }

    /// The context a body is read and run in.
    pub fn ctx(&self) -> Ctx<'_> {
        Ctx::new(&self.opt, &self.interfaces)
    }
}

/// A code generator a plugin brings, as an LLVM target does: it compiles the llvm dialect module
/// (after the `-O` pipeline) into an object file for the target triples it takes.
pub trait Backend: Send + Sync {
    /// The backend's name, for diagnostics.
    fn name(&self) -> &str;

    /// Whether it compiles for `triple` ("myisa-unknown-elf").
    fn handles(&self, triple: &str) -> bool;

    /// The object file of `root` for `triple`, the work spread over `x`.
    fn compile(&self, body: &Body<'_>, root: OpId, triple: &str, level: OptLevel, x: &Exec<'_>) -> Result<Vec<u8>, Error>;
}

/// The plugins' backends, ahead of the built-in ones (`object::compile`).
#[derive(Default)]
pub struct Backends {
    list: Vec<Box<dyn Backend>>,
}

impl Backends {
    /// Adds `backend`; it takes the triples it handles from those added before and the built-in ones.
    pub fn register(&mut self, backend: impl Backend + 'static) -> &mut Self {
        self.list.push(Box::new(backend));
        self
    }

    /// The plugin backend `triple` goes to: the last added that handles it.
    pub fn find(&self, triple: &str) -> Option<&dyn Backend> {
        self.list.iter().rev().find(|b| b.handles(triple)).map(|b| &**b)
    }

    /// The object file of `root` for `triple`: a plugin's backend's, else the built-in one's.
    pub fn compile(&self, body: &Body<'_>, root: OpId, triple: &str, level: OptLevel, x: &Exec<'_>) -> Result<Vec<u8>, Error> {
        if let Some(b) = self.find(triple) {
            return b.compile(body, root, triple, level, x);
        }
        let target = crate::object::Target::parse(triple)?;
        let code = crate::object::compile(body, root, target, level, x)?;
        crate::object::write(target, &code)
    }
}

/// The compiler, target, crate version and features a plugin library must have been built with
/// to be loaded by this build (`build.rs`).
pub const PLUGIN_ABI: &str = env!("MLIRUNO_PLUGIN_ABI");

/// The host's allocator, handed to a plugin library when it is loaded.
#[doc(hidden)]
pub struct HostAllocator {
    pub alloc: unsafe fn(Layout) -> *mut u8,
    pub alloc_zeroed: unsafe fn(Layout) -> *mut u8,
    pub dealloc: unsafe fn(*mut u8, Layout),
    pub realloc: unsafe fn(*mut u8, Layout, usize) -> *mut u8,
}

/// This program's global allocator, as a plugin library gets it.
#[doc(hidden)]
pub static HOST_ALLOCATOR: HostAllocator = HostAllocator { alloc: alloc::alloc::alloc, alloc_zeroed: alloc::alloc::alloc_zeroed, dealloc: alloc::alloc::dealloc, realloc: alloc::alloc::realloc };

static HOST: AtomicPtr<HostAllocator> = AtomicPtr::new(core::ptr::null_mut());

/// A plugin library's global allocator (`plugin!` declares it): the host's, so a `Box` the
/// plugin makes and the host drops is freed where it was allocated. Before the host hands its
/// allocator over (the library's entry point, the first thing it runs) every allocation fails.
#[doc(hidden)]
pub struct HostAlloc;

impl HostAlloc {
    /// Takes the host's allocator: the plugin entry point's first step.
    pub fn set(host: &'static HostAllocator) {
        HOST.store(core::ptr::from_ref(host).cast_mut(), Ordering::Release);
    }

    fn host() -> Option<&'static HostAllocator> {
        // SAFETY: only `set` stores here, a `&'static HostAllocator`.
        unsafe { HOST.load(Ordering::Acquire).as_ref() }
    }
}

// SAFETY: every call goes to the host's global allocator, which upholds `GlobalAlloc`'s contract;
// without one, allocation fails (null) and nothing is ever freed.
unsafe impl GlobalAlloc for HostAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract is `GlobalAlloc::alloc`'s, the host function's.
        Self::host().map_or(core::ptr::null_mut(), |h| unsafe { (h.alloc)(layout) })
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as `alloc`.
        Self::host().map_or(core::ptr::null_mut(), |h| unsafe { (h.alloc_zeroed)(layout) })
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(h) = Self::host() {
            // SAFETY: `ptr` came from this allocator, so from the host's.
            unsafe { (h.dealloc)(ptr, layout) }
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as `dealloc`.
        Self::host().map_or(core::ptr::null_mut(), |h| unsafe { (h.realloc)(ptr, layout, new_size) })
    }
}

/// Declares a plugin library's plugin, in a crate built as a `cdylib`:
///
/// ```ignore
/// pub struct MyPlugin;
/// impl mlirtarget::Plugin for MyPlugin { /* … */ }
/// mlirtarget::plugin!(MyPlugin);
/// ```
///
/// It exports what [`load`] looks for (the ABI string and the entry point) and makes the host's
/// allocator the library's global allocator, so the library must not declare one of its own.
#[macro_export]
macro_rules! plugin {
    ($plugin:expr) => {
        #[global_allocator]
        static __MLIRUNO_ALLOCATOR: $crate::plugin::HostAlloc = $crate::plugin::HostAlloc;

        #[unsafe(no_mangle)]
        pub static MLIRUNO_PLUGIN_ABI: &str = $crate::plugin::PLUGIN_ABI;

        #[unsafe(no_mangle)]
        pub fn mliruno_plugin(host: &'static $crate::plugin::HostAllocator) -> &'static dyn $crate::plugin::Plugin {
            $crate::plugin::HostAlloc::set(host);
            static PLUGIN: &(dyn $crate::plugin::Plugin) = &$plugin;
            PLUGIN
        }
    };
}

/// Opens the plugin library at `path`, checks it was built for this host ([`PLUGIN_ABI`]) and
/// registers its plugin into `host`. The library is never closed.
#[cfg(feature = "std")]
pub fn load(host: &mut Host, path: &std::path::Path) -> Result<&'static dyn Plugin, mlirformat::Error> {
    use alloc::format;
    let err = |what: alloc::string::String| mlirformat::Error(format!("{}: {what}", path.display()));
    let lib = sys::open(path).map_err(err)?;
    let abi = sys::symbol(lib, c"MLIRUNO_PLUGIN_ABI").map_err(err)?;
    // SAFETY: a library made with `plugin!` exports `MLIRUNO_PLUGIN_ABI` as a `&'static str`.
    let abi: &str = unsafe { *abi.cast::<&'static str>() };
    if abi != PLUGIN_ABI {
        return Err(err(format!("built for `{abi}`, this program is `{PLUGIN_ABI}`")));
    }
    let entry = sys::symbol(lib, c"mliruno_plugin").map_err(err)?;
    // SAFETY: the same ABI string means the same compiler and crate, so `plugin!`'s entry point
    // has this type.
    let entry: fn(&'static HostAllocator) -> &'static dyn Plugin = unsafe { core::mem::transmute(entry) };
    let plugin = entry(&HOST_ALLOCATOR);
    host.plugin(plugin);
    Ok(plugin)
}

#[cfg(all(feature = "std", unix))]
mod sys {
    use alloc::string::String;
    use core::ffi::{CStr, c_char, c_int, c_void};
    use std::os::unix::ffi::OsStrExt;

    #[cfg_attr(target_os = "linux", link(name = "dl"))]
    unsafe extern "C" {
        fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlerror() -> *const c_char;
    }

    const RTLD_NOW: c_int = 2;
    #[cfg(target_vendor = "apple")]
    const RTLD_LOCAL: c_int = 4;
    #[cfg(not(target_vendor = "apple"))]
    const RTLD_LOCAL: c_int = 0;

    fn last_error() -> String {
        // SAFETY: `dlerror` returns null or a C string valid until the next dl call.
        let e = unsafe { dlerror() };
        if e.is_null() { String::from("unknown dl error") } else { String::from_utf8_lossy(unsafe { CStr::from_ptr(e) }.to_bytes()).into_owned() }
    }

    pub fn open(path: &std::path::Path) -> Result<*mut c_void, String> {
        let mut c = path.as_os_str().as_bytes().to_vec();
        c.push(0);
        // SAFETY: `c` is NUL-terminated.
        let h = unsafe { dlopen(c.as_ptr().cast(), RTLD_NOW | RTLD_LOCAL) };
        if h.is_null() { Err(last_error()) } else { Ok(h) }
    }

    pub fn symbol(lib: *mut c_void, name: &CStr) -> Result<*const c_void, String> {
        // SAFETY: `lib` is an open handle, `name` NUL-terminated.
        let s = unsafe { dlsym(lib, name.as_ptr()) };
        if s.is_null() { Err(alloc::format!("no symbol {}: {}", name.to_string_lossy(), last_error())) } else { Ok(s.cast_const()) }
    }
}

#[cfg(all(feature = "std", windows))]
mod sys {
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::ffi::{CStr, c_char, c_void};
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn GetLastError() -> u32;
    }

    pub fn open(path: &std::path::Path) -> Result<*mut c_void, String> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(core::iter::once(0)).collect();
        // SAFETY: `wide` is NUL-terminated.
        let h = unsafe { LoadLibraryW(wide.as_ptr()) };
        if h.is_null() { Err(alloc::format!("LoadLibraryW failed ({})", unsafe { GetLastError() })) } else { Ok(h) }
    }

    pub fn symbol(lib: *mut c_void, name: &CStr) -> Result<*const c_void, String> {
        // SAFETY: `lib` is a loaded module, `name` NUL-terminated.
        let s = unsafe { GetProcAddress(lib, name.as_ptr()) };
        if s.is_null() { Err(alloc::format!("no symbol {}", name.to_string_lossy())) } else { Ok(s.cast_const()) }
    }
}
