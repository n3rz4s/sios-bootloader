## Critical EFI handoff fix for native Linux boot

**Upgrade to v2.1.0 if you boot Linux directly through SIOS.**

Keep your existing `config.sios`. This fix applies to `type: linux`
entries. EFI chainloading and the Linux EFI stub follow separate paths.

### What went wrong

**Stable v2.0.0** passed the E820 memory map to Linux but left
`boot_params.efi_info` empty. Linux could start without exposing
EFI variables.

In that case, `efibootmgr` reported:

```text
EFI variables are not supported on this system.
```

The firmware boot entries remained in NVRAM, but Linux could not
access them through the expected EFI interfaces.

**An intermediate development build** supplied the EFI pointers
but omitted the EFI tables from the transition page tables.

During early AMD SEV detection, the Linux decompressor could access
the EFI System Table while still using the SIOS page tables.

In QEMU this caused a page fault, a double fault and finally a
triple fault. A machine that automatically retries the same boot
entry could enter a boot loop before Linux printed an error.

### Technical investigation

The reproduced failure occurred while Linux attempted to read
the EFI Configuration Table pointer.

| Parameter | Value |
|---|---|
| EFI System Table | `0x7F9EC018` |
| Fault address (CR2) | `0x7F9EC088` |
| Transition CR3 | `0x7EA02000` |
| Configuration Table field offset | `0x70` |
| Failure | Triple Fault |

The fault occurred before Linux installed its own identity
page tables.

### What changed

- Implemented native Linux EFI Information Structure population.
- Added the `EL64` EFI loader signature.
- Added EFI System Table physical address handoff.
- Preserved the original final EFI memory map.
- Preserved firmware memory descriptor sizes and versions.
- Added EFI System Table identity mapping.
- Added EFI Configuration Table identity mapping.
- Added EFI boot parameter validation.
- Added regression tests for physical addresses above 4 GiB.
- Restored EFI variable access in tested configurations.

### Validation

| Test | Result |
|---|---|
| Rust unit tests | 85/85 passed |
| x86_64 UEFI release build | Passed |
| QEMU + OVMF | Passed |
| CachyOS 7.3.9 | Passed |
| CachyOS 6.18.68 LTS | Passed |
| Simulated AMD SEV capability detection | Passed |
| EFI variable enumeration | Passed |
| EFI variable write | Passed |

QEMU with OVMF reproduced the original triple fault using
simulated SEV capability checks.

Both tested CachyOS kernels reached initramfs and successfully
accessed EFI variables after the fix.

The simulation exercised the detection path without enabling
encrypted guest memory.

### Upgrade and verify

1. Keep a working fallback boot entry.
2. Download all three release assets into a separate directory.
3. Verify their checksums.
4. Back up the installed executable.
5. Replace `BOOTX64.EFI`.
6. Keep your existing `config.sios`.
7. Boot Linux through SIOS and verify EFI availability.

No configuration migration is required.

### Release assets

| File | Description |
|---|---|
| `BOOTX64.EFI` | x86_64 UEFI executable |
| `config.sios` | Example boot configuration |
| `SHA256SUMS` | SHA-256 integrity checksums |

### Verify downloaded files

```bash
sha256sum -c SHA256SUMS
```

### Verify EFI after boot

```bash
cat /sys/firmware/efi/fw_platform_size

sudo efibootmgr -v
```

On a 64-bit UEFI installation with EFI variables enabled,
expect `64` and the firmware boot entries.

### Compatibility

- Architecture — x86_64
- Firmware — UEFI
- Configuration — Compatible with v2.0.0
- Platform-specific workarounds — None introduced

---

[Official Website](https://n3rz4s.github.io/sios-bootloader/)

[Installation Guide](https://n3rz4s.github.io/sios-bootloader/docs/installation.html)

[Architecture](https://n3rz4s.github.io/sios-bootloader/docs/architecture.html)

[Full Changelog](https://github.com/n3rz4s/sios-bootloader/compare/v2.0.0...v2.1.0)

**SIOS Corporation — Developed by n3rz4s**