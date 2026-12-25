"""Replay the archived cheat tests with upstream Yuzu's real parser and DMNT VM.

The four sources listed in SOURCES live in common/dmnt-vm/upstream/ (hash-checked).
The VM is unmodified; the harness replaces logging and process-memory callbacks
with a sparse synthetic memory map. No emulator or save is accessed.
"""

import hashlib
from pathlib import Path
import subprocess
import sys
import unittest

from mhgu.paths import DMNT_VM_BUILD as WORK, DMNT_VM_UPSTREAM, mod_dir

HERE = mod_dir("monster-freeze") / "tests"
SOURCE_URL = "https://git.dawidpotocki.com/mirror/yuzu-mainline/plain/src/core/memory/"
SOURCES = {
    "cheat_engine.cpp": "d383c73d873dd73fccf18b47d792dca8dd11961c9dc774028f3cac33739695c8",
    "dmnt_cheat_vm.cpp": "62ae3ea9549bca0484c429f15a894ac444fdd70fd038e7ac856e6264ff0a56e1",
    "dmnt_cheat_vm.h": "6737002a34ea237fbc2bfa8c6608efbb724f39d9b71e0b814d09437c8f9a23d9",
    "dmnt_cheat_types.h": "283c66a364df8815a300a8560956ceb5e19157bac5eeab6e65ef68d989ad18f8",
}

COMMON = """#pragma once
#include <algorithm>
#include <array>
#include <cctype>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <memory>
#include <optional>
#include <string>
#include <string_view>
using u8 = uint8_t;
using u16 = uint16_t;
using u32 = uint32_t;
using u64 = uint64_t;
using VAddr = u64;
"""

DRIVER = r"""#include <iostream>
#include <sstream>
#include <stdexcept>
#include <unordered_map>
#include "core/memory/dmnt_cheat_vm.h"
namespace Core::Memory {
class TextCheatParser {
public:
    std::vector<CheatEntry> Parse(std::string_view data) const;
};
#include "parser.inc"
}
using namespace Core::Memory;
struct Memory final : DmntCheatVm::Callbacks {
    std::unordered_map<u64, u8> bytes;
    std::vector<std::pair<u64, u64>> ranges;
    u64 keys = 0;
    size_t log_count = 0;
    bool valid(u64 addr, u64 size) const {
        for (const auto& [base, length] : ranges)
            if (addr >= base && addr + size <= base + length) return true;
        return false;
    }
    void MemoryReadUnsafe(VAddr addr, void* data, u64 size) override {
        if (!valid(addr, size)) throw std::runtime_error("unsafe native VM read");
        auto* dest = static_cast<u8*>(data);
        for (u64 i = 0; i < size; ++i) dest[i] = bytes[addr + i];
    }
    void MemoryWriteUnsafe(VAddr addr, const void* data, u64 size) override {
        if (!valid(addr, size)) throw std::runtime_error("unsafe native VM write");
        const auto* source = static_cast<const u8*>(data);
        u64 value = 0;
        for (u64 i = 0; i < size; ++i) {
            bytes[addr + i] = source[i];
            value |= static_cast<u64>(source[i]) << (i * 8);
        }
        std::cout << "W " << addr << ' ' << size << ' ' << value << '\n';
    }
    u64 HidKeysDown() override { return keys; }
    void PauseProcess() override { throw std::runtime_error("unexpected pause opcode"); }
    void ResumeProcess() override { throw std::runtime_error("unexpected resume opcode"); }
    void DebugLog(u8, u64) override {}
    void CommandLog(std::string_view) override {
        if (++log_count > 1000000) throw std::runtime_error("nonterminating native VM");
    }
};
int main() {
    try {
        u64 base, keys, byte_count, range_count;
        std::cin >> base >> keys >> byte_count >> range_count;
        auto memory = std::make_unique<Memory>();
        memory->keys = keys;
        for (u64 i = 0, addr, length; i < range_count; ++i) {
            std::cin >> addr >> length;
            memory->ranges.emplace_back(addr, length);
        }
        for (u64 i = 0, addr, value; i < byte_count; ++i) {
            std::cin >> addr >> value;
            memory->bytes[addr] = static_cast<u8>(value);
        }
        std::string text;
        std::getline(std::cin, text, '\0');
        const auto entries = TextCheatParser{}.Parse(text);
        if (entries.empty()) throw std::runtime_error("native parser rejected cheat");
        DmntCheatVm vm{std::move(memory)};
        if (!vm.LoadProgram(entries)) throw std::runtime_error("native VM program too large");
        std::cout << "P " << entries.size() << ' ' << vm.GetProgramSize() << '\n';
        CheatProcessMetadata metadata{};
        metadata.main_nso_extents.base = base;
        vm.Execute(metadata);
        return 0;
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
"""


def put(relative, text):
    target = WORK / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="ascii", newline="\n")


def build():
    source = {}
    for name, digest in SOURCES.items():
        path = DMNT_VM_UPSTREAM / name
        raw = path.read_bytes()
        if hashlib.sha256(raw).hexdigest() != digest:
            raise ValueError(f"Unexpected upstream source: {path}; expected {SOURCE_URL + name}")
        source[name] = raw.decode("ascii")
    for name in ("dmnt_cheat_vm.cpp", "dmnt_cheat_vm.h", "dmnt_cheat_types.h"):
        put("core/memory/" + name, source[name])
    engine = source["cheat_engine.cpp"]
    name_function = engine[engine.index("std::string_view ExtractName("):
                           engine.index("} // Anonymous namespace")]
    parser = engine[engine.index("std::vector<CheatEntry> TextCheatParser::Parse("):
                    engine.index("CheatEngine::CheatEngine(")]
    put("parser.inc", engine.split("\n\n", 1)[0] + "\nnamespace {\n" + name_function
        + "}\n" + parser)
    put("common/common_types.h", COMMON)
    put("common/assert.h", '#pragma once\n#include <stdexcept>\n'
        '#define UNREACHABLE_MSG(...) throw std::runtime_error("invalid condition depth")\n')
    put("common/scope_exit.h", """#pragma once
#include <utility>
template<class F> struct ScopeExit {
    F fn;
    ~ScopeExit() { fn(); }
};
struct ScopeExitTag {};
template<class F> auto operator+(ScopeExitTag, F&& fn) {
    return ScopeExit<F>{std::forward<F>(fn)};
}
#define SCOPE_EXIT auto scope_exit = ScopeExitTag{} + [&]()
""")
    put("fmt/printf.h", """#pragma once
#include <string>
namespace fmt {
template<class... Args> std::string format(const char*, Args&&...) { return {}; }
}
""")
    put("driver.cpp", DRIVER)
    vswhere = Path("C:/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe")
    vs = subprocess.check_output([str(vswhere), "-latest", "-products", "*", "-requires",
                                  "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                                  "-property", "installationPath"], text=True).strip()
    if not vs:
        raise ValueError("MSVC C++ build tools are required")
    vcvars = Path(vs) / "VC/Auxiliary/Build/vcvars64.bat"
    put("build.cmd", f'@echo off\ncall "{vcvars}" >nul\nif errorlevel 1 exit /b 1\n'
        'cl.exe /nologo /std:c++20 /EHsc /W3 /I . driver.cpp '
        'core/memory/dmnt_cheat_vm.cpp /Fe:yuzu_vm.exe\n')
    subprocess.run(["cmd.exe", "/d", "/c", str(WORK / "build.cmd")], cwd=WORK, check=True)
    return WORK / "yuzu_vm.exe"


def execute_text(exe, text, memory, *, keys=0):
    lines = [f"{memory.base} {keys} {len(memory.data)} {len(memory.ranges)}"]
    lines += [f"{base} {size}" for base, size in memory.ranges]
    lines += [f"{address} {value}" for address, value in memory.data.items()]
    raw = "\n".join(lines) + "\n" + text
    result = subprocess.run([str(exe)], input=raw, capture_output=True, text=True,
                            check=True, timeout=10)
    first_write = len(memory.writes)
    for line in result.stdout.splitlines():
        fields = line.split()
        if fields[0] == "W":
            address, size, value = map(int, fields[1:])
            memory.write(address, value, size)
    return memory.writes[first_write:]


def main():
    exe = build()
    sys.path.insert(0, str(HERE))
    import test_monster_freeze as tests

    text = tests.freeze.CHEAT.read_text(encoding="ascii")
    memory = tests.fixture()
    execute_text(exe, text, memory, keys=0x20C0)
    assert len(tests.freeze.installation_entries(text.encode("ascii"))) == 3
    assert [memory.read(actor + tests.freeze.MOTION_COUNT) for actor in tests.ACTORS[:2]] == [0, 0]
    assert memory.read(memory.base + tests.freeze.MARKER) == tests.freeze.MAGIC
    assert [memory.read(memory.base + tests.freeze.RECORDS + index * tests.freeze.RECORD_SIZE)
            for index in range(2)] == list(tests.ACTORS[:2])
    for address, word in tests.freeze.EVIDENCE.items():
        assert memory.read(memory.base + address) == tests.freeze.patched_sites().get(address, word)
    assert not execute_text(exe, text, memory, keys=0)
    execute_text(exe, text, memory, keys=0x80C0)
    assert [memory.read(actor + tests.freeze.MOTION_COUNT) for actor in tests.ACTORS[:2]] == [1, 1]
    print("PASS: actual Yuzu parser/VM installs all three entries and freezes/restores both actors",
          flush=True)

    def native_execute(entries, memory, *, keys=0, poison=True):
        sections = []
        for index, entry in enumerate(entries):
            sections.append(f"[test {index}]")
            sections += [" ".join(f"{word:08X}" for word in command) for command in entry]
        return execute_text(exe, "\n".join(sections) + "\n", memory, keys=keys)

    tests.execute = native_execute
    import test_monster_position_latch as positions
    suite = unittest.TestSuite((unittest.defaultTestLoader.loadTestsFromModule(tests),
                                unittest.defaultTestLoader.loadTestsFromModule(positions)))
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
