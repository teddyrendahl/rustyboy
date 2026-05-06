# rustyboy — Game Boy Emulator

## Project Goal

Build a cycle-accurate Game Boy (DMG) and Game Boy Color (GBC) emulator in Rust, capable of running commercial ROM files with correct audio, video, and input behavior.

## Collaboration Style

The user writes all code personally. Claude's role is to:
- Explain **what to implement next** and why it fits into the overall architecture
- Provide **technical specifics**: register layouts, memory map addresses, timing values, opcode behavior, hardware quirks
- Answer questions about Game Boy hardware behavior and emulation accuracy
- Review code when asked and point out correctness issues

Claude should **not** write implementation code unless explicitly asked. Prefer detailed explanations, pseudocode, and references to specific hardware documentation over fully-written Rust code.

## Architecture Plan

High-level components to build, roughly in order:

1. **Cartridge** — ROM loading, header parsing, MBC detection *(started)*
2. **Memory Bus** — unified read/write interface connecting all components
3. **CPU (SM83)** — registers, fetch/decode/execute loop, all 500 opcodes, interrupts
4. **Timer** — DIV, TIMA, TMA, TAC registers; timer interrupt
5. **PPU (Pixel Processing Unit)** — OAM, VRAM, scanline renderer, LCD modes, DMA
6. **APU (Audio Processing Unit)** — 4 channels (pulse x2, wave, noise), mixing
7. **Joypad** — input register, joypad interrupt
8. **Serial** — link cable stub (enough for test ROMs to pass)
9. **MBC controllers** — MBC1, MBC2, MBC3, MBC5 for cartridge banking
10. **GBC extensions** — double-speed mode, HDMA, extra VRAM/WRAM banks, palette registers

## Key References

- Pan Docs: comprehensive Game Boy hardware reference (gbdev.io/pandocs)
- SM83 opcode table: rgbds.gbdev.io/docs/v0.6.0/gbz80.7
- Test ROMs: Blargg's test ROMs, Mooneye test suite

## Current State

- `src/cartridge.rs` — ROM loading, header parsing
- `src/bus.rs` — memory map with stubs for VRAM, IO, ExtRAM
- `src/cpu.rs` — all opcodes implemented including HALT bug
- `src/timer.rs` — DIV, TIMA, TMA, TAC; timer interrupt
- `src/serial.rs` — serial stub with serial interrupt; sufficient for test ROMs
- `src/ppu.rs` — dot counter, mode state machine, LY advancement, VBlank interrupt, STAT/LYC interrupt, background renderer with scroll and BGP palette; 160×144 framebuffer populated each frame
- `src/gameboy.rs` — top-level run loop; no display layer yet

## Blargg Test Status

- `cpu_instrs` — all 11 individual tests pass ✅
- `instr_timing` — passes ✅
- `halt_bug` — runs but reports A=0x01 (fail); known edge case, not blocking ⚠️
- `mem_timing` — not yet attempted ⏳
- `interrupt_time` — requires APU, deferred ⏳

### halt_bug investigation notes

Two correctness fixes were applied and are still live:

1. **IF bits 5-7 always read as 1** (`bus.rs`): `IF_ADDR => self.if_ | 0xE0`. On real DMG hardware, reading 0xFF0F always returns bits 5–7 set. Without this, test pair 7 (IE=0xE1, IF=0x00) computes `pending = 0xE1 & 0x00 = 0` (no halt-bug), but correct hardware behavior is `0xE1 & 0xE0 = 0xE0 ≠ 0` (halt-bug fires).

2. **Interrupt dispatch masked to bits 0–4** (`cpu.rs`): `let dispatchable = pending & 0x1F`. After the IF fix, bits 5–7 of `pending` could be set even with no real interrupt pending, which would dispatch to invalid vectors 0x68/0x70/0x78. The halt-bug check still uses the full `pending` value; only dispatch uses `dispatchable`.

After both fixes all 9 DE register probe values are correct. The remaining failure: the test writes its final result from WRAM address 0xD800. That byte is initialized to 0x01 during ROM startup and is never updated to 0x00 (pass) — meaning the comparison logic at 0xC335 (jumping to 0xC811 → `LD (0xA000), A`) never fires the pass path. Root cause is not yet identified; likely a subtle IF state edge case after halt wakeup with IME=0, or the test's internal sequencing. All cpu_instrs pass and commercial game compatibility is the primary goal, so this is deferred.

## CPU — complete ✅

## PPU Milestones

- [x] **Milestone 1 — Mode timing + VBlank interrupt** — dot counter, mode state machine, LY advancement, VBlank interrupt; unblocks `halt_bug`
- [x] **Milestone 2 — STAT register + LYC interrupt** — mode bits, LY=LYC flag, STAT interrupt conditions; needed for `mem_timing`
- [x] **Milestone 3 — Background rendering** — VRAM tile data/tilemaps, SCX/SCY scroll, BGP palette, 160×144 framebuffer
- [x] **Milestone 4 — Display layer** — minifb window, shade-to-RGB conversion, framebuffer blit on VBlank; first visible output
- [x] **Milestone 5 — Window layer** — WX/WY position, window line counter, window tilemap select
- [ ] **Milestone 6 — Sprites (OBJ)** — OAM scan, 10-per-scanline limit, OBP0/OBP1 palettes, priority rules, 8×16 mode
- [ ] **Milestone 7 — OAM DMA** — 0xFF46 write triggers 160-cycle copy into OAM; CPU restricted to HRAM during transfer
- [ ] **Milestone 8 — Accuracy pass (pixel FIFO)** — variable Mode 3 length, fine scroll penalty, sprite fetch stalls; needed to pass `mem_timing`
