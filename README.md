# SIOS Bootloader v1.2.0

<p align="center">
  <strong>An x86_64 UEFI bootloader written in Rust.</strong>
  <br>
  <em>A custom boot environment with its own graphics renderer, declarative UI engine, storage subsystem, EFI chainloading, and native Linux kernel handoff.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Architecture-x86__64-informational?style=for-the-badge" alt="x86_64">
  <img src="https://img.shields.io/badge/Firmware-UEFI-blue?style=for-the-badge" alt="UEFI">
  <img src="https://img.shields.io/badge/Environment-no__std-purple?style=for-the-badge" alt="no_std">
  <img src="https://img.shields.io/badge/Status-Active%20Development-yellow?style=for-the-badge" alt="Active development">
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge" alt="GPL-3.0">
</p>

---

## Overview

**SIOS Bootloader** is an independent x86_64 bootloader project developed as part of the SIOS ecosystem.

It is written in Rust and targets UEFI firmware. The project is built around separate firmware, storage, memory-management, graphics, UI, and architecture-specific Linux boot subsystems.

SIOS supports EFI application chainloading and a native Linux boot path. The native path prepares the Linux Boot Protocol environment, places the kernel and initrd in physical memory, constructs the required memory mappings, exits UEFI Boot Services, and transfers control to the Linux kernel through a dedicated x86_64 assembly handoff routine.

The project uses `no_std` outside tests and relies on Rust's `core` and `alloc` facilities where required. Low-level CPU transition routines are kept in separate assembly source files.

## Screenshots

### SIOS Boot Menu

![SIOS Boot Menu](assets/boot-menu.png)

### Native Linux Boot Test

![Native Linux Load](assets/boot-test.png)

---

## What's new in v1.2.0

Version **1.2.0** introduces Native Linux Handoff Hardening and Storage Selectors, building on the native Linux kernel handoff introduced in v1.0.0.

### Native Linux Handoff Hardening

- Extended E820 memory maps through `SETUP_E820_EXT` for maps exceeding the standard 128-entry table.
- Final UEFI memory-map coverage validation for critical handoff regions.
- ACPI RSDP signature, length, and checksum validation.
- LA57 compatibility checks against CPU capabilities and Linux kernel boot-header flags.
- Preallocated storage for extended E820 data before `ExitBootServices()`.

### Storage Selectors

- `SelfVolume` — selects the filesystem volume from which SIOS was launched.
- `PartUuid` — selects a GPT partition by its unique partition GUID.
- `Auto` — resolves a volume by searching for the requested file and rejects ambiguous matches.
- UEFI Hard Drive Device Path signature extraction and GPT partition identification.
- Explicit volume selection for native Linux boot targets and EFI chainloading.

The native Linux boot path continues to transfer control directly to the kernel without relying on an external boot manager or the Linux EFI Stub.

This is an active development project; these changes do not imply compatibility with every Linux kernel, firmware implementation, or hardware platform.

---

## Features

### UEFI firmware support

- Native UEFI application entry point.
- Firmware service initialization and protocol discovery.
- Graphics Output Protocol integration.
- UEFI keyboard input.
- Firmware console diagnostics.
- UEFI memory-map access and processing.
- UEFI page allocation for boot-time data structures.
- `ExitBootServices()` transition and final memory-map capture.

### Storage subsystem

- UEFI Block I/O discovery.
- Simple File System protocol discovery.
- Block-device abstraction.
- Filesystem volume enumeration.
- File and directory access.
- Device Path parsing.
- GPT partition-table discovery and parsing.
- Partition metadata extraction and identification.
- Volume-to-GPT partition association.
- Kernel and initrd loading from discovered volumes.
- Explicit volume selection through `SelfVolume`, `PartUuid`, and `Auto`.
- UEFI Hard Drive Device Path signature extraction.
- Ambiguous volume resolution detection.
- Structured storage errors.

### EFI image loader and chainloading

- EFI image loading through UEFI Boot Services.
- File Device Path construction.
- EFI image startup and load-options support.
- EFI chainloading.
- Structured loading errors with execution stages.

EFI chainloading has been tested on physical x86_64 UEFI hardware.

### Boot configuration and management

- Structured boot-entry representation.
- EFI chainload targets.
- Native Linux boot targets.
- Linux EFI Stub targets.
- Boot-entry validation and duplicate-ID detection.
- Default-entry validation.
- Enabled and disabled entries.
- Configurable boot timeout.
- Boot-entry selection and circular navigation.

Supported target types:

| Target | Description |
|---|---|
| `LinuxNative` | Native Linux kernel boot path |
| `LinuxEfiStub` | Linux kernel launched through its EFI Stub |
| `EfiChainload` | External EFI executable launched through UEFI |

### Linux kernel image parser

- x86_64 Linux kernel image parsing.
- Linux setup-header parsing.
- `bzImage` and `zImage` identification.
- Kernel metadata extraction.
- 64-bit kernel validation.
- Relocatable-kernel metadata.
- Preferred physical address and alignment extraction.
- Initrd address-limit and kernel initialization-size extraction.
- Structured parsing errors.

Recognized payload formats include gzip, bzip2, LZMA, XZ, LZ4, Zstandard, ELF, and unknown formats.

### Linux Boot Protocol

- Linux Boot Protocol structures.
- Linux `boot_params` representation.
- Linux boot-header integration.
- Kernel command-line abstraction and validation.
- Initrd address and size representation.
- Extended physical-address fields.
- E820 memory-entry representation.
- EFI boot-information fields.
- ACPI RSDP address support and validation.
- Extended E820 tables through Linux `setup_data` records.
- Secure Boot information.
- Boot-parameter validation and E820 table validation.

### Native Linux kernel loading

The native x86_64 Linux path includes:

- Kernel image validation and physical placement.
- Initrd loading and physical placement.
- Kernel command-line preparation.
- Linux `boot_params` construction.
- UEFI memory-map processing.
- UEFI-to-E820 conversion.
- Final E820 reconstruction from the memory map returned after `ExitBootServices()`.
- Physical page allocation and reservation.
- PML4 and PML5 page-table construction.
- Identity mapping of required handoff regions.
- ACPI RSDP signature, length, and checksum validation.
- Extended E820 memory-map support.
- Final memory-map coverage validation for critical handoff regions.
- Linux kernel compatibility checks for active five-level paging.
- Paging-state preparation.
- Final x86_64 CPU transition and Linux entry-point jump.

The final handoff routine is implemented in a separate assembly file. Rust prepares and validates the handoff state; assembly performs the low-level register, stack, descriptor-table, paging, and control-transfer operations.

### Physical memory management

- Physical memory region and range representations.
- Physical page allocator.
- Free physical-range tracking.
- Contiguous 4 KiB page allocation.
- Configurable alignment.
- Minimum and maximum physical-address constraints.
- Lowest-address and highest-address allocation strategies.
- Physical memory-range reservation and deallocation.
- Adjacent free-range merging.
- Allocation ownership validation and memory statistics.

### PML4 and PML5 page tables

- Four-level PML4 hierarchy construction.
- Five-level PML5 hierarchy construction.
- CPUID-based paging capability detection.
- Physical-address-width detection and validation.
- LA57 and NX capability detection.
- Page-table entry flags.
- 4 KiB page mappings and identity mappings.
- Virtual-to-physical translation.
- Canonical virtual-address validation.
- Duplicate-mapping and corrupt-entry detection.
- Pluggable page-table storage through `PageTableStorage`.

The builder currently supports 4 KiB leaf mappings; large-page mappings are not implemented.

### Graphics engine

- Framebuffer abstraction.
- Custom software renderer.
- Rectangle, line, circle, and rounded-rectangle drawing.
- Color management and RGBA support.
- Bitmap font rendering.
- Text measurement and drawing.
- Image representation.
- Compositing and layer management.
- Clipping and region-based rendering.

### Declarative UI engine

- Element-tree management.
- Parent-child relationships and element identification.
- Visibility and enabled state.
- Layout engine and dimension abstractions.
- Layout-direction support.
- Declarative Rust styling API.
- Widget-based UI construction.
- Custom painting pipeline.
- Dirty-region rendering.
- Background, foreground, border, and border-radius styling.
- Font scaling and element opacity.

Built-in widgets include `Panel`, `Label`, `Button`, and `List`.

### Keyboard and diagnostics

- UEFI keyboard input.
- Navigation, selection, and cancellation events.
- Keyboard-driven boot-menu navigation.
- UART serial diagnostics.
- Dedicated assembly routines for low-level hardware operations.

---

## Architecture

The project is organized into independent subsystems:

```text
src/
├── bin/
├── boot/
│   ├── efi/
│   ├── storage/
│   └── x86_64/
│       ├── asm/
│       ├── linux/
│       ├── memory/
│       └── uefi/
├── firmware/
├── graphics/
├── runtime/
└── ui/
```

Architecture-specific Linux boot code is kept under `boot/x86_64/linux/`. CPU transition routines are kept in separate `.asm` files and exposed to Rust through explicit external interfaces.

---

## Building

A compatible Rust toolchain and the UEFI target are required.

Update Rust:

```bash
rustup update
```

Install the target:

```bash
rustup target add x86_64-unknown-uefi
```

Build:

```bash
cargo build --release --target x86_64-unknown-uefi
```

The resulting EFI executable is placed in Cargo's target directory for `x86_64-unknown-uefi`.

The exact build configuration and firmware setup depend on the project's current Cargo configuration.

## Testing

Recommended testing environments:

- QEMU with OVMF firmware.
- UEFI-capable virtual machines.
- Physical x86_64 hardware with UEFI firmware.

Use a disposable virtual machine or test device when experimenting with bootloader changes. Native boot behavior can vary with firmware, kernel configuration, memory layout, and hardware.

For serial diagnostics, configure the emulator to expose a serial port and use a matching Linux kernel console argument when needed, for example:

```text
console=tty0 console=ttyS0,115200n8
```

---

## Development status

SIOS Bootloader is under active development. The native Linux handoff is implemented and has been used to load the Linux kernel. Version 1.2.0 adds handoff hardening and explicit storage selectors, but the project is not yet intended to be treated as a universally compatible, production-ready bootloader.

Planned areas include:

- Legacy BIOS support.
- Persistent boot configuration.
- Boot-entry autodetection.
- Advanced boot options and recovery environment.
- Expanded diagnostics and hardware compatibility.
- Further testing across firmware implementations and physical systems.

---

## Part of the SIOS ecosystem

SIOS Bootloader is developed as part of **SIOS**, an independent operating-system project focused on building custom system components and desktop infrastructure.

---

## License

SIOS Bootloader is licensed under the **GNU General Public License v3.0**.

You may use, study, modify, and redistribute this software under the terms of GPL-3.0. If you distribute a modified version, the license requires you to provide the corresponding source code under the terms of the license.

See the [`LICENSE`](LICENSE) file for the complete license text.

---

<p align="center">
  <strong>SIOS Bootloader</strong>
  <br>
  <em>Built from the firmware up.</em>
</p>
