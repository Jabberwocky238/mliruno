# Shared by the acceptance gates: the targets, how a program is built and run on each, the corpus.
# Sourced; ROOT is the repository. Inside the container (`/.dockerenv`) ROOT is /work.

ROOT=${ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}
E2E=$ROOT/tests/e2e
OUT=${OUT:-$ROOT/target/accept}
IMAGE=mliruno-cross

# Mach-O runs on this Mac (x86-64 under Rosetta); ELF in the container (aarch64 natively, the rest
# under qemu-user); COFF is only linked (no Windows to run it on).
TARGETS_HOST="macho-arm64 macho-x86_64"
TARGETS_DOCKER="elf-aarch64 elf-x86_64 elf-i686 elf-mipsel elf-mips64el elf-riscv32"
TARGETS_LINK_ONLY="coff-x86_64"
TARGETS_RUN="$TARGETS_HOST $TARGETS_DOCKER"

in_docker() { [ -f /.dockerenv ]; }
host_of() { case $1 in macho-*) echo host ;; *) echo docker ;; esac; }

# The LLVM triple of a target.
triple() {
    case $1 in
        macho-arm64) echo arm64-apple-macosx14.0 ;;
        macho-x86_64) echo x86_64-apple-macosx14.0 ;;
        elf-aarch64) echo aarch64-linux-gnu ;;
        elf-x86_64) echo x86_64-linux-gnu ;;
        elf-i686) echo i686-linux-gnu ;;
        elf-mipsel) echo mipsel-linux-gnu ;;
        elf-mips64el) echo mips64el-linux-gnuabi64 ;;
        elf-riscv32) echo riscv32-unknown-elf ;;
        coff-x86_64) echo x86_64-w64-windows-gnu ;;
    esac
}

# The reference C / C++ compiler driver of a target (the system's own, at -O0).
cc_of() {
    case $1 in
        macho-arm64) echo "clang -arch arm64 -mmacosx-version-min=14.0" ;;
        macho-x86_64) echo "clang -arch x86_64 -mmacosx-version-min=14.0" ;;
        elf-aarch64) echo "gcc" ;;
        elf-x86_64) echo "x86_64-linux-gnu-gcc" ;;
        elf-i686) echo "i686-linux-gnu-gcc -msse2 -mfpmath=sse" ;;
        elf-mipsel) echo "mipsel-linux-gnu-gcc -march=mips32r2" ;;
        elf-mips64el) echo "mips64el-linux-gnuabi64-gcc -march=mips64r2" ;;
        elf-riscv32) echo "riscv64-unknown-elf-gcc -march=rv32imac -mabi=ilp32 --specs=picolibc.specs -nostartfiles $E2E/rt/rv32-crt0.S $E2E/rt/rv32.c -T $E2E/rt/rv32.ld" ;;
        coff-x86_64) echo "x86_64-w64-mingw32-gcc" ;;
    esac
}
cxx_of() {
    case $1 in
        macho-*) cc_of "$1" | sed 's/^clang /clang++ /' ;;
        elf-aarch64) echo "g++" ;;
        elf-x86_64) echo "x86_64-linux-gnu-g++" ;;
        elf-i686) echo "i686-linux-gnu-g++ -msse2 -mfpmath=sse" ;;
        elf-mipsel) echo "mipsel-linux-gnu-g++ -march=mips32r2" ;;
        elf-mips64el) echo "mips64el-linux-gnuabi64-g++ -march=mips64r2" ;;
        coff-x86_64) echo "x86_64-w64-mingw32-g++" ;;
        *) echo "" ;;
    esac
}

# The flags the container's clang takes besides --target to make LLVM IR as the target's compiler would.
ll_flags() {
    case $1 in
        elf-i686) echo "-msse2 -mfpmath=sse" ;;
        elf-mipsel) echo "-march=mips32r2" ;;
        elf-mips64el) echo "-march=mips64r2" ;;
        elf-riscv32) echo "-march=rv32imac -mabi=ilp32 -isystem /usr/lib/picolibc/riscv64-unknown-elf/include" ;;
        *) echo "" ;;
    esac
}

# How the container's gcc links an ELF target's objects: the driver, then libraries for after them
# (gcc links --as-needed): libm, and libatomic for __atomic_*.
ld_of() {
    case $1 in
        elf-i686 | elf-mipsel) echo "$(cc_of "$1") -no-pie" ;;
        elf-mips64el) echo "$(cc_of "$1") -static" ;;
        *) cc_of "$1" ;;
    esac
}
libs_of() {
    case $1 in
        elf-riscv32) echo "" ;;
        elf-*) echo "-lm -latomic" ;;
        *) echo "" ;;
    esac
}

# How a linked program of a target runs.
runner_of() {
    case $1 in
        macho-arm64 | elf-aarch64) echo "" ;;
        macho-x86_64) echo "arch -x86_64" ;;
        elf-x86_64) echo "qemu-x86_64 -L /usr/x86_64-linux-gnu" ;;
        elf-i686) echo "qemu-i386 -L /usr/i686-linux-gnu" ;;
        elf-mipsel) echo "qemu-mipsel -L /usr/mipsel-linux-gnu" ;;
        elf-mips64el) echo "qemu-mips64el -L /usr/mips64el-linux-gnuabi64" ;;
        elf-riscv32) echo "qemu-riscv32" ;;
    esac
}

# The corpus: name and sources. C++ and multi-file programs are part of it.
programs() {
    for f in "$E2E"/c/*.c; do n=$(basename "$f" .c); echo "$n c/$n.c"; done
    echo "exceptions cpp/exceptions.cpp"
    echo "multi multi/main.c multi/helper.c"
}

# Whether a program is left out on a target, and why (`tests/e2e/skip.txt`: `<target> <program> <why>`).
skipped() { grep -qE "^($1|\*) $2 " "$E2E/skip.txt"; }

# Runs a command for at most $1 seconds (macOS has no timeout(1)).
tmo() {
    local secs=$1; shift
    if command -v timeout > /dev/null; then timeout "$secs" "$@"; else perl -e 'alarm shift; exec @ARGV or exit 127' "$secs" "$@"; fi
}
