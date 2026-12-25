"""仓库布局与解包产物路径。

所有脚本都从这里取路径, 不再各自用 `Path(__file__).parents[N]` 拼接,
目录再调整时只改这一个文件。
"""

from pathlib import Path

# ---------------------------------------------------------------- 仓库
ROOT = Path(__file__).resolve().parents[2]
COMMON = ROOT / "common"
MODS = ROOT / "mods"
SCRIPTS = ROOT / "scripts"
TOOLS = ROOT / "tools"                      # 第三方工具(nstool / hactool), 不入库
DEBUG = ROOT / "debug"                      # 实时调试输出(快照 / 追踪), 不入库
TEST_DEPS = ROOT / ".test-deps"             # 可选: pip --target 安装的离线测试依赖

# ---------------------------------------------------------------- 游戏标识
TITLE_ID = "0100770008DD8000"
UPDATE_TITLE_ID = "0100770008DD8800"
BUILD_ID = "FB08F1D20FD1204F"               # 1.4.0 main 的金手指文件名
CHEAT_FILE = f"{BUILD_ID}.txt"

# ---------------------------------------------------------------- 解包产物(scripts/extract 生成)
EXTRACTED = ROOT / "extracted"
GAME = EXTRACTED / "mhgu_1.4.0"
NSO = GAME / "nso"
MAIN_NSO = NSO / "main"
MAIN_IMAGE = MAIN_NSO / "memory.bin"        # 模块相对偏移 = 文件偏移
ROMFS = GAME / "romfs" / "nativeNX"
ASSETS = GAME / "resources" / "assets"
PLAYER_MOT = ASSETS / "player" / "mot"

# ---------------------------------------------------------------- 全局分析输出
ANALYSIS = ROOT / "analysis"
MESSAGES = ANALYSIS / "mhgu_1.4.0_text" / "messages.tsv"

# ---------------------------------------------------------------- yuzu DMNT 金手指 VM 原生测试驱动
DMNT_VM = COMMON / "dmnt-vm"
DMNT_VM_UPSTREAM = DMNT_VM / "upstream"     # 固定哈希的 yuzu 上游源码
DMNT_VM_BUILD = DMNT_VM / "build"           # 生成的驱动工程与 yuzu_vm.exe, 不入库
DMNT_VM_EXE = DMNT_VM_BUILD / "yuzu_vm.exe"

# ---------------------------------------------------------------- 旧便携 yuzu(仓库同级目录): 只用它的 user/keys, 不再往 load/ 装模组
YUZU_USER = ROOT.parent / "yuzu4176" / "user"
YUZU_LOAD = YUZU_USER / "load" / TITLE_ID   # 已弃用: 模组改装到下面的 MOD_INSTALL

# ---------------------------------------------------------------- 模组安装目标(仓库同级 Windows-MHGURecomp)
RECOMP_DIR = ROOT.parent / "Windows-MHGURecomp"             # 本机 MHGURecomp 目录(内置 Forge 2.0.0 运行时)
RECOMP_EXE = RECOMP_DIR / "mhgurecomp.exe"                  # 无 forge-2.0.0/exefs/subsdk9 时可直接对其核对插件导入
MOD_INSTALL = RECOMP_DIR / "mods"                           # <模组名>/romfs | exefs | cheats; load_order.txt 定顺序
DIST = ROOT / "dist"                        # 分发包根(mod.py build / pack 生成), 不入库
DIST_DEV = DIST / "dev"                     # 二次开发包 dist/dev/<模组名>-dev.7z(源码 + 公共构建环境)
DIST_RELEASE = DIST / "release"             # 直接可用包 dist/release/<模组名>.7z(整个 release/<模组名>/)
FORGE_LOADER = MOD_INSTALL / "forge-2.0.0" / "exefs" / "subsdk9"   # 本机 Forge 2.0.0 加载器(Switch/yuzu 发布包), forge_loader_check --loader 用
FORGE_TARGET_NAME = "armv7a-none-eabi"      # common/forge/armv7a-none-eabi.json 对应的目标三元组目录名
FORGE_TARGET_DIR = ROOT / "target"          # 所有 Forge 插件共用的 Cargo target 目录(.cargo/config.toml build.target-dir)


def mod_dir(name: str) -> Path:
    """mods/<name>, 例如 mod_dir("cat-food-lock")。"""
    return MODS / name


def plugin_elf(crate: str, profile: str = "release") -> Path:
    """共享 target 下的插件构建产物 ELF(lib<crate>.so), 供 forge_loader_check 与离线测试使用。"""
    return FORGE_TARGET_DIR / FORGE_TARGET_NAME / profile / f"lib{crate.replace('-', '_')}.so"
