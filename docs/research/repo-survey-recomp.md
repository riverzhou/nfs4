# Reference-repo survey: `NFS3` (Buyukcaglar) and `nfs-recompiled`

Research input for the Rust rebuild of *Need for Speed 4: High Stakes* (NFS4) in `D:\GitHub\nfs4`.
Scope: read the **source** of both static-recompilation projects and extract what a rebuild can borrow,
what it must avoid, and what an IDA-seeded lift of our own `nfs4.exe` would require.

| | NFS3 (A) | nfs-recompiled (B) |
|---|---|---|
| Path | `D:\GitHub\NFS3` | `D:\GitHub\nfs-recompiled` |
| Revision surveyed | `d6216f7` ("v1.3.1", 2026-12-08) | `ff9f664` ("Add BSD 3-Clause License file") |
| Licence | MIT (port code only; no game data, no generated code in repo) | BSD-3-Clause (but retail `nfs3.exe`, `eacsnd.dll`, `softtria.dll`, `voodoo2a.dll` **and** 124 MB of translated C++ are committed) |
| Games | NFS3 HP + Modern Patch v1.6.1 | NFS II SE, NFS III HP |
| Output language | C (one function per guest function), GCC/Clang, big- and little-endian | C++17, x86-64 little-endian only |
| Execution model | `Cpu*` threaded through every lifted function; guest registers in C locals; guest memory = flat arena | every instruction expands to statements over a global `x86::CPU`; guest memory = `memcpy` accessor into a mapped arena |
| Status | shipped v1.3.1 on Windows/PS3/PS Vita | "toy project… but it works"; NFS3 screenshots in repo |
| Reusable for NFS4 | very high (front end, emitter, CPU model, native-module boundary, determinism harness) | medium-low (contract shapes, Win32/Glide→GL ideas, hazard catalogue) |

Citation convention: `A:path:line` = `D:\GitHub\NFS3\path`, `B:path:line` = `D:\GitHub\nfs-recompiled\path`.
Numbers marked **[measured]** were produced during this survey by running A's front end and emitter on
`D:\GitHub\nfs4\re\ida\bin\nfs4.exe` (see §3.2 and Appendix B); everything else is read from source.

> **Why either repo matters to us.** NFS4 is the same engine lineage as NFS3: Watcom C/C++ 32-bit
> (`strings.json` @ `0x559a09` = `"WATCOM"`), a `drivers\*.dll` + `\thrash.ini` renderer-plug-in model
> (`A`'s `src/thrash/thrash.c:1-10`, our `strings.json` @ `0x59a770` `ThrashDriver`, `0x59a784`
> `drivers\`, `0x59a790` `\thrash.ini`), DirectDraw for 2D, `eacsnd.dll` for sound, and Win32 as the
> only OS surface (224 imported functions in NFS4 vs 207 in NFS3).

---

## 0. Executive verdict

1. **A is a real compiler, not a script.** `A:tools/lifter` (~3.1 kLOC of Python: `analysis.py` 463,
   `emit.py` 1992, `lift.py` 144, `preserve.py` 404, plus three diagnostics) is a two-stage static
   recompiler: a code-discovery front end driven by PE *base relocations*, and an emitter that keeps
   guest registers/flags/x87 stack in C locals using whole-program liveness and a proven
   register-preservation analysis. It produced a shipped port on three platforms.
2. **A's architecture is the one to copy.** The five decisions that make it work are: (a) guest memory
   is a flat arena and guest addresses are 32-bit offsets, never host pointers; (b) one C function per
   guest function, `Cpu*` threaded through, registers held in locals and spilled only across calls;
   (c) the *only* native boundaries are the two plug-in DLLs (`_THRASH_*`, `_iSNDdirect*`) and the
   Win32 import table — everything else is lifted; (d) an IAT slot's value dispatches to itself, so
   guest calls through the import table land in a single dispatch routine; (e) a deterministic mode
   that hashes guest memory, renderer commands, native-side effects and audio every frame, so
   "did my change break the translation?" is a hash comparison, not a play-test.
3. **B is a hand-tuned per-executable translator with almost no safety net.** Linear sweep with
   heuristic re-alignment (`B:disasm/disassembler.py:33`), manual `DATA_SEGMENTS`,
   `SPLIT_INSTRUCTIONS`, `SKIP_INSTRUCTIONS`, `MERGE_ROUTINES`, `THREAD_SEGMENTS` tables per exe
   (`B:disassemble_nfs3hp.py:8-79`), per-instruction C++ with no liveness, calls that `esp -= 4`
   without storing a return address (`B:disasm/codegen/subroutine.py:5-12`), indirect calls through a
   hash map with unchecked `find()` (`B:include/lib/winapp.h:167`), and one global mutex as its
   thread model. It works, but it is 85 MB of generated code for NFS3 and its correctness depends on
   the maintainer having hand-listed every ambiguous address range.
4. **Empirically, A's front end + emitter already covers NFS4 almost completely** **[measured]**:
   7,347 functions discovered (IDA: 6,369), 96.8 % of `.code` decoded, 244 jump tables (1,932
   entries), and **7,347/7,347 functions emit without a single exception**; the only unsupported
   mnemonics in the whole executable are `fsincos` (13 sites) and `verr` (6 sites). Seeded with IDA's
   function list as extra roots, all 6,369 IDA functions plus 515 extra entries are found (6,884
   functions, 96.6 %).
5. **Recommendation:** port A's *toolchain and runtime architecture* to Rust, lift `nfs4.exe`
   ourselves, and keep natively implemented only the three clean interfaces (THRASH renderer → our
   Vulkan `nfs4-gfx`, `eacsnd` → SDL3 audio, Win32 → `nfs4-engine` HLE). Do **not** attempt a full
   HLE reimplementation of 1.55 MB of Watcom game code, and do **not** copy B's codegen model.

---

## 1. NFS3 (Buyukcaglar) — a shipped Watcom-x86 static recompiler

### 1.1 Shape of the repository

```
A:tools/lifter/          analysis.py  emit.py  lift.py  preserve.py  census.py  shapes.py  peek.py
A:tools/                 import_disc.py fetch_deps.py buildid.py det_check.py release.py
                         bench_manifest.py prof_summary.py pe_audit.py make_art.py
A:tools/ps3/, tools/vita/  console drivers, packaging
A:src/x86/               x86.h  x86.c  x86_module.h  x86_trace.h      <- CPU model the generated code uses
A:src/runtime/           core.c sched.c galloc.c win_kernel.c win_user.c win_misc.c win_module.c
                         dinput.c win_sock.c native.c  (rt.h plat.h audio.h input.h)
A:src/thrash/            thrash.c gfx.h gfxcap.c vjob.h thrash_vjob.h  <- native renderer driver
A:src/sound/             eacsnd.c                                     <- native sound back end
A:src/platform/          pc/ ps3/ vita/ + net_bsd.c keyq.c audio_null.c
A:src/online/            online.c tls.c (nfs3.xyz lobby over mbedTLS)
A:docs/                  BUILDING.md FEATURES.md RELEASE_NOTES_*.md
```

109 files, ~24 kLOC of hand-written code; `src` is 942 KB. The generated game code is **never in the
repo**: `A:docs/BUILDING.md:5-7` — "Everything you make lands in `_work/`, which git ignores. Never
share `_work/`: it holds the game's data and the code translated from its program."

### 1.2 What "static recompiler" means here

Two stages, no runtime interpreter:

1. **Discovery + analysis** (`A:tools/lifter/analysis.py`): parse the PE, find instruction boundaries,
   functions, jump tables; build per-function instruction lists.
2. **Emission** (`A:tools/lifter/emit.py`): for each guest function, write one C function
   `void nfs3_<addr>(Cpu *X86_RESTRICT c)` whose body is a sequence of labelled blocks of straight-line
   C over the `Cpu` struct (`A:src/x86/x86.h:31`) and the arena accessors.

There is no IR and no optimisation pass; correctness comes from *bit-exact x86 semantics per
instruction* plus a handful of program-wide analyses that decide what may live in a host register.
`lift.py` is the driver: analyse → flag liveness → register liveness (+ preservation proof) → emit.

Generated layout (`A:tools/lifter/lift.py:60-90`):

| File | Contents |
|---|---|
| `<prefix>_lifted.h` | `void nfs3_<addr>(Cpu *c);` for every entry; plus `native_<addr>` / `<addr>_lifted` declarations for the 13 routines with native versions |
| `<prefix>_NNN.c` (96 by default, `--files`) | `#define X86_LOCAL_REGS 1` then the functions, ~60–80 per file |
| `<prefix>_table.c` | `X86FuncEntry funcs[]`, `X86ImportEntry imports[]`, the `X86Module` descriptor, and two tables for the native-version checker |
| `<prefix>_lift_manifest.json` | sha256 of the input exe and of the lifter sources, options, native list, unsupported-instruction count |

### 1.3 Front end: `analysis.py` (463 lines)

The whole design hinges on **PE base relocations as the oracle for "this immediate/displacement is an
address"**. NFS3's patched `nfs3.exe` carries them; our `nfs4.exe` carries **52,530** of them
(measured from its `.reloc` section), which is why the approach transfers.

* **Image model** (`A:tools/lifter/analysis.py:61-120`): sections loaded flat at `ImageBase`; the first
  `IMAGE_SCN_CNT_CODE` section becomes `code_lo..code_hi`; `relocs` is the set of addresses pointed at
  by `IMAGE_REL_BASED_HIGHLOW` entries; `imports` maps IAT slot address → `(DLL, name)`; `exports`
  likewise. `u32(a)` reads little-endian from any section.
* **Lift-time patches** (`analysis.py:44-59`, `apply_patches` at 96): a tiny, *verified* list of
  byte edits (NFS3 ships exactly one: default camera selection). Length and original bytes are
  checked; the relocation set is adjusted. This is the only "self-modifying code" story: nothing at
  run time, everything at lift time, explicitly enumerated.
* **Decoding** (`analysis.py:140-165`): capstone 32-bit, `detail=True`, operands normalised to
  tuples `("r"|"i"|"m", …)`; string mnemonics get their `rep`/`repne` prefix recovered from the raw
  bytes because capstone 5.0.7 drops `F2` on some forms (`analysis.py:157-166`).
* **Trial decoding** (`explore`, `analysis.py:253-332`): a worklist walk from a candidate root. The
  first stretch up to the first `call` is judged strictly ("hard"): any undecodable byte, any
  out-of-code target, any `SUSPECT` mnemonic (`in/out/hlt/iret/retf/…`, `analysis.py:20-26`) rejects
  the root as data. Past a call the bytes may be junk after a non-returning function, so failures only
  end that path. `FILLER` (`analysis.py:28`) recognises Watcom/`int3` padding during the sweep.
* **Overlapping instructions**: Watcom's hand-written string routines jump *into the middle* of an
  instruction (`66 a9 89 cf` = `test ax, 0xcf89` hiding `mov edi, ecx`). The walker accepts such an
  instruction when it is a branch target and ends exactly where an instruction of the covering stream
  begins, recording it in `self.overlaps` so byte ownership stays with the covering instruction
  (`analysis.py:288-300`, `commit` at 316-330). **NFS4 has the same idiom** **[measured]**: the only
  three overlapped instructions in the whole executable are `test ax, 0xcf89` at `0x54c428`,
  `0x54c45d`, `0x55164d`.
* **Jump tables** (`table_of`, `analysis.py:216-227`): a `jmp dword ptr [index*4 + T]` where the
  displacement itself is relocated, no base register, scale 4. Entries are read while they are
  relocated and point into code and are not themselves referenced (`read_table`, 201-215). NFS4
  **[measured]**: 244 tables / 1,932 entries; largest 64 entries at `0x5caa44`, 31 at `0x43cb18`.
* **Roots and fixpoint** (`run`, `analysis.py:334-378`): entry point + exports are strong roots; then
  three weak-pointer sources feed a fixpoint: immediates that are relocated (`imm_reloc`), code
  pointers stored in data sections, and pointers held in data embedded in `.code` (`codedata`).
  Weak candidates are accepted only if they decode as code; rejections are counted (NFS4
  **[measured]**: 74 rejected pointers, e.g. `0x589a00` "does not decode as code (imm)").
* **Sweep** (`analysis.py:380-416`): after the fixpoint, lift anything else that decodes and is not
  filler — dead code and code reached only through computed pointers. Costs size, removes a class of
  runtime surprises. NFS4 **[measured]**: 874 extra entries unseeded, 377 when seeded with IDA roots.
* **Partition** (`analysis.py:417-441`): split the instruction graph into functions at entry points,
  treating a direct `jmp` to another entry (and not to a jump-table target) as a tail call. Blocks
  reachable from two entries are duplicated into both — the emitter prints this as "lifted instr >
  instructions".

Quality gates in the same tree: `census.py` prints discovery statistics (coverage, indirect jmp/call
counts, segment-relative memory uses, largest functions, rejected samples, uncovered runs),
`peek.py` hex+dumps around an address, `shapes.py` prints operand-shape histograms per mnemonic (used
to decide which forms the emitter must support).

### 1.4 Emitter: `emit.py` (1,992 lines)

`lift.py:36-45` reports the numbers that drive the design: flag-liveness rounds, register-liveness
rounds, how many functions may be called indirectly, average preserved registers per function, and how
many functions have an unknown `ret N`.

**(a) Register and flag model.** Each emitted function begins

```
void nfs3_<addr>(Cpu *X86_RESTRICT c) {
    X86_ENTER(0x<addr>);
    X86_LOADM(0x<flag mask>, 0x<reg mask>);
    …
```

`X86_LOADM` (`A:src/x86/x86.h:375-384`) copies the guest registers *that the function reads before
writing* into locals `r_eax…r_edi`, and the flags it reads into `f_cf…f_of`; `X86_SPILL*/X86_RELOAD*`
write them back only where another function can observe them. `X86_CALLM(s,r,rs,rr,e)` spills exactly
the flags/registers the callee reads and reloads exactly those the caller reads after the call — the
masks are compile-time constants emitted by the lifter. `localize()` (`emit.py:1316-1354`) rewrites the
generated body: `X86_LOADM` after `X86_ENTER`, every `return;` → `X86_RET()`, every call to a lifted
function / import / helper → `X86_CALL(...)` (full spill), helper calls that only touch flags →
`X86_FLAGCALL(...)`.

**(b) Flag liveness** (`Lifter.liveness`, `emit.py:345-427`): per-function backwards dataflow over the
6 arithmetic flags with `flag_effect()` (`emit.py:76-156`) as the transfer function, then propagation of
requirements along calls/tail jumps/indirect calls until a fixpoint. Only the flags actually read are
computed, which is why the generated code is not swamped by `AF`/`PF` computation. `emit.flags()`
(`emit.py:654-679`) emits each flag with its exact x86 rule (e.g. `CF` for `add` is `r < a`, `OF` is
`((a ^ r) & (b ^ r)) >> 31`, `AF` is `((a ^ b ^ r) >> 4) & 1`), and `PAR(r)` is a 256-byte table
(`x86.h:182`). `inc`/`dec` keep `CF`; shifts compute `CF`/`OF` only when live.

**(c) Register liveness and the preservation proof** (`reg_liveness`, `emit.py:441-529`;
`preserve.py`, 404 lines): the same dataflow over the 8 GPRs, with the rule that an indirect call reads
every register, but functions that *can* be called indirectly only have to return `EAX`/`EDX` and
preserve `EBX/EBP/ESI/EDI` (the Windows callback contract). Then `preserve.analyse()` (`preserve.py:159`)
proves, per function, which registers come back unchanged and how many bytes its `ret N` pops, using a
forward symbolic pass over the instruction list with stack offsets relative to the entry `ESP`
(documentation at `preserve.py:1-30`: pushes/pops, `mov ebp,esp`, `leave`, `add/sub esp`, `lea
esp,[ebp±k]`, call results, and the greatest-fixed-point treatment of recursion). A caller may
therefore keep a preserved register in its own local across the call (`X86_CALLM`'s reload mask
excludes it). This is the single most valuable idea in the repo for a *fast* recompiled core: it turns
Watcom's `push ebx … pop ebx` prologues into "no spill at all" without trusting the ABI.

**(d) Calls, tail calls, returns.** Lifted↔lifted calls are direct C calls: the guest return address is
pushed for stack fidelity (`PUSH32(c, next)`), then `X86_CALLM`; `ret N` becomes
`ESP += 4+N; X86_RETM(flagmask, regmask, preserved)`. A tail `jmp` to another entry becomes
`X86_TAILM(...)` (no C stack growth). A `jmp` inside the function becomes `goto L_<addr>`. This keeps
the guest stack coherent — needed for the profiler (`x86_prof_ret`), the call-chain trace, and any
guest code that reads `[esp]`.

**(e) Indirect calls / computed jumps.** `X86_TICK(); x86_icall(c, t);` for an indirect `call`, and
`x86_icall(c, t); return;` for an indirect tail jump. `x86_icall` (`A:src/runtime/core.c:809-832`)
resolves in three ranges: (1) a 16-bit per-byte dispatch map `g_fn_map[addr - code_lo]` → function
index → `fn(c)`; (2) the host-function table (`HOST_FN_BASE 0x00100000`, 4-byte spacing,
`core.c:24-30`, `rt_host_fn` at 834) so the guest can hold pointers to *native* code (callbacks,
`GetProcAddress` results, driver tables); (3) the IAT slot range. Anything else is a **fatal error that
names the address**: `"indirect call to %08x: not a known function entry (add it as a lifter root)"`
(`core.c:814`) — the best possible debugging affordance for a project like ours.

**(f) Imports.** A `call [IAT slot]` is emitted as `PUSH32(next); X86_TICK(); x86_imports[k](c);` where
`k` is the import index and `x86_imports[]` is filled at load time by `find_hle(dll, name)`
(`core.c:871-881`, tables `hle_kernel32/hle_user32/hle_misc/hle_sched/hle_user/hle_module/hle_dinput/
hle_sock`). Unimplemented imports get a per-slot stub that logs once at load and then fatals with
`"unimplemented import %s.%s (called from %08x)"` when first called (`core.c:858-869`) — no silent
wrong behaviour. Each import is a C function that reads stdcall arguments from the guest stack with
`ARG(n)` and leaves through `RET(nargs, value)` (`A:src/runtime/rt.h:15-19`).

**(g) x87.** The model is `Cpu.ftop` + `double st[8]` (`x86.h:31-45`) with helpers in `x86.c`
(`x87_round` 207, `x87_toint` 224, `x87_fld64/fistp64`, `x87_ld80/st80`, `x87_fnsave/frstor`,
`fprem`, `f2xm1`, `fscale`, `fyl2x`, `sqrt`, trig). Three notable touches:
  * **`__CHP` in place** (`find_chp`, `emit.py:296-306`; use at `emit.py:923`): Watcom's truncate
    helper (`push 0xc3f; fnstcw [esp+2]; fldcw [esp]; frndint; …`) is recognised by exact byte
    sequence and inlined as `ST(0) = x87_trunc_i(ST(0))` with the stack bytes reconstructed, so the
    x87 block is not broken at the call. For NFS4 the NFS3-specific address does not match
    **[measured]** (`find_chp` → `None`), so calls to NFS4's `__CHP` stay ordinary calls — correct,
    slightly slower; a Rust lifter must find `__CHP` by *semantics* (`frndint` plus the
    `fnstcw`/`fldcw` control-word dance), not by a fixed address.
  * **Float compare fusion** (`FCMP_FIRST`/`FCMP_JCC`, `emit.py:221-227`; use in `function()` at
    1160-1181): the Watcom idiom `fcom* ; fnstsw ax ; sahf ; jcc` becomes one `x87_cmp` into a
    `uint16_t x87_cc` plus `if (x87_cc & 0x…)`, and the `fnstsw`/`sahf` are dropped when their
    results are dead. NFS4 is dense in this idiom **[measured]**: 1,751 `fnstsw` + 1,747 `sahf` +
    1,676 matched 4-instruction idioms.
  * **x87 stack in C locals per straight-line block** (`x87_localize_fn`, `emit.py:1836-1990`;
    `_Block` at 1374-1466): inside a block (which ends at a label, call, return, trap), the depth
    relative to the block start is known, so `ST(i)` becomes a local `double fx<slot>`; slots read
    before being written are loaded from `Cpu` and written back at the block end, and the run-time top
    is patched. Falls back to the plain `ST(i)` form for `fistp qword`, `fnsave/frstor/fninit`
    (`_X87_BARRIER`, `emit.py:1351`). NFS4 would benefit: 10,701 `fld` + 6,042 `fmul` + 8,482 `fstp`
    **[measured]**, i.e. x87 traffic dominates.

**(h) Stack frames as locals** (`frame_slots`, `emit.py:1591-1706`; `slot_plan` 1094): a forward pass
computes `ESP` relative to the entry for every instruction (accounting for `push/pop`, `pushal`,
`add/sub esp`, `lea esp,[ebp±k]`, `mov esp,ebp`, and callee `ret N` pops), then turns 4-byte frame
slots into C locals `sl_<offset>` / `sf_<offset>` where the lifted operand code can be rewritten safely
(`slot_code`, 1711). Off by default (`FRAME_SLOTS`, `emit.py:1524`) because it measured no gain on
PS3; the machinery is still worth reading as a template for "prove the stack slot is not aliased".

**(i) Float load batching** (`float_load_batches`, `emit.py:1771-1809`; `FQ_LD/FQ` in `x86.h:155-168`):
runs of independent `fld dword` are issued as "store N words to N distinct stack slots, then load N
floats", to avoid the Cell PPU's load-hit-store stalls. Host-specific; not needed on x86-64 but a good
example of keeping a target-specific trick behind a macro so the reference build stays clean.

**(j) Escapes.** Anything the emitter cannot express becomes
`TRAP(addr, "unsupported instruction")`, which logs and aborts with the guest address — never a wrong
result. `lift.py` prints the unsupported histogram and per-mnemonic first example at the end of every
run (`lift.py:126-137`).

**(k) Determinism hooks.** With `X86_DET_TICKS` every guest call site calls `x86_det_tick`, which
advances a virtual clock and yields every 1,000 ticks (`x86.h:73-80`, `core.c:53-56`) — so a run's
timing and thread interleaving depend only on guest behaviour, which is what makes the frame-hash
comparison in §1.7 reproducible.

### 1.5 CPU model: `src/x86/x86.h` (444 lines) + `x86.c` (450 lines)

* **One struct, no globals**: `Cpu { r[8]; cf,pf,af,zf,sf,of,df,idf; fs_base; ftop; fcw,fsw; double
  st[8]; int64_t sti[8]; uint8_t stiv[8]; uint64_t mm[8]; stack_lo/hi; thread_id; void *host; }`
  (`x86.h:31-45`). `sti`/`stiv` keep an `fild m64` value bit-exact past 2^53 so `fistp qword` round
  trips (a real NFS3/NFS4 pattern in 64-bit timers).
* **Guest memory**: `extern uint8_t *x86_mem`, accessors `x86_ld8_…x86_st64_` that byte-swap on
  big-endian hosts (`X86_LE16/32/64`, `x86.h:14-40` and 125-180). Guest addresses are `uint32_t`
  offsets, never host pointers. Stores go through `uint8_t*` so the compiler must not assume
  no-aliasing; `X86_RESTRICT` on the `Cpu*` and a per-function `uint8_t *const x86_m` copy recover the
  performance that would otherwise be lost (`x86.h:48-58`, 334-380).
* **Segments**: only `fs`/`gs` are modelled, as `c->fs_base` added in `ea()` (`emit.py:586-597`); the
  TEB is a 4 KiB guest allocation with `ExceptionList`, stack bounds, `Self`, `ClientId`
  (`core.c:967-986`). `mov` to/from `cs/ds/es/ss` is emitted as `;` (`emit.py:711`).
* **Flags**: individual 1-bit fields plus `x86_get_eflags/x86_set_eflags` (`x86.h:181-194`), with
  EFLAGS bit 21 (ID) kept because the game's CPUID probe toggles it.
* **x87 rounding**: `X87_RND_MAGIC` fast paths for round-to-nearest and truncate, guarded by range
  (`|v| < 2^51`), with a **self-test at start-up** comparing fast and reference paths over boundaries,
  ties, signed zeros, infinities, NaNs and all four rounding modes (`x86.h:246-292`, `x86.c:239-290`,
  called from `core.c:1010`). This is the pattern to copy for any fast-math shortcut: prove it at
  boot, every boot.
* **MMX**: 8 × 64-bit registers, ~20 helpers (`mmx_paddw…punpckhdq`, `x86.h:311-331`), because the
  game's `memmove` and sound mixer are MMX.
* **Helpers**: string ops with `rep`/`repne` and `DF` (`x86.c:98-157`), `div/idiv` 8/16/32 with the
  divide-error behaviour, `shld/shrd/rcl/rcr`, `bsf/bsr`, `rdtsc`, `cpuid`.

### 1.6 Runtime: guest process model

**Memory.** One arena, default 192 MB (`rt.h:52`), allocated by the platform (`plat_alloc_arena`). The
PE is *loaded as data* into it: `load_image` (`core.c:915-965`) checks `SizeOfImage`/`AddressOfEntry`
against the module descriptor, copies every raw section to `base + VirtualAddress`, and then verifies
the whole file against a size+FNV-1a-64 constant (`GUEST_EXE_SIZE 1698304`, `GUEST_EXE_FNV
0x43b4c48eea3c5843`, `core.c:890-891`) with a user-facing message if the folder holds the wrong
`nfs3.exe`. A guest heap (`galloc.c`, 97 lines) hands out ranges above the image with host-side
bookkeeping (first-fit, 16-byte aligned, zero-filled); thread stacks (256 KiB guest,
`sched.c:33`) and TEBs come from it.

**Dispatch/thunks.** Three tables, all described in §1.4(e): `g_fn_map` (byte → function index+1),
`g_host_fns` (native functions given fake guest addresses), `x86_imports` (index → HLE function). The
trick that makes the IAT work without per-slot patching: at load, each import slot is written with *its
own address* (`ST32(m->imports[i].slot, m->imports[i].slot)`, `core.c:959`), so a guest
`call [slot]` reads the slot, jumps to the same address, and `x86_icall` maps that address back to the
import index. Native→guest calls go through `rt_call(c, target, nargs, ...)` (`core.c:846-857`) which
pushes stdcall arguments plus a sentinel return address and dispatches.

**Threads.** Every guest thread runs on its **own host thread** (so the guest call chain lives on the
host stack), but only the thread holding the *run token* executes; the token moves at blocking calls
and after a 1 ms slice (`sched.c:1-16`, `SLICE_US` at 26). Only the token holder touches guest state or
the scheduler tables, so no locks are needed inside the runtime. Imports that block (`WaitForSingleObject`,
`Sleep`, `GetMessage`, critical sections, socket waits) hand the token over. A "parallel region"
mechanism (`rt_par_begin/end`, `rt.h:90-100`) lets a thread run beside the token holder for code the
game already serialises itself (the sound mixer). This model is what makes a 1999 multithreaded game
runnable *deterministically* and is directly reusable for NFS4 (which also uses `CreateThread`,
critical sections and a sound thread).

**Time.** `GetTickCount`/`timeGetTime` return `rt_guest_ms()` and yield (`win_kernel.c:361`,
`win_misc.c:60`); an optional fixed clock (`NFS3_FIXCLOCK`, `core.c:445-467`) advances 1/60 s per
presented frame so benchmark runs are frame-rate independent.

**Files, registry, saves.** Guest paths are virtualised: `guest_full()` canonicalises
`C:\NFS3\...` (`win_kernel.c:44-66`), `rt_host_path()` maps them under the host game folder, applies
case-insensitive component matching for console filesystems (`fix_case`, `win_kernel.c:68-115`), and
redirects a whitelist of user-data paths (`fedata/config`, `fedata/stats`, replays/ghosts) to a separate
`USER` root so game files are never written (`win_kernel.c:120-200`, `g_user_paths`). Registry is
deliberately *not* emulated: `RegOpenKeyExA`/`RegQueryValueExA` return "not found"
(`win_misc.c:45-48`), so the game falls back to its defaults; the port's own options live in
`USER/port.txt` (`rt_cfg_str/int`, `core.c:675-735`).

**Networking.** Winsock is real host sockets, one-to-one for TCP/IP; IPX is emulated as a virtual
network carried in UDP (`win_sock.c:1-30`), with node = IPv4 address and ports 21800-21815, so LAN
play works with zero configuration across PC/PS3/Vita. Online play adds a relay through the author's
lobby over mbedTLS (`src/online/`). NFS4 moved from IPX to a TCP/IP "Network Play System" (our
`strings.json` @ `0x59a7d8` `SOFTWARE\Electronic Arts\Network Play System\DLL`, 25 `WSOCK32`
imports), so we need the TCP/UDP half, not the IPX shim.

### 1.7 Native modules: the only place where hand-written code replaces the game

This is the architectural decision that makes the port tractable. Instead of reimplementing the
engine, A reimplements exactly the two **plug-in DLL ABIs** the game loads, plus Win32:

* `LoadLibraryA` maps any path containing `drivers\` to a synthetic module `M_THRASH`, and
  `eacsnd.dll` to `M_EACSND` (`A:src/runtime/win_module.c:14-53`). `GetProcAddress` then resolves names
  against a table registered by the native modules (`rt_native_export`, `win_module.c:56-83`), and
  unknown exports resolve to a stub that fatals with its name.
* **Renderer**: `src/thrash/thrash.c` (1,652 lines) implements the **34 `_THRASH_*` entry points** the
  game imports (`thrash_register`, `thrash.c:1626-1638`): `init, is, about, setvideomode,
  selectdisplay, window, clearwindow, lockwindow, unlockwindow, flushwindow, pageflip, setstate,
  settexture, talloc, treset, tupdate, drawpoint/line/tri/quad + mesh/strip/fan variants, readrect,
  writerect, clip, idle, sync, restore`. Behaviour follows the Modern Patch DX7 driver as documented by
  AZHP (documented in `thrash.c:1-10`), including the 40+ state numbers (`thrash.c:63-72`), CPU
  back-face culling, fog through the alpha table, depth bias, texture formats, and the
  lock/flip protocol. All guest data is read through `LD*/ST*`, so the driver is byte-order safe.
* **Sound**: `src/sound/eacsnd.c` (157 lines) implements the 16 `_iSNDdirect*` exports
  (`eacsnd_register`, `eacsnd.c:138-155`). The game mixes everything itself; the back end only pulls
  mixed frames through the game's `AcquireData` callback and drives its 100 Hz tick (`pull()`,
  `eacsnd.c:75-96`). Note the arithmetic: `tick_left = ((ticks * rate) / 100 - tick_frames)`, and the
  latency pump in `directserve`. This is the entire sound design for NFS4 as well (`eacsnd.dll` is the
  same DLL family — our `re/ida/bin/eacsnd.dll` is 47 KB).
* **Host functions**: the renderer driver's callbacks into guest code (`rt_call`) and the guest's
  callbacks into native code (`rt_host_fn`) are both supported — the latter is how the driver table and
  `SetWindowsHook`-style callbacks work.

The interface between driver and platform is `src/thrash/gfx.h`: `GfxVertex {x,y,z,rhw,color,spec,
u,v}`, `GfxState {tex,blend,blend_fn,alpha_test,alpha_func,alpha_ref,depth_test,depth_write,
depth_func,linear,mip,address,fog,specular,texop,fog_color}`, primitives `GFX_TRIS/LINES/POINTS`,
blend modes, and the entry points `gfx_open/close/target/viewport/clear/draw/present/tex_new/
tex_upload/tex_free/read/write/write_rows`. That header is a ready-made contract for our
`crates/nfs4-gfx` Vulkan backend (§3.3).

**Platform matrix** (`A:docs/FEATURES.md`, `A:docs/BUILDING.md`, `A:src/platform/`):

| | Windows | PS3 | PS Vita |
|---|---|---|---|
| Renderer | OpenGL 2.1 via SDL2 + epoxy, dedicated render thread with a command queue (`gfx_gl.c:1-30`) | RSX (Cg shaders, `src/platform/ps3/shaders/`, optional SPU vertex jobs) | GXM |
| Audio | SDL2 (`audio_sdl.c`, 34 lines) | PS3 audio | Vita audio |
| Input | SDL2 keyboard + game controllers + wheels with haptics (`input_sdl.c`, 513 lines) | DUALSHOCK 3 + USB Logitech wheels (`wheel_ps3.c`) | built-in pad, PS TV rumble |
| Build | CMake + MSYS2/UCRT64 | `tools/ps3/build_ps3.py` (+ psl1ght, scetool, Cg compiler) | `tools/vita/build_vita.py` (VitaSDK) |
| Release | `nfs3.exe` + `recomplauncher.json` (declarative launcher manifest, `A:recomplauncher.json`) | `*.pkg` | `*.vpk` |

### 1.8 Determinism: the feature I would steal first

`NFS3_DET=1` runs the game on the virtual clock of §1.4(k) and, at every presented frame, hashes:

1. the whole guest arena except thread stacks (`rt_det_frame`, `core.c:77-130`);
2. the ordered **renderer command stream** (`gfxcap.c`, 111 lines — a capture layer between the driver
   and the GL backend: state, vertices, texels; PC only);
3. the **native routines' effects** on registers/x87/stack (`NFS3_NATLOG`, `native.c`), compared
   between the native body and the lifted body at the same call sites;
4. the **mixed audio stream** (`rt_det_audio`, `core.c:45-51`).

`tools/det_check.py` (reads back `ref_NAME.txt`, `_cmd`, `_nat`, `_aud`; check list at `det_check.py:
26-45`) makes a translation change a pass/fail on 6,000 frame hashes, and `NFS3_NATIVE_OFF=1` produces
the reference from the pure lifted code. Together with `tools/buildid.py` (build id compiled in +
`build_manifest.json` with commit, flags, generated-code hashes) and `bench_manifest.py` (joins a log
to a manifest, rejects runs that logged dropped resources), this is a *test harness for a game port* —
far more valuable than any individual optimisation.

### 1.9 What transfers to NFS4, and what does not

| Piece | Transfer? | Note |
|---|---|---|
| `analysis.py` discovery algorithm | **Yes, port to Rust** | validated on `nfs4.exe` §3.2 |
| `emit.py` liveness/preservation/slot/x87-localisation ideas | **Yes, rewrite** | the C emission itself must become Rust emission |
| `x86.h/x86.c` CPU model and exact semantics | **Yes, port to Rust** | including the x87 self-test idea |
| `core.c` dispatch model (IAT self-dispatch, `g_fn_map`, host fns, traps) | **Yes** | one-to-one in Rust |
| `sched.c` run-token scheduler | **Yes** | NFS4 is multithreaded too |
| `win_kernel.c` path virtualisation / USER split | **Yes** | plus `fix_case` |
| `thrash.c` ABI + state numbers | **Yes as reference** | but validate the entry/state set against NFS4's DX6/7 drivers (AZHS documents five of them) — NFS4's driver is not byte-identical to NFS3's |
| `eacsnd.c` export contract | **Yes** | same DLL family |
| `native.c` (13 hot routines) | **No, not initially** | exists for the PS3's in-order PPU; only worth it after profiling |
| `X86_LOCAL_REGS` C macro tricks, `FQ_LD` inline asm | No | Rust macros replace the former; the latter is PS3-only |
| Exact-exe hash gate | Yes, but as a *variant table*, not one hash | NFS4 shipped several builds (4.50 is one; our exe is a 2001-02-16 build) |

---

## 2. nfs-recompiled — a hand-tuned translator for two games

### 2.1 Pipeline

`B:disassemble_nfs3hp.py` (89 lines) and `B:disassemble_nfs2se.py` (72 lines) are **configuration files
as much as scripts**: each calls `disassembler.disassemble(name, exe, DATA_SEGMENTS, KNOWN_SUBROUTINES,
SPLIT_INSTRUCTIONS, THREAD_ROUTINES, THREAD_SEGMENTS, MERGE_ROUTINES)` per module and then
`application.write(...)`. For NFS3 the tables are: 46 `DATA_SEGMENTS` (address ranges to skip inside
`.text`), 8 `MERGE_ROUTINES`, 1 `KNOWN_SUBROUTINES`, 1 `SKIP_INSTRUCTIONS`, 3 `SPLIT_INSTRUCTIONS`,
9 `THREAD_SEGMENTS`; then `eacsnd.dll`, `softtria.dll` and `voodoo2a.dll` are disassembled too, each
re-based contiguously after the previous module (`rebase_after=`, `B:disasm/disassembler.py:66-70`).

`disasm/` (2.6 kLOC + a vendored 5.7 kLOC `pefile.py`) is a **linear-sweep translator**:

* `realign()` (`B:disasm/disassembler.py:33-59`) hunts for the next 16/4/2-byte boundary whose skipped
  bytes are all zero or one of 17 known Watcom `nop` encodings.
* A candidate "function start" is decided by *two opcode bytes not falling in `0x51..0x57`*
  (`B:disasm/disassembler.py:111`) — a heuristic tuned to Watcom `push` prologues.
* Each contiguous run of decoded instructions becomes one `Subroutine`; `reduce_subroutines()`
  (`B:disasm/module.py:100-160`) merges adjacent runs that no call target or label crosses, and
  `split_subroutines()` splits at call targets/labels that land inside an existing run — both after
  the fact and with printed warnings when a "known" address is not found.
* Jump tables and vtables are found by reading dwords at the displacement and following while the value
  is a code address (`B:disasm/subroutine.py:120-160`), producing `static_labels`, `dynamic_labels`
  and `calls`.
* `precious_flags` (`B:disasm/subroutine.py:93-107`) is a *backwards heuristic*: when an instruction
  reads a flag, walk backwards until an instruction that writes it, and mark that one "precious" so
  its codegen computes the flags at all. Coarse (whole-flag-group, not per-flag), but cheap.

Emitted layout (`B:disasm/application.py:8-120`): `src/<game>/disassembly/<game>.cpp` (the constructor
with 7,516 `registerMethod(addr, {name, fn})` lines for NFS3, `execute()` calling `runThread(cpu,
entry)`), `<game>.0.cpp … <game>.N.cpp` (100 subroutines per file), `<game>.<SECTION>.cpp` (each PE
section as a raw `const x86::reg8[]` blob), and one header. **[measured]** NFS3: 5,780 application
functions + 1,353 DLL functions + 383 Win32 wrappers = 7,516 registrations; NFS2: 3,676 + 166. On disk:
85 MB (`src/nfs3hp`) + 39 MB (`src/nfs2se`), all committed.

### 2.2 Emitted code shape

One C++ function per guest function, every instruction expanded inline with the original bytes and
capstone text as a comment (e.g. `B:src/nfs3hp/disassembly/nfs3hp.1.cpp:12-30`). The model is a
**global CPU struct** (`B:include/cpu.h:31-160`): a union of `eax/ax/ah/al` views, a bitfield `Flags`
(`cf/pf/af/zf/sf/df/of`), `ip`, an `FPU` and an `MMX`. Memory is reached through
`app->getMemory<T>(addr)` (`B:include/lib/winapp.h:76-100`), a `MemoryAccessor<T>` whose every
conversion is a `memcpy` — correct against aliasing, but a load/store per operand and no chance for the
compiler to keep a value in a register.

* **No liveness whatsoever**: every instruction computes whatever flags it defines (guarded only by
  the backwards `precious_flags` heuristic), every operand load re-reads guest memory, registers are
  always in memory (the struct), except where the compiler can prove otherwise — which, given the
  `memcpy` accessors, is rarely.
* **Calls**: `cpu.esp -= 4; sub_<addr>(app, cpu); if (cpu.terminate) return;`
  (`B:disasm/codegen/subroutine.py:5-12`). Note the return address is **not written** — the slot is
  left stale; correctness relies on the C++ call/return, and only the `esp` arithmetic is emulated.
  Anything that reads its own return address (hand-written asm, `__CHP`-style tricks) would break.
* **Indirect calls**: `cpu.ip = <value>; cpu.esp -= 4; app->dynamic_call(cpu.ip, cpu);` →
  `m_methods.find(addr - 0x400000)->second(app, cpu)` (`B:include/lib/winapp.h:167`) — an
  `unordered_map` lookup per indirect call, **unchecked** (`find()`'s end iterator would be
  dereferenced), so an unknown target is undefined behaviour rather than a diagnosable trap. NFS4 has
  2,387 indirect call sites **[measured]**, so this design would be both slow and dangerous for us.
* **Computed jumps**: if every table target lies inside the current function, emit
  `cpu.ip = <value>; goto dynamic_jump;` and a `switch (cpu.ip)` over all instruction addresses
  (`B:disasm/application.py:104-118`); otherwise fall back to `dynamic_call`.
* **Imports**: at load time `_do_import` (`B:disasm/module.py:18-64`) rewrites each IAT slot with a
  synthetic address (`0x400a00 + n`) and registers the corresponding Win32 method at that address; a
  guest call through the IAT is an indirect call → map lookup → `Wrapper<...>::stdcall`, which unpacks
  stdcall arguments at compile time and pops `4 + 4·nargs` from the guest stack
  (`B:include/winapi/wrapper.h:60-110`). Elegant template metaprogramming; same idea as A's
  `ARG`/`RET`, with the argument count enforced by the type.
* **x87**: `Float` = `double` by default, or an `IEEEf80` type when `WITH_PEDANTIC_FPU` is on
  (`B:include/fpu.h:30-140`), whose 80-bit operations are implemented in `src/lib/x87.asm` (232 lines of NASM)
  and only build on Linux (`B:CMakeLists.txt:88-99`). `st(i)` rotates correctly off `count`
  (`fpu.h:387-391`). `fistp` uses `rndint()` honouring `control.rc`.
* **No exception model**: unimplemented instructions become `NFS2_ASSERT(false);`
  (`B:disasm/module.py:14-19`) — `int3` in release builds; no SEH, no trap-with-context.

### 2.3 Execution, threads, and interleaving with native code

`WinApplication` (`B:src/lib/winapp.cpp:30-180`) owns a 64 MB arena (`memmap.cpp:17`) allocated with
`mmap(PROT_NONE)`/`VirtualAlloc`, subdivided into page-granular `MemMap` blocks at fixed guest
addresses above the image; each block is `mprotect`ed when allocated, so out-of-bounds guest pointers
fault instead of silently corrupting (a nicer property than A, which has no guard pages).

Guest threads are SDL threads (`thread.cpp:44-60`) running `runThread()`: 1 MiB guest stack
(`winapp.cpp:186-205`), TEB pointer stored at `fs:8` pointing at the app's global execution mutex, and
`LockContext`/`UnlockContext` take it around every native call and at 9 hand-picked `THREAD_SEGMENTS`
in the guest code where the generator injects `unlock; sleep(0); lock`
(`B:disasm/application.py:108-116`). In other words: **one guest thread at a time, enforced by a global
mutex, with yields at addresses a human chose**. That is the weakest part of B's design (for us: a
run-token scheduler with yields at *all* blocking imports, as in A, is both faster and deterministic).

Native↔lifted interleaving happens in three ways: direct C++ calls to other lifted functions, calls
through the method registry (imports, callbacks, vtables), and COM-ish objects implemented as C++
classes whose vtables are laid out in guest memory (`B:include/winapi/com.h`,
`src/lib/winapi/com.cpp:1-131`, `include/winapi/ddraw/idirectdrawsurface.h` 276 lines) — a genuinely
instructive technique for emulating COM interfaces with guest-callable vtables.

### 2.4 Rendering, audio, input, SDL3

* **Rendering** is a hybrid: the game's *3D driver DLL* (`voodoo2a.dll`, Glide) is itself
  recompiled, and the **Glide 2x API is native C++ over OpenGL**
  (`B:src/lib/winapi/glide2x.cpp`, 1,145 lines; `src/lib/gliderenderer.cpp`, 611 lines: shader program,
  VBO/VAO, 2 TMU texture atlas (`glidetmu.cpp`), draw-call batching with z-test/z-write/alpha-blend
  state per batch). The **software rasterizer** (`softtria.dll`) is recompiled and draws into a 16-bit
  `MemMap` surface that is uploaded to a GL texture (`renderer.cpp:26-60`, 199 lines; SDL3 window in
  `window.cpp:62`). 2D/menus go through the native `IDirectDraw2`/`IDirectDrawSurface` shims onto the
  same texture. `nfs3hp_main.cpp:30-45` forces the Voodoo2 driver through registry keys, so the
  D3D6/7/8 drivers are never exercised: **B implements one of NFS4's several renderer paths, and the
  one it implements is not the one we want** (we want a native renderer, not Glide-over-GL).
* **Audio**: `eacsnd.dll` is recompiled; its DirectSound calls land in `IDirectSound*` shims
  (`include/winapi/dsound/*.h`) that feed an SDL3 audio stream at 22,050 Hz S16 stereo
  (`src/lib/sdl-backend/audio.cpp:11-70`: `SDL_OpenAudioDeviceStream`, a callback that mixes every
  playing `AudioBuffer`). Notably *less* faithful than A's design: the game's own mixer is still used,
  but the 100 Hz tick arithmetic and latency pump are whatever `eacsnd.dll`'s lifted code does.
* **Input**: `user32` window messages + `dinput` shims (23 lines — essentially unimplemented; NFS3 in
  this build is played with keyboard via `GetAsyncKeyState`/messages), SDL3 events (`event.cpp`,
  `gamepad.cpp` 140 lines).
* **Files**: `sdl-backend/file.cpp` (398 lines) maps Win32 paths to a data dir and a "CD" dir,
  including drive-letter absolutes → CD directory (`moveToRoot`, `file.cpp:31-56`) and
  case-insensitive resolution. Same idea as A, different split. Registry is emulated in memory:
  `WinApplication::addRegistryKey` seeds keys from `main()` and `RegistryValue` answers queries
  (`registry.cpp:1-89`) — the opposite policy from A (which refuses and lets the game default).

### 2.5 Where a full HLE rewrite would win — and what it costs for this game

The comparison above is not "recompilation good, rewrite bad"; it is a statement about *effort
allocation*. A full HLE rewrite (the OpenNFS/AZHS direction) wins on three axes that matter to us:

* **Portability and longevity**: no x86 semantics, no 32-bit guest, runs on arm64/mobile/WASM; a
  recompiled core is tied to x86-32 little-endian semantics forever (A pays for this with `X86_LE*`
  and a byte-order self-test; B simply does not run on big-endian).
* **Moddability and design freedom**: new renderer features, VR, higher frame rates and modern UI are
  natural when the game logic is *your* code; with a recompiled core you are decorating a black box.
* **No original executable required**: a rewrite ships only original *data*; a recompiler needs the
  guest program at lift time (B embeds the PE sections into the binary — see §2.5) and, in A's design,
  at run time as well.

For a 1999 Watcom game the rewrite cost is concentrated in exactly the places where the machine code is
least "portable C":

1. **Register-based calling convention**: Watcom passes arguments in `eax/edx/ebx/ecx` as well as on the
   stack, and which registers changes per prototype. A reimplementation must recover each prototype
   (IDA does this well: 750 named functions + Hex-Rays output) before any function can be rewritten.
2. **x87 as a stack machine with 80-bit state**: ~40 k x87 instructions in NFS4; float values are
   *returned on the x87 stack* in several helper conventions, and 64-bit integer↔float paths rely on
   the exact control word. Rust `f32/f64` does not reproduce `fistp`/`frndint` semantics without work.
3. **Undocumented struct layouts and pointer arithmetic**: the engine walks its own data structures by
   byte offset (the pre-transformed vertex formats, the renderer's `RendererTexture` blocks, the QFS/VIV
   directories). Every access must be re-derived, which is exactly the "asset formats were the easy
   part" observation from the sibling survey.
4. **Behaviour that only exists as side effects**: the AI's rubber-banding, the physics integration
   order, the frame-rate coupling of the 30 Hz simulation. Getting "the same game" out of a rewrite is
   a long tuning loop; with a recompiler it is free and provably identical.
5. **Time**: A needed ~3 kLOC of lifter + ~10 kLOC of runtime for a shipped three-platform port. A
   ground-up NFS4 rewrite is a multi-year, multi-person effort before the first race.

So: **rewrite the boundaries, recompile the core.** If we later want a fully native engine, the
recompiled core is the oracle that tells us whether the rewrite is faithful.

### 2.6 Build system and repo hygiene

`B:CMakeLists.txt`: GLOB-based, `-Wall -Wextra -Werror`, C++17, SDL3 + OpenGL, two executables
(`nfs3hp`, `nfs2se`) each linking `nfs_core` (runtime) + its 85/39 MB of generated sources; options
`WITH_PEDANTIC_FPU` (Linux only) and `WITH_MMX`; a bundled `sdl3/` tree (60 MB: `SDL3.dll`, headers,
libs, cmake config) vendored under `B:sdl3/` and added to `CMAKE_PREFIX_PATH` on Windows
(`CMakeLists.txt:36-44`). The README still says SDL2 and "18 Win32 modules" — the tree has 15 winapi
modules and uses SDL3; the disclaimer at `B:README.md:3` ("Readme and CMakeLists mostly AI-generated")
is accurate.

Hygiene issues that matter to us: retail `nfs3.exe`/`eacsnd.dll`/`softtria.dll`/`voodoo2a.dll` are
committed under `B:nfs3hp/` and `B:nfs2se/`, as is the translated code — and because B compiles each PE
section into a `const x86::reg8[]` array (`B:disasm/module.py:160-176`), the *game image itself* is part
of the generated sources, so B's binary cannot be distributed without the game data. There are no tests,
no CI, no determinism check, and the disassembler's correctness lives in per-exe address tables that
only a human can maintain. A is the opposite in all three respects (no game bytes in the repo, the exe
is read at run time, and the build is checked by frame hashes).

### 2.7 Strengths and weaknesses, in summary

§2.5 covered where an HLE rewrite wins for a 1999 Watcom game. Below: strengths of the recompilation
approach both projects share, then B's specific weaknesses and the ideas worth keeping.

**Strengths of the recompilation approach (both A and B) over an HLE rewrite**

| Axis | Recompilation | Full HLE rewrite |
|---|---|---|
| Behavioural fidelity | the actual shipped code runs: physics, AI, file formats, edge cases | every subsystem must be re-derived and re-tuned; endless drift |
| Time to first playable | one lifter + Win32 HLE + two DLL ABIs (A: ~3 kLOC lifter, ~10 kLOC runtime) | years; OpenNFS-scale effort |
| Effort scales with | number of *native boundaries* (imports + plug-ins) | number of *engine subsystems* |
| Data formats | free (game code parses them) | must be reverse-engineered one by one |
| Debuggability | guest addresses in traps, frame hashes, call traces | ordinary debugging, but of *your* logic |

**B's specific weaknesses** (each is a lesson for our design)

1. Per-instruction codegen with no liveness ⇒ 3–10× slower than A's approach and 85 MB of source
   (compile time, cache pressure). For a 1999 game with 6 k functions this is affordable; for our
   engineering time it is not the right base to copy.
2. Hand-maintained address tables per exe: 46 data segments, 9 thread segments, split/merge hints,
   skip lists. Every new build of the game needs a new table. NFS4 shipped multiple builds.
3. Unchecked `dynamic_call` lookup and `NFS2_ASSERT(false)` for unknown instructions: failures are UB
   or `int3`, not a message telling you which address to add.
4. Fake return addresses on the guest stack.
5. Global-mutex thread model with human-chosen yield points; no determinism harness, no tests.
6. Committed game binaries and generated code (legal and repo-size problem).
7. Linear sweep + heuristics for function boundaries; no relocation-driven jump-table recovery, so
   computed jumps frequently fall back to `dynamic_call`, i.e. a map lookup per switch.
8. No 80-bit x87 on Windows (and the pedantic path is asm, Linux-only).

**B's genuinely good ideas**

* The stdcall `Wrapper<>` template that derives the pop count from the C++ signature
  (`B:include/winapi/wrapper.h:60-110`) — in Rust this becomes a macro that takes the argument list
  and generates `arg!` reads + `esp += 4*(n+1)`.
* COM vtable emulation with C++ objects placed *in guest memory* (`com.cpp`, `idirectdrawsurface.h`) —
  the clean way to satisfy guest code that calls through interface pointers.
* The `switch (cpu.ip)` fallback for computed jumps whose targets are all local — a cheap local
  dispatch that avoids the global map.
* The `mmap(PROT_NONE)` + `mprotect` block allocator with per-block bounds (`memmap.cpp`) — stronger
  than A's flat arena for catching wild pointers during bring-up (we can add guard regions cheaply).
* Glide→OpenGL as a worked example of *one* driver ABI implemented natively (we will do the same for
  THRASH→Vulkan).

---

## 3. Adoption plan for our Rust rebuild

### 3.1 Recommendation

**Recompile the guest, rewrite the edges.** Concretely:

* Port A's **lifter architecture** (analysis + emitter + CPU model + module descriptor) to Rust, seeded
  by our IDA export, generating Rust source for `nfs4.exe`.
* Implement **natively** only: the 224 Win32 imports (HLE), the THRASH renderer driver (→ our Vulkan
  `nfs4-gfx`), and `eacsnd` (→ SDL3 audio). Everything else — menus, front end, physics, AI, track and
  car loading, replay, networking *logic* — runs as lifted guest code.
* Keep our `nfs4-vfs`/`nfs4-assets` for **our own tooling** (asset inspection, modding pipeline, test
  fixtures), not on the game's critical path: the guest reads raw files through the HLE file API.

Why not a full HLE rewrite: NFS4 is 1.55 MB of Watcom code / 6,369 IDA functions; the sibling survey of
AZHS/OpenNFS shows that even a decade of community effort has reconstructed only the DLL-side ABIs and
a slice of physics, and that the asset formats were the *easy* part. Why not B's model: §2.7.

Suggested landing in our workspace:

| Crate | Becomes |
|---|---|
| `crates/nfs4-engine` | the runtime: guest arena + PE loader, `Cpu`, dispatch tables, HLE tables, run-token scheduler, determinism harness |
| `crates/nfs4-gfx` | THRASH driver + Vulkan backend (`GfxState`/`GfxVertex` contract from `A:src/thrash/gfx.h`) |
| `crates/nfs4-tools` (or a `xtask`) | the lifter: PE/discovery/emitter + IDA-JSON ingestion; generated code lands in a git-ignored dir (e.g. `target/gen/` or `generated/` with `.gitignore`) |
| `crates/nfs4-vfs` / `nfs4-assets` | unchanged scope: our tooling, launcher, mod support |
| `crates/nfs4` | CLI/launcher: game-folder validation, `USER` dir, options, logging |

### 3.2 Measured feasibility: NFS4 through A's lifter **[measured]**

Method: copied nothing, imported A's modules read-only from `D:\GitHub\NFS3\tools\lifter` with
`analysis.PATCHES` disabled (A's one byte-patch is NFS3-specific and correctly refuses foreign bytes),
then ran `analysis.analyse()` and `emit.Lifter` against `D:\GitHub\nfs4\re\ida\bin\nfs4.exe`
(1,984,512 bytes, Watcom, base `0x400000`, `.code` `0x401000-0x58F000`, `SizeOfImage 0x63B000`,
52,530 base relocations, 224 import slots in 10 DLLs).

| Metric | Unseeded | Seeded with IDA's 6,369 entries |
|---|---|---|
| instructions decoded | 495,149 | 494,129 |
| functions | 7,347 | 6,884 (6,369 IDA + 515 extra) |
| code coverage | **96.8 %** (1,576,650 / 1,628,672 B) | 96.6 % |
| jump tables / entries | 244 / 1,932 | 244 / 1,932 |
| rejected pointers | 74 | 7 |
| sweep-only entries | 874 | 377 |
| overlapped instructions | 3 (`test ax, 0xcf89` — the Watcom string-routine idiom) | 3 |
| distinct mnemonics | 165 | 161 |
| **functions emitted without exception** | **7,347 / 7,347** | — |
| unsupported mnemonics | `fsincos` ×13, `verr` ×6 | same |
| functions touching x87 | 5,006 | — |
| `fcom*;fnstsw ax;sahf;jcc` idioms | 1,676 | — |
| call sites direct / via IAT / indirect | 22,415 / 372 / 2,387 | — |
| `ret N` distribution | 0:6,329 · 4:206 · 12:180 · unknown:178 · 8:152 · 16:130 · 24:61 · 20:48 | — |
| `__CHP` recognised (NFS3's hardcoded address) | no (`find_chp` → `None`) | — |

Interpretation:

* The front end's *relocation-driven* jump-table and weak-pointer machinery works on NFS4 unchanged;
  the three overlapping instructions prove the Watcom hand-written-asm problem is present and already
  handled.
* A's emitter is instruction-complete for NFS4 except **`fsincos` (13 sites) and `verr` (6)** — both
  trivial to add (`fsincos` = `fsin`+`fcos` push, `verr` = flags-only segment check that NFS4 uses for
  a CPU/OS probe). That is a remarkably small porting surface.
* IDA and the lifter disagree on ~1,400 entry points; **seeding with IDA's list is the right default**
  (it turns 434 IDA-only entries into 0 and cuts rejected pointers from 74 to 7), and our pipeline should
  treat `D:\GitHub\nfs4\re\ida\out\functions.json` as the authoritative root set, with the lifter's
  sweep as a superset for computed entries.
* NFS4 is x87-dense (10,701 `fld`, 6,042 `fmul`, 8,482 `fstp`, 1,751 `fnstsw`), so the x87 model and
  the compare-fusion/localisation tricks are on the critical path, not optional polish.

### 3.3 Borrow list (idea → path → Rust shape)

1. **Relocation-driven discovery with trial decoding** — `A:tools/lifter/analysis.py:140-441`.
   Port as `nfs4-tools/src/pe.rs` + `discover.rs`; keep `SUSPECT`/`FILLER`/overlap rules verbatim;
   ingest `re/ida/out/functions.json` as `extra_roots`; emit a `functions.json`-like report for diffing
   against IDA every run.
2. **Per-function C shape with mask-driven spills** — `A:tools/lifter/emit.py:1127-1295` +
   `A:src/x86/x86.h:334-440`. In Rust: `fn nfs4_<addr>(c: &mut Cpu)` with `let mut r_eax = …` and a
   `macro_rules! x86_loadm/x86_callm/x86_retm` set. The masks are constants computed by the lifter, so
   the emitted code stays branch-free.
3. **Flag liveness + per-flag emission** — `A:tools/lifter/emit.py:76-156, 345-427, 654-679`. This is
   where most of the speed comes from; port before optimising anything else.
4. **Register-preservation proof** — `A:tools/lifter/preserve.py` (whole file). A Rust port is ~400
   lines and removes a spill per call; also gives us `ret N` for free (needed for correct `ESP`).
5. **x87: block-local stack, `__CHP` inlining, compare fusion** — `emit.py:959-1063, 1351-1530,
   1836-1990`. For NFS4 match `__CHP` by *semantics* (`frndint` + `fnstcw/fldcw` pair) not by address.
6. **80-bit x87 decision** — A uses `double` for `st[]`; B has an optional true 80-bit path
   (`B:include/fpu.h:30-140`, `B:src/lib/x87.asm`). Plan: implement `F80` as a soft-float struct
   (`u64 mantissa + i16 exp`, round-to-nearest-even, all four rounding modes) behind a cargo feature,
   default to `f64`, and let the determinism harness decide. NFS4's 64-bit timers and 1,676
   compare idioms make `sti/stiv`-style exact integers (A's trick) worth keeping regardless.
7. **Dispatch model** — `A:src/runtime/core.c:809-857`. Rust: `enum Target { Guest(fn(&mut Cpu)),
   Host(u32), Import(u16) }`, a sorted `Vec<(u32, fn)>` + binary search or A's byte map
   (`Vec<u16>` indexed by `addr - code_lo`), and a `rt_call()` that pushes stdcall args + sentinel.
8. **IAT self-dispatch + HLE tables** — `core.c:871-965`, `rt.h:15-19`. Rust: `hle_tables: &[&[(dll,
   name, fn(&mut Cpu))]]`, `arg!(c,n)`/`ret!(c,nargs,value)` macros, and per-slot stubs that log once and
   trap with the name on first call.
9. **Path virtualisation and `USER` split** — `A:src/runtime/win_kernel.c:44-200`. Rust: a `vfs::map`
   with guest-path canonicalisation, host-root mapping, `fix_case`, and a user-data whitelist
   (`fedata/config`, `fedata/stats`, replays/ghosts).
10. **Run-token scheduler** — `A:src/runtime/sched.c:1-16, 63-80`. Rust: one OS thread per guest
    thread, a `Mutex`-guarded token (or `parking_lot`), token handoff in every blocking import, 1 ms
    slice, a `rt_yield` at the same places. Add the parallel-region escape hatch only if the sound
    mixer needs it.
11. **Determinism harness** — `A:src/runtime/core.c:34-130` + `A:tools/det_check.py` + `gfxcap.c`.
    Rust: a `Recorder` that hashes (a) arena minus stacks, (b) the renderer command stream, (c) audio
    samples, (d) HLE call log, every frame; golden files under `tests/`; `cargo test --features det`.
12. **Native-module registration** — `A:src/runtime/win_module.c:14-83`. Rust: a `HashMap<(Module,
    &str), fn(&mut Cpu)>` consulted by `GetProcAddress`; `drivers\*` → renderer module, `eacsnd` →
    sound; unknown export = named stub that traps.
13. **THRASH driver contract** — `A:src/thrash/gfx.h` (vertex/state/limits) and `thrash.c:63-72`
    (state numbers) as the interface skeleton; validate the entry-point and state set against NFS4's
    DX6/DX7 drivers (AZHS documents five; see `docs/research/repo-survey-nfs4.md` §1). Our Vulkan
    backend then implements the small `gfx_*` surface, not the 34 `_THRASH_*` calls directly.
14. **eacsnd contract** — `A:src/sound/eacsnd.c:75-96` (tick arithmetic and latency pump) as the
    template for our SDL3 audio thread; keep the game's mixer.
15. **Build identity** — `A:tools/buildid.py` idea: compile a build id and write a manifest with the
    lifter's hash, the exe hash and the generated-code hash. In Rust: a `build.rs` that hashes
    `re/ida/bin/nfs4.exe` + the generator, and a `--version` that prints it.

### 3.4 Avoid list

1. **B's per-instruction codegen** (`B:disasm/codegen/*.py`): no liveness, memory-based registers,
   `memcpy` accessors. Copy the *macro/template ergonomics* (wrapper.h), not the execution model.
2. **Hand-maintained per-exe tables** (`B:disassemble_nfs3hp.py:8-79`): our tables must be *derived*
   (IDA + relocations) and the derived set must be committed as a report, not as code.
3. **Fake return addresses** (`B:disasm/codegen/subroutine.py:5-12`): push a real `next` address, as A
   does, or the guest stack trace, profiler and any `[esp]` read break.
4. **Unchecked `dynamic_call`** (`B:include/lib/winapp.h:167`) and **`NFS2_ASSERT(false)`**: every
   unknown target/instruction must be a named trap carrying the guest address (A's `core.c:814` and
   `TRAP()` macro are the model).
5. **Global-mutex threads with human-chosen yield points** (`B:disasm/application.py:108-116`): use
   the run-token scheduler; yields belong in *imports*, not in the generated code.
6. **Committing retail binaries and generated code** (`B:nfs3hp/nfs3.exe`, 124 MB under `B:src/`):
   our repo must keep `re/ida/bin/*.exe` and any lifted output out of git (add
   `/re/ida/bin/*.exe` to `.gitignore` — currently only `*.i64`/`*.id0…` are ignored, and the working
   tree already contains `nfs4.exe`). A's `_work/` policy (`A:docs/BUILDING.md:5-7`) is the right one.
7. **A's 13 hand-written `NATIVE` routines** (`A:tools/lifter/emit.py:11-27`) — a PS3-PPU-specific
   optimisation. Only after we have profiling data and a determinism harness.
8. **A's `FQ_LD`/`X86_DET_TICKS` inline-asm/compile-time tricks** — replace with plain Rust; keep the
   *idea* of batching float loads only if a profiler asks for it.
9. **A's single-hash exe gate** (`core.c:890-891`): support a small table of known builds (size +
   hash → variant id) so we can tell "wrong build" from "supported variant".

### 3.5 An IDA-based lift of `nfs4.exe`: what it needs

**What we already have** (`D:\GitHub\nfs4\re\ida\out\`, 2.0 MB):

| File | Contents | Use in the lifter |
|---|---|---|
| `meta.json` | imagebase `0x400000`, segments `.code 0x401000-0x58F000`, `.idata`, `.data`, `.bss→0xA1F000`, entry `0x55A900` | arena layout, entry root, `X86Module` descriptor |
| `functions.json` | 6,369 functions: `ea/end/size/name/flags/does_return/is_lib/is_thunk`; 750 named, 514 FLIRT library, 243 thunks | **root set**, function sizes for sanity checks, names for the generated symbols |
| `callgraph.json` | 14,160 `[caller, callee]` edges | validation of the lifter's call edges; tail-call detection |
| `names.json` | 8,683 names incl. data labels (`___begtext`, …) | symbol names for data addresses (strings, vtables) — better traces |
| `strings.json` | 5,932 strings with `ea` | HLE/stub messages, `thrash.ini`/`nfs4.ini` handling, format IDs |
| `imports.json` | 224 imports in 10 DLLs (KERNEL32 122, USER32 52, WSOCK32 25, WINMM 11, ADVAPI32 5, VERSION 3, GDI32 2, DDRAW 2, SHELL32 1, DINPUT 1) | IAT slots for the import table and HLE coverage checklist |
| `exports.json` | only `start` | entry root |
| `pseudocode/*.c` (80 files) | Hex-Rays output for selected functions | ground truth for tricky functions (indirect dispatch, `__CHP`-like helpers, the thrash loader) |
| `ida.log`, `ida.stdout`, `summary.md` | run log | provenance |

**What the pipeline must add**

1. **PE reader in Rust** (`goblin` or hand-rolled): sections, base relocations (52,530), IAT slots +
   hints, entry. Relocations are the discovery oracle — do not drop them.
2. **Decoder**: `iced-x86` (best-in-class Rust decoder, handles overlapping/invalid encodings, no C
   dependency) or the `capstone` crate (closest to A's behaviour, including the bug workarounds A
   documents). Recommendation: `iced-x86`, with a thin operand model equivalent to A's
   `("r"/"i"/"m", …)` tuples, plus a differential test against A's Python analysis output for the
   same exe (we already know the expected numbers: §3.2).
3. **Root merging**: IDA `functions.json` ∪ exports ∪ entry ∪ lifter sweep, with a report of
   disagreements. Rule: IDA's entries are always accepted; lifter-only entries are accepted only if
   they decode and are ≥3 instructions (A's rule), and are logged.
4. **Emitter**: per-function Rust source + `functions.rs` (address → fn table, sorted) + `imports.rs`
   (slot → (dll, name)) + `module.rs` (base/size/entry/code range). Generated into a git-ignored dir,
   with the manifest (input hash, lifter hash, options).
5. **Rust CPU crate**: `Cpu` struct mirroring `x86.h:31-45`, LE accessors over a `Vec<u8>`/mmap arena,
   flags, x87 (`f64` + optional `F80`), MMX, string ops, `div/idiv`, `shld/shrd/rcl/rcr`, `cpuid`,
   `rdtsc`, plus A's `x87_selftest` equivalent as a `#[test]` **and** a start-up check.
6. **HLE layer**: 224 imports; start from A's eight tables and B's per-module files; add NFS4-specific
   ones visible in `imports.json` (e.g. `CreateFileMappingA`, `CreateProcessA`, `EscapeCommFunction`,
   `DebugBreak`, `SetUnhandledExceptionFilter`-style calls, `WSOCK32` TCP paths, `DirectDrawEnumerateA`
   for the driver picker).
7. **THRASH + eacsnd**: entry points and state enums, then our Vulkan/SDL3 backends. Validate the
   NFS4 contract against AZHS's DX7 module documentation and against `strings.json`'s
   `ThrashDriver`/`drivers\`/`thrash.ini` loader code (pseudocode dumps of the loader helpers already
   exist: `tools/research/ida_dump_nfs4_loader.py` lists the 17 loader EAs).
8. **Bootstrap and validation loop**: run until the first trap; the trap names a guest address, which
   becomes a new root, an HLE function, or a lifter fix. Then the determinism harness takes over.
9. **Variant handling**: a table of `(size, fnv1a64) → variant` for the builds we support (the exe we
   have is a 2001-02-16 build; retail 4.50 and other patches differ in addresses, so *lift per
   variant* and gate at start-up).

### 3.6 Risks and mitigations

| Risk | Evidence | Mitigation |
|---|---|---|
| Missing function entries → `icall` traps | 2,387 indirect call sites; IDA/lifter disagree on ~1.4 k entries | IDA roots ∪ sweep; trap message names the address; a "roots.txt" override list; CI runs a scripted demo and fails on any trap |
| x87 precision drift (f64 vs 80-bit) | ~40 k x87 instructions; physics + 64-bit timers | `F80` behind a feature; determinism harness with per-frame hashes; compare against a Windows reference run (`NFS3`'s `--save/--ref` model) |
| `fsincos` / `verr` / future oddities | 19 sites measured | implement both in the Rust CPU; keep A's "unsupported → named trap" policy |
| Self-modifying code / packers | none found: `.code` raw size equals its virtual size, IDA recovered 6,369 functions from a normal import/section layout | assume none; if a write to `.code` happens, log-and-trap on the first store into `code_lo..code_hi` (cheap: one range check in `st*`) |
| Multithreading races | CreateThread/critical sections/sound thread | run-token scheduler; yields only in imports; deterministic mode forbids parallel regions |
| Renderer ABI mismatch (NFS4 driver ≠ NFS3 driver) | NFS4 ships DX6/DX7/DX8/Glide/software drivers; NFS3's native driver follows the DX7 contract | implement the *union* of states A implements; validate each entry against AZHS's NFS4 DX7 module; add a `--trace-thrash` mode listing unimplemented states/entries |
| Timing-dependent gameplay (fixed 30/60 Hz assumptions) | A added `NFS3_FIXCLOCK` for exactly this | frame-locked guest clock option from day one |
| Legal exposure | A ships no game code; B commits exes + generated code | generated code and `nfs4.exe` never committed; `.gitignore` + a CI check for large binaries |
| 32→64-bit hazards | A's `Cpu` never stores host pointers | enforce the same in Rust: guest addresses are `u32` newtype, arena indexed by them; no `usize` addresses in guest-visible structures |

### 3.7 Repo hygiene to fix now

* `.gitignore` currently ignores `re/ida/bin/*.i64|id0|id1|id2|nam|til` but **not** `nfs4.exe`,
  `eacsnd.dll` or any generated output. Add `/re/ida/bin/*.exe`, `/re/ida/bin/*.dll`, `/generated/`,
  and a check that no file > 1 MB is tracked.
* Adopt A's rule in the README/AGENTS docs: "the recompiler is changed, never the generated code"
  (`A:docs/BUILDING.md:60`).
* Keep the IDA JSONs (2 MB, they are analysis output, no game bytes) — they are the reproducible
  input to the lifter and belong in `docs/` or `re/` as text.

---

## Appendix A — file inventory (what to read, in order)

**A (NFS3), ~1 hour read**

1. `docs/BUILDING.md`, `docs/FEATURES.md` — the contract and the platform matrix.
2. `tools/lifter/analysis.py` — discovery.
3. `tools/lifter/emit.py` — read `__init__`, `liveness`, `reg_liveness`, `prep`, `flags`, `lift`,
   `lift_x87`, `function`, `localize`, `x87_localize_fn`; skim `frame_slots`, `float_load_batches`.
4. `tools/lifter/preserve.py` — the proof.
5. `src/x86/x86.h`, `x86.c` — the model.
6. `src/runtime/core.c` (dispatch, loader, det), `sched.c` (threads), `win_kernel.c` (paths, files),
   `win_module.c` (module/thunk layer), `rt.h` (macros).
7. `src/thrash/gfx.h`, then `thrash.c` (`thrash_register`, one or two `API(...)` bodies, `do_lock/
   do_unlock/pageflip`), `src/sound/eacsnd.c`, `src/platform/pc/gfx_gl.c` + `input_sdl.c`.
8. `tools/det_check.py`, `tools/buildid.py`.

**B (nfs-recompiled), ~30 min read**

1. `disassemble_nfs3hp.py` (the tables *are* the design), `disasm/disassembler.py`,
   `disasm/subroutine.py`, `disasm/module.py`.
2. `disasm/codegen/subroutine.py`, `jump.py`, `arguments.py`, `memory.py`, `stack.py`, `fpu.py`.
3. `include/cpu.h`, `include/fpu.h`, `include/lib/winapp.h`, `include/winapi/wrapper.h`,
   `src/lib/winapp.cpp`, `src/lib/thread.cpp`, `src/lib/memmap.cpp`.
4. `src/lib/winapi/glide2x.cpp` + `src/lib/gliderenderer.cpp` (one driver ABI done natively),
   `src/lib/sdl-backend/file.cpp`, `src/lib/sdl-backend/audio.cpp`, `src/lib/registry.cpp`.

## Appendix B — measurement log (reproducible)

Environment: `capstone 5.0.7`, `pefile`, Python 3; input `D:\GitHub\nfs4\re\ida\bin\nfs4.exe`.
Script (no files written; A's modules imported read-only, `analysis.PATCHES` disabled):

```
sys.path.insert(0, r'D:\GitHub\NFS3\tools\lifter')
import analysis, emit, json
analysis.PATCHES = []                      # NFS3-specific byte patch must not apply to nfs4
an = analysis.analyse(exe)                 # ~10 s
lf = emit.Lifter(an, 'nfs4'); lf.liveness(); lf.reg_liveness()   # 1.5 s + 17.6 s
for e in sorted(an.functions): lf.function(e)                    # 8.1 s, 7,347/7,347 OK
# seeded variant:
an = analysis.analyse(exe, extra_roots=[f['ea'] for f in json.load(functions_json)])
```

Outputs quoted in §3.2: coverage, tables, overlaps, rejections, unsupported mnemonics
(`fsincos` ×13, `verr` ×6), fcmp idioms 1,676, call-site mix, `ret N` histogram, `find_chp` → `None`.

---

## 中文要点（给项目组）

1. `NFS3`（Buyukcaglar）是一套**真正的静态重编译器**：`tools/lifter`（约 3.1 kLOC Python）先做代码发现，
   再把每个 x86 函数翻译成一个以 `Cpu*` 为参数的 C 函数；生成代码不入库，构建时本地生成。
2. 它的关键设计是：guest 内存是一块平坦 arena、guest 地址是 32 位偏移；寄存器/标志/x87 栈尽量放在 C 局部变量里，
   靠**全程序活跃性分析 + 寄存器保持性证明**决定溢出点；只有两个插件 DLL（`_THRASH_*` 渲染器、`_iSNDdirect*`
   音效）和 Win32 导入表是本地实现，其余全部由游戏原码翻译而来。
3. 它的 `NFS3_DET=1` 确定性模式（每帧对 guest 内存、渲染命令流、本地实现效果、音频分别做哈希，并用
   `tools/det_check.py` 比对）是把"改翻译器是否正确"变成可自动验证的核心工程手段，最值得优先照搬。
4. `nfs-recompiled` 走的是另一条路：逐指令展开到全局 `x86::CPU` 结构体、无活跃性分析、无返回值写入、
   间接调用走 `unordered_map`；能跑，但慢、脆、依赖人工维护的地址表（46 个数据段、9 个线程段等），
   且把零售 exe 和 124 MB 生成代码提交进仓库——这些都要避免。
5. **实测**：把 `NFS3` 的前端与发射器直接用于我们的 `nfs4.exe`，发现 7,347 个函数、96.8% 代码覆盖、
   244 个跳转表，**7,347/7,347 函数全部可发射**，全程序只有 `fsincos`(13 处) 和 `verr`(6 处) 两种不支持的指令；
   用 IDA 的 6,369 个函数作种子则全部覆盖（另加 515 个扫描入口）。
6. 因此建议：**移植 NFS3 的重编译器架构到 Rust，翻译 nfs4.exe；本地实现只保留 Win32 HLE、THRASH→Vulkan、
   eacsnd→SDL3 三个干净接口**。不要做全量 HLE 重写，也不要照搬 `nfs-recompiled` 的代码生成模型。
7. NFS4 是 x87 密集的（`fld` 10,701、`fmul` 6,042、`fstp` 8,482、`fnstsw` 1,751），浮点模型（f64 vs 80-bit）、
   浮点比较融合（1,676 处 `fcom;fnstsw;sahf;jcc`）和 x87 栈局部化必须在第一版就做对。
8. 分发/合规：生成代码与 `nfs4.exe` 一律不入库；`.gitignore` 目前只忽略 `.i64/.id0…`，需要补上 exe/dll
   与生成目录，并加一条"禁止提交 >1 MB 文件"的 CI 检查。
