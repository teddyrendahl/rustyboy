# rustyboy

A Game Boy (DMG) and Game Boy Color (GBC) emulator written in Rust.

## Usage

```
cargo run --release -- path/to/rom.gb
```

## Blargg Test ROMs

| Test | Status |
|------|--------|
| cpu_instrs/01-special | ✅ Pass |
| cpu_instrs/02-interrupts | ✅ Pass |
| cpu_instrs/03-op sp,hl | ✅ Pass |
| cpu_instrs/04-op r,imm | ✅ Pass |
| cpu_instrs/05-op rp | ✅ Pass |
| cpu_instrs/06-ld r,r | ✅ Pass |
| cpu_instrs/07-jr,jp,call,ret,rst | ✅ Pass |
| cpu_instrs/08-misc instrs | ✅ Pass |
| cpu_instrs/09-op r,r | ✅ Pass |
| cpu_instrs/10-bit ops | ✅ Pass |
| cpu_instrs/11-op a,(hl) | ✅ Pass |
| instr_timing | ✅ Pass |
| halt_bug | ⏳ Pending (needs PPU) |
| mem_timing | ⏳ Pending |
| interrupt_time | ⏳ Pending (needs APU) |

## License

MIT
