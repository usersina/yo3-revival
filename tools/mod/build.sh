#!/usr/bin/env bash
# Builds the required 32-bit connection DLL, its injector and test helpers into tools/mod/build/ (mingw-w64; CC to
# override i686-w64-mingw32-gcc). `task build:dev` runs it; `task build:mod:ci` is the msvcrt build released bundles use.
case "${1:-}" in -h|--help) awk 'NR>1 && /^#/{sub(/^# ?/,""); print; next} NR>1{exit}' "$0"; exit 0 ;; esac
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build
CC=${CC:-i686-w64-mingw32-gcc}
python3 - > build/version.h <<'PY'
import json,os,subprocess,re,tomllib
# The default matches yo3-tunnel's build.rs ("<workspace version>-dev"), so dev DLLs pass the launcher's release check.
workspace=tomllib.load(open('../../Cargo.toml','rb'))['workspace']['package']['version']
version=os.environ.get('YO3_BUILD_VERSION',workspace+'-dev')
commit=os.environ.get('YO3_BUILD_COMMIT') or subprocess.check_output(['git','rev-parse','--short=12','HEAD'],text=True).strip()
assert len(version)<=64 and version.isascii() and not any(ord(c)<32 for c in version)
assert len(commit)<=40 and commit.isascii()
print('#define YO3_BUILD_VERSION '+json.dumps(version))
print('#define YO3_BUILD_COMMIT '+json.dumps(commit))
source=open('../../crates/yo3-tunnel/src/lib.rs').read()
print('#define YO3_MOD_ABI '+re.search(r'pub const MOD_ABI: u16 = (\d+);',source)[1])
PY
# -fno-optimize-sibling-calls: whether a hook's last call is a jump differs between compilers, and hid a wrong argument count
# here that crashed the released build (v0.1.85); without it every build behaves the same (test_hook_stack.py).
# -static-libgcc: gcc's runtime (64-bit division) linked in; as a DLL Windows doesn't have it (v0.1.36-v0.1.38).
"$CC" -O2 -fno-optimize-sibling-calls -Wall -Wextra -Werror -shared -static-libgcc -Wl,--kill-at -o build/yo3-auth.dll auth.c -lws2_32 -lwininet
"$CC" -O2 -Wall -Wextra -Werror -shared -Wl,--kill-at -o build/yo3-survey-fixture.dll survey-fixture.c -lws2_32
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-login-test.exe login-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-duel-snapshot-test.exe duel-snapshot-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-ui-state-test.exe ui-state-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-resolution-test.exe resolution-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-teardown-test.exe teardown-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-crash-log-test.exe crash-log-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-card-rows-test.exe card-rows-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-rental-return-test.exe rental-return-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-duel-numbers-test.exe duel-numbers-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-web-links-test.exe web-links-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-card-search-test.exe card-search-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-card-tag-words-test.exe card-tag-words-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-card-profile-test.exe card-profile-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-language-test.exe language-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-card-profile-hook-test.exe card-profile-hook-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-signout-test.exe signout-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-chain-stop-test.exe chain-stop-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-pile-look-test.exe pile-look-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-deck-rows-test.exe deck-rows-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-card-places-test.exe card-places-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-usable-lights-test.exe usable-lights-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-tag-slide-test.exe tag-slide-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-tag-deck-test.exe tag-deck-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-deck-name-test.exe deck-name-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-kept-test.exe kept-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-chat-lobby-test.exe chat-lobby-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-deck-reasons-test.exe deck-reasons-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-npc-chat-test.exe npc-chat-test.c
python3 words.py --check
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-say-test.exe say-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-tag-names-test.exe tag-names-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-player-select-test.exe player-select-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-added-cards-test.exe added-cards-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-avatar-items-test.exe avatar-items-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-survey-test.exe survey-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-new-types-test.exe new-types-test.c
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-auth-test.exe test.c -lws2_32 -lwininet -lwinmm -lshell32
# Link synthetic sites so the PE headers and callback relocation are valid on native Windows too.
python3 - <<'PY'
from pathlib import Path
Path('build/runtime-test.manifest').write_text('''<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.VC90.CRT" version="9.0.21022.8"
processorArchitecture="x86" publicKeyToken="1fc8b3b9a1e18e3b" /></dependentAssembly></dependency></assembly>''')
Path('build/runtime-test.rc').write_text('1 24 "runtime-test.manifest"\n')
PY
"$CC" -O2 -Wall -Wextra -Werror -Wl,-T,fixture-hooks.ld -o build/yo3-auth-direct-test.exe \
  test.c fixture-hooks.s -lws2_32 -lwininet -lwinmm -lshell32
"$CC" -O2 -Wall -Wextra -Werror -Wl,--image-base,0x600000,-T,fixture-hooks.ld \
  -o build/yo3-auth-relocated-test.exe test.c fixture-hooks.s -lws2_32 -lwininet -lwinmm -lshell32
i686-w64-mingw32-windres -I build build/runtime-test.rc -o build/runtime-test.o
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-auth-runtime-test.exe test.c build/runtime-test.o -lws2_32 -lwininet -lwinmm -lshell32
"$CC" -O2 -Wall -Wextra -Werror -DYO3_TEST_BAD_GAME_HOOK -o build/yo3-auth-guard-test.exe test.c -lws2_32 -lwininet -lwinmm -lshell32
i686-w64-mingw32-dlltool -d wsock32-ordinals.def -l build/wsock32-ordinals.a
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-auth-ordinal-test.exe test.c build/wsock32-ordinals.a -lws2_32 -lwininet -lwinmm -lshell32
"$CC" -O2 -Wall -Wextra -Werror -municode -o build/yo3-auth-launch.exe launch.c -lshell32
i686-w64-mingw32-dlltool -d missing-import.def -l build/missing-import.a
"$CC" -O2 -Wall -Wextra -Werror -o build/yo3-missing-import-test.exe missing-import.c build/missing-import.a
"$CC" -O2 -Wall -Wextra -Werror -shared -static-libgcc -Wl,--kill-at -o build/winmm.dll loader.c winmm-forward.c -ladvapi32 -lws2_32 -lwininet -luser32
