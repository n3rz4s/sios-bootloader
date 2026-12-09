# SIOS Bootloader v0.8.5

<p align="center">
  <strong>An x86_64 bootloader written in Rust.</strong>
  <br>
  <em>An x86_64 bootloader developed from the firmware layer upward, with UEFI chainloading, Linux boot preparation, physical memory management, PML4/PML5 page-table construction, and an integrated UEFI ExitBootServices transition.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Architecture-x86__64-informational?style=for-the-badge" alt="x86_64">
  <img src="https://img.shields.io/badge/Firmware-UEFI-blue?style=for-the-badge" alt="UEFI">
  <img src="https://img.shields.io/badge/Legacy%20BIOS-Planned-lightgrey?style=for-the-badge" alt="Legacy BIOS planned">
  <img src="https://img.shields.io/badge/Environment-no__std-purple?style=for-the-badge" alt="no_std">
  <img src="https://img.shields.io/badge/Status-Active%20Development-yellow?style=for-the-badge" alt="Active development">
</p>

---

## Overview

**SIOS Bootloader** is an independent x86_64 bootloader project developed as part of the SIOS ecosystem.

The project is built in Rust around separate firmware, storage, memory, graphics, UI, and Linux boot subsystems. Its current firmware implementation targets UEFI. Legacy BIOS support is a future target and is not implemented in this source snapshot.

The bootloader provides EFI chainloading, Linux kernel image inspection, Linux Boot Protocol data structures, physical kernel and initrd placement, UEFI memory-map processing, E820 generation, a physical page allocator, and PML4/PML5 page-table construction. This version adds an integrated `ExitBootServices()` transition followed by final UEFI memory-map capture and E820 reconstruction in the experimental runtime.

The codebase uses `no_std` outside tests and uses Rust's `core` and `alloc` facilities where required.

## Current milestone — v0.8.5

This version adds the UEFI `ExitBootServices()` transition to the existing x86_64 Linux preparation and paging-validation path.

| Area | Current state |
|---|---|
| UEFI application and firmware integration | Implemented |
| EFI chainloading | Implemented; tested on physical x86_64 UEFI hardware |
| Storage discovery and GPT parsing | Implemented |
| Linux kernel parsing and Boot Protocol structures | Implemented |
| Kernel and initrd physical placement | Implemented in the preparation path |
| UEFI memory map and E820 conversion | Implemented |
| Physical page allocator | Implemented |
| PML4 page-table construction | Implemented |
| PML5 page-table construction | Implemented |
| Page-table mapping and translation validation | Implemented in the development path |
| UEFI `ExitBootServices()` invocation | Implemented in the experimental runtime |
| Final UEFI memory-map capture after exit | Implemented in the experimental runtime |
| Final E820 reconstruction and validation after exit | Implemented in the experimental runtime |
| Native Linux kernel handoff | Not implemented yet |
| Legacy BIOS boot path | Planned |

> **Implementation boundary:** SIOS now invokes UEFI `ExitBootServices()`, captures the returned final memory map, rebuilds and validates an E820 map, and then enters a CPU halt loop. This verifies the firmware-exit path in the current development runtime. It does **not** yet preserve all kernel, initrd, and page-table allocations as final handoff state, install the generated page-table root in `CR3`, enable/switch five-level paging through `CR4.LA57`, place the final Linux boot parameters for handoff, or transfer control to the Linux kernel.

---

## Features

### UEFI firmware support

- Native UEFI application entry point.
- Firmware service initialization.
- UEFI protocol discovery and interaction.
- Graphics Output Protocol integration.
- UEFI keyboard input.
- Firmware console diagnostics.
- UEFI memory-map access.
- UEFI page allocation for development-time page-table storage.
- UEFI `ExitBootServices()` invocation through a dedicated firmware helper.
- Final memory-map retrieval and post-exit processing in the experimental runtime.

### Storage subsystem

The storage subsystem provides access to firmware-exposed storage devices and filesystem volumes.

Current capabilities:

- UEFI Block I/O discovery.
- Simple File System protocol discovery.
- Block-device abstraction.
- Filesystem volume enumeration.
- File metadata inspection.
- File and directory access.
- Device Path parsing.
- GPT partition-table discovery and parsing.
- GPT partition metadata extraction.
- Partition type identification.
- Volume-to-GPT partition association.
- Kernel and initrd file loading from discovered volumes.
- Structured storage errors.

### EFI image loader and chainloading

SIOS includes an EFI executable loading subsystem based on UEFI Boot Services.

Current capabilities:

- EFI image loading.
- File Device Path construction.
- EFI image startup.
- Load-options support.
- EFI chainloading.
- Structured loading errors with execution stages.

EFI chainloading has been tested on physical x86_64 UEFI hardware. This verifies the external EFI application launch path; it does not imply that the separate native Linux handoff is complete.

### Boot configuration and management

The boot-management subsystem provides structured boot-entry representation, validation, and selection.

Current capabilities:

- Boot-entry identifiers and names.
- EFI chainload targets.
- Linux native boot targets.
- Linux EFI Stub targets.
- Boot-entry validation.
- Duplicate identifier detection.
- Default-entry validation.
- Enabled and disabled entries.
- Configurable boot timeout.
- Boot-entry selection.
- Circular navigation between entries.

Supported target types:

| Target | Description |
|---|---|
| `LinuxNative` | Native Linux kernel preparation path |
| `LinuxEfiStub` | Linux kernel launched through its EFI Stub |
| `EfiChainload` | External EFI executable launched through UEFI |

### Linux kernel image parser

The x86_64 Linux image parser is located under `boot/x86_64/linux/`.

Current capabilities:

- Linux kernel image representation.
- Linux setup-header parsing.
- `bzImage` and `zImage` identification.
- Kernel payload-format inspection.
- Kernel metadata extraction.
- 64-bit kernel validation.
- Native x86_64 boot compatibility validation.
- Relocatable-kernel metadata extraction.
- Preferred physical address extraction.
- Kernel alignment information.
- Initrd address-limit extraction.
- Kernel initialization-size extraction.
- Structured parsing errors.

Recognized payload formats include:

- Gzip
- Bzip2
- LZMA
- XZ
- LZ4
- Zstandard
- ELF
- Unknown

### Linux Boot Protocol infrastructure

SIOS implements x86_64 Linux Boot Protocol structures and boot-parameter construction infrastructure.

Current capabilities:

- Linux Boot Protocol structures.
- Linux `boot_params` representation.
- Linux boot-header integration.
- Kernel command-line abstraction and validation.
- Physical-address abstractions.
- Initrd address and size representation.
- Extended physical-address fields.
- E820 memory-entry representation.
- EFI boot-information representation.
- Secure Boot information.
- ACPI RSDP address support.
- Screen-information fields.
- Boot-parameter validation.
- E820 table serialization and entry-count validation.
- E820 ordering and overlap validation.

`BootParamsBuilder` provides the interface for constructing and configuring Linux boot parameters.

### Kernel physical placement

The kernel placement subsystem prepares a parsed x86_64 Linux `bzImage` for loading into physical memory. It is implemented in `boot/x86_64/linux/kernel_placement.rs`.

Current capabilities:

- Setup-header and image validation.
- Linux image-type validation.
- Boot-protocol-version validation.
- 64-bit kernel support validation.
- Relocatable and non-relocatable kernel support.
- Preferred physical load-address handling through `pref_address`.
- `kernel_alignment` and `min_alignment` handling.
- Fallback placement for relocatable kernels.
- Exact-address allocation for non-relocatable kernels.
- Kernel memory sizing through `init_size`.
- Protected kernel image sizing through `syssize`.
- Page-aligned physical allocation.
- Above-4-GiB placement when supported by the kernel header.
- Below-4-GiB restrictions when required.
- Kernel entry-point calculation.
- Copying the protected kernel image into a destination buffer.
- Zero-filling the remaining allocated memory.
- Explicit allocation release.
- Structured placement and allocation errors.

`KernelPlacement` exposes the selected load address, runtime start address, preferred physical address, kernel entry point, required memory size, alignment, page count, and total allocation size.

### Initrd loading and physical placement

The initrd placement subsystem is implemented in `boot/x86_64/linux/initrd_placement.rs`.

Current capabilities:

- Initrd image validation and empty-image rejection.
- Linux Boot Protocol version validation.
- `initrd_addr_max` handling.
- Address-overflow protection.
- Page-aligned allocation and allocation-size calculation.
- Placement above 4 GiB when supported by the kernel header.
- Placement below the permitted address limit when required.
- Highest-address allocation strategy.
- Minimum physical-address restriction.
- Physical allocation ownership.
- Initrd image copying and zero-filling.
- Source-image and destination-buffer size validation.
- Explicit allocation release.
- Structured placement errors.

`InitrdPlacement` exposes the selected physical address, original image size, page count, allocation size, and allocation boundaries.

### Physical memory management

The x86_64 physical memory subsystem is located under `boot/x86_64/memory/`.

Current capabilities:

- Physical memory region and range representations.
- Memory-region classification.
- Physical page allocator.
- Free physical-range tracking.
- Allocation-record management.
- Contiguous physical-page allocation.
- 4 KiB page management.
- Configurable allocation alignment.
- Minimum and exclusive maximum physical-address constraints.
- Lowest-address and highest-address allocation strategies.
- Physical memory-range reservation.
- Physical-page deallocation.
- Adjacent free-range merging.
- Allocation ownership validation.
- Allocation statistics and free-memory tracking.
- Largest available contiguous-range tracking.

The `PhysicalPageAllocator` operates on explicitly supplied memory regions and allocates only from regions classified as `Usable`. Allocation requests are configured through `AllocationRequest`.

### PML4 and PML5 page-table subsystem

The page-table implementation is located in:

`boot/x86_64/memory/paging.rs`

SIOS now contains a generic page-table builder that can construct both standard four-level x86_64 paging hierarchies and five-level paging hierarchies.

#### Paging modes

| Mode | Root level | Virtual-address width | Levels |
|---|---|---:|---:|
| `PagingMode::FourLevel` | PML4 | 48 bits | 4 |
| `PagingMode::FiveLevel` | PML5 | 57 bits | 5 |

Each page-table page contains 512 entries and is represented by a 4 KiB-aligned `PageTable` structure.

#### Current capabilities

- PML4 hierarchy construction.
- PML5 hierarchy construction.
- CPUID-based paging-capability detection.
- Physical-address-width detection and validation.
- Five-level paging capability detection (`LA57`).
- NX capability detection.
- Global-page capability detection.
- Page-table entry representation and flag handling.
- Present, writable, user-accessible, write-through, cache-disable, global, and no-execute leaf flags.
- Mapping of individual 4 KiB pages.
- Mapping of page-aligned ranges.
- Identity-range mapping.
- Virtual-to-physical translation through constructed tables.
- Canonical virtual-address validation for the selected paging mode.
- Physical-address alignment and range validation.
- Zero-initialized table validation.
- Duplicate-mapping detection.
- Corrupt-entry detection.
- Table-count tracking and overflow protection.
- Pluggable page-table storage through the `PageTableStorage` trait.
- Structured page-table and storage errors.

The builder exposes the root physical address, selected paging mode, detected physical-address width, and number of allocated table pages.

#### Page-table storage

`PageTableStorage` separates page-table construction from the mechanism used to obtain physical frames. The current UEFI implementation is located in:

`boot/x86_64/uefi/page_table_memory.rs`

`UefiPageTableMemory` currently:

- Allocates one UEFI `LOADER_DATA` page for each page-table frame.
- Checks 4 KiB physical alignment.
- Initializes each table to zero.
- Tracks allocated frames by physical address.
- Provides immutable and mutable table access to `PageTableBuilder`.
- Releases allocated frames when dropped.
- Provides `preserve_for_handoff()` to intentionally prevent automatic release when ownership must survive a transition.

The storage trait allows a different physical-frame provider to be added later without rewriting the page-table builder.

#### Current validation boundary

The development runtime currently constructs PML4 and PML5 trees, maps the staged kernel and initrd identity ranges, and verifies translations. It also checks that an address outside the 48-bit canonical range is rejected by PML4 and can be mapped through the PML5 path.

This is page-table construction and software validation. The current implementation does **not** yet:

- Load the generated root address into `CR3`.
- Enable or switch `CR4.LA57`.
- Activate the generated address space on the processor.
- Implement a complete transition into the Linux kernel.

Only 4 KiB leaf mappings are currently supported by the builder. Large-page mappings are explicitly rejected rather than silently interpreted.

### UEFI memory-map integration

The UEFI memory-map subsystem is implemented in `boot/x86_64/uefi/memory_map.rs` and provides `UefiMemoryMapSnapshot`.

Current capabilities:

- UEFI memory-map descriptor capture and enumeration.
- Physical-address extraction.
- Page-count and descriptor-alignment validation.
- Address-overflow protection.
- Empty-map rejection.
- Sorting by physical address.
- Overlapping-descriptor detection.
- UEFI memory-type identification.
- UEFI memory-attribute extraction.
- Write-back and special-purpose attribute detection.
- Conversion into internal `MemoryRegion` representations.
- Physical allocator memory-region generation.
- Structured memory-map errors.

The subsystem recognizes reserved, loader, boot-services, runtime-services, conventional, unusable, ACPI, MMIO, persistent, unaccepted, and unknown UEFI memory types.

The allocator projection distinguishes conventional write-back memory from firmware, reserved, ACPI, persistent, unusable, and MMIO regions. Conventional memory is exposed as usable only when it has the write-back attribute and is not marked special-purpose.

### UEFI Memory Map to Linux E820

The E820 conversion subsystem is implemented in `boot/x86_64/linux/e820.rs`.

Current capabilities:

- UEFI memory-region to E820 conversion.
- Linux E820 memory-type mapping.
- RAM, reserved, ACPI reclaimable, ACPI NVS, unusable, persistent, and soft-reserved classifications.
- Configurable soft-reserved handling.
- `efi=nosoftreserve` command-line option support.
- E820 entry validation.
- Physical-address overflow protection.
- E820 sorting and normalization.
- Adjacent-region merging when memory types match.
- Output-capacity validation.
- Structured conversion errors.

The resulting E820 entries can be integrated into Linux `boot_params` through the boot-parameter builder.

### UEFI ExitBootServices transition

The UEFI exit helper is implemented in:

`boot/x86_64/uefi/exit_boot_services.rs`

It exposes the internal function `__sios_uefi_exit_boot_services()`, which invokes the UEFI `ExitBootServices()` service through the `uefi` crate and returns the final memory map as `MemoryMapOwned`.

The experimental runtime integrates the transition with the following sequence:

1. Reserves capacity for the final UEFI memory-map snapshot and final E820 map before leaving Boot Services.
2. Runs the current Linux kernel/initrd staging and PML4/PML5 validation path.
3. Releases the temporary request and staging result before requesting the firmware transition.
4. Calls `__sios_uefi_exit_boot_services()`.
5. Captures the returned final UEFI descriptors into a preallocated `UefiMemoryMapSnapshot`.
6. Rebuilds the E820 map from that final snapshot, applying the `efi=nosoftreserve` command-line policy.
7. Validates that the final E820 map is non-empty and does not exceed the Linux boot-protocol entry limit used by this runtime (128 entries).
8. Retains the final map objects without running their destructors and enters the architecture halt routine.

The helper itself does not require a custom assembly implementation: the UEFI service performs the firmware transition. Assembly is used only by the subsequent x86_64 halt routine, `__sios_x86_64_halt`, which disables interrupts and loops on `hlt`.

**Current boundary:** The runtime reaches the post-`ExitBootServices()` path and validates the final firmware memory description, but it deliberately halts instead of continuing into the Linux kernel. The final E820 map generated after the transition is currently validated by the runtime; this is not yet a completed final `boot_params` handoff.

### Experimental native Linux preparation path

The current `runtime/mod.rs` contains an experimental development path used to exercise kernel preparation, memory-management components, paging construction, and the UEFI firmware-exit sequence. It is not the final runtime architecture.

The current path performs these operations:

1. Reads the Linux kernel image from a discovered filesystem volume.
2. Reads and combines configured initrd images when necessary.
3. Parses and validates the Linux kernel image.
4. Validates the kernel command line.
5. Captures and validates the current UEFI memory map.
6. Builds a Linux-compatible E820 map for the preparation stage.
7. Initializes the physical page allocator from the UEFI memory map.
8. Calculates kernel and initrd physical placement.
9. Constructs Linux boot parameters for the preparation stage.
10. Copies the kernel and initrd into UEFI-allocated physical buffers.
11. Builds PML4 and PML5 page-table probes.
12. Verifies identity mappings and selected translations.
13. Reserves buffers for the final UEFI memory map and E820 result.
14. Calls UEFI `ExitBootServices()`.
15. Captures the final UEFI memory map and rebuilds the final E820 map.
16. Validates the final E820 map and enters the x86_64 halt loop.

This path is a preparation and firmware-transition validation harness. The current runtime does not yet preserve all staged kernel, initrd, and page-table allocations as final handoff state, install the generated page tables in the processor, complete final physical placement of Linux boot parameters, or perform the native Linux kernel handoff.

The final runtime is expected to be redesigned separately from this experimental UI/runtime module.

### Graphics engine

The graphics subsystem is implemented independently of an external UI framework.

Components include:

- Framebuffer abstraction.
- Custom software renderer.
- Rectangle and primitive rendering.
- Line drawing.
- Circle rendering.
- Rounded-rectangle rendering.
- Color management and RGBA support.
- Bitmap font rendering.
- Text measurement and drawing.
- Image representation.
- Compositing system.
- Layer management.
- Clipping support.
- Region-based rendering.

### Declarative UI engine

The current source snapshot includes a lightweight declarative UI engine designed for the boot environment. It separates the UI tree, layout calculation, styling, painting, and rendering.

Current capabilities:

- Element-tree management.
- Fixed-capacity UI tree.
- Parent-child relationships.
- Element identification.
- Visibility and enabled state.
- Layout engine and dimension abstractions.
- Layout-direction support.
- Declarative styling API.
- Widget-based UI construction.
- Custom painting pipeline.
- Dirty-region rendering.
- Background and foreground styling.
- Border and border-radius support.
- Font scaling.
- Element opacity control using an 8-bit value.

Built-in widgets:

- `Panel`
- `Label`
- `Button`
- `List`

A CSS-based styling layer is a future direction; the current source snapshot uses the existing Rust styling API and should not be mistaken for a completed CSS implementation.

### Keyboard input

- UEFI keyboard input.
- Navigation events.
- Selection confirmation.
- Cancellation events.
- Keyboard-driven boot-menu navigation.

---

## Architecture

The project is organized into independent subsystems so firmware interaction, storage, architecture-specific memory management, Linux boot preparation, graphics, and UI logic can evolve separately.

### Source structure

```text
src/
├── bin/
│   └── chainload_test.rs
│
├── boot/
│   ├── config.rs
│   ├── entry.rs
│   ├── error.rs
│   ├── manager.rs
│   ├── mod.rs
│   │
│   ├── efi/
│   │   ├── chainload.rs
│   │   ├── error.rs
│   │   ├── image.rs
│   │   ├── mod.rs
│   │   └── path.rs
│   │
│   ├── storage/
│   │   ├── device.rs
│   │   ├── device_path.rs
│   │   ├── error.rs
│   │   ├── gpt.rs
│   │   ├── manager.rs
│   │   ├── mod.rs
│   │   ├── protocols.rs
│   │   └── volume.rs
│   │
│   └── x86_64/
│       ├── address.rs
│       ├── cpu.rs
│       ├── mod.rs
│       ├── asm/
│       │   └── halt.asm
│       │
│       ├── linux/
│       │   ├── boot_params.rs
│       │   ├── command_line.rs
│       │   ├── e820.rs
│       │   ├── error.rs
│       │   ├── header.rs
│       │   ├── image.rs
│       │   ├── initrd_placement.rs
│       │   ├── kernel_placement.rs
│       │   ├── mod.rs
│       │   └── protocol.rs
│       │
│       ├── memory/
│       │   ├── allocator.rs
│       │   ├── error.rs
│       │   ├── mod.rs
│       │   ├── paging.rs
│       │   └── region.rs
│       │
│       └── uefi/
│           ├── exit_boot_services.rs
│           ├── memory_map.rs
│           ├── mod.rs
│           └── page_table_memory.rs
│
├── firmware/
│   ├── mod.rs
│   └── protocols.rs
│
├── graphics/
│   ├── color.rs
│   ├── compositor.rs
│   ├── font.rs
│   ├── framebuffer.rs
│   ├── image.rs
│   ├── mod.rs
│   ├── renderer.rs
│   └── text.rs
│
├── input/
│   ├── keyboard.rs
│   └── mod.rs
│
├── runtime/
│   └── mod.rs
│
├── ui/
│   ├── element.rs
│   ├── layout.rs
│   ├── mod.rs
│   ├── paint.rs
│   ├── style.rs
│   ├── tree.rs
│   └── widgets/
│       ├── button.rs
│       ├── label.rs
│       ├── list.rs
│       ├── mod.rs
│       └── panel.rs
│
├── lib.rs
└── main.rs
```

### Main subsystem boundaries

- **`boot/efi/`** — EFI image loading and chainloading through UEFI Boot Services.
- **`boot/storage/`** — storage discovery, block-device access, filesystem volumes, GPT parsing, and Device Path handling.
- **`boot/x86_64/linux/`** — Linux kernel parsing, Boot Protocol structures, command-line handling, E820 generation, and kernel/initrd placement.
- **`boot/x86_64/memory/`** — physical memory allocator, region abstractions, and generic page-table construction.
- **`boot/x86_64/uefi/`** — UEFI-specific memory-map processing, UEFI-backed page-table frame storage, and the `ExitBootServices()` helper.
- **`boot/x86_64/cpu.rs` and `boot/x86_64/asm/halt.asm`** — the x86_64 halt entry used after post-exit validation.
- **`graphics/`** — framebuffer, rendering, text, and compositing.
- **`ui/`** — element tree, layout, styles, painting, and widgets.
- **`runtime/`** — current experimental runtime and development harness; not the final runtime design.

---

## Design principles

### 1. Subsystem isolation

Each subsystem has a defined responsibility and exposes interfaces to other components. Firmware-specific code is kept separate from Linux boot structures and architecture-specific memory logic.

### 2. `no_std` environment

The library is built with `no_std` outside tests. It uses `core` and `alloc` where appropriate and explicitly manages firmware-facing operations and physical-memory resources.

### 3. Explicit physical memory management

Physical memory allocation is handled by a dedicated allocator. Allocation requests describe page count, alignment, address boundaries, and allocation strategy. Firmware memory descriptors are validated and converted into internal memory regions before they are passed to the allocator.

### 4. Pluggable page-table storage

`PageTableBuilder` is independent of the mechanism that allocates and accesses page-table frames. The `PageTableStorage` trait allows storage backends to be replaced or extended without rewriting page-table traversal and mapping logic.

### 5. Architecture-aware implementation

The current implementation targets x86_64. CPU paging capabilities and virtual-address canonicality are checked using the selected paging mode. Other processor architectures are outside the current project scope.

### 6. Incremental development

The project distinguishes working firmware functionality, implemented low-level infrastructure, experimental integration paths, and unfinished transitions. Page-table construction is not described as active hardware paging until the processor setup and handoff path are implemented.

---

## Technology stack

| Component | Technology |
|---|---|
| Programming language | Rust |
| Runtime model | `no_std` + `alloc` |
| Current firmware target | UEFI |
| Processor architecture | x86_64 |
| Storage access | UEFI protocols |
| Partition scheme | GPT |
| Graphics | Custom software renderer |
| UI | Custom declarative UI engine |
| Physical memory management | Custom physical page allocator |
| Paging formats | Four-level PML4 and five-level PML5 construction |
| Firmware memory map | UEFI Memory Map |
| Firmware exit | UEFI `ExitBootServices()` |
| Linux memory map | E820 |
| Physical page size | 4 KiB |
| Linux support | Image parsing, Boot Protocol structures, E820 conversion, kernel/initrd placement |

---

## Development status

SIOS Bootloader v0.8.5 is under active development. The table below describes the implementation boundary represented by this source snapshot, with physical EFI chainloading validation noted separately.

| Component | Status |
|---|---|
| UEFI application entry point | Implemented |
| UEFI runtime initialization | Implemented |
| UEFI protocol discovery | Implemented |
| Graphics Output Protocol integration | Implemented |
| UEFI keyboard input | Implemented |
| Storage discovery | Implemented |
| Block I/O abstraction | Implemented |
| Filesystem volume discovery | Implemented |
| File metadata and file access | Implemented |
| GPT parsing | Implemented |
| Device Path parsing | Implemented |
| EFI image loading | Implemented |
| EFI chainloading | Implemented; tested on physical hardware |
| Boot configuration and entry management | Implemented |
| Linux kernel image parser (x86_64) | Implemented |
| Linux kernel header parsing | Implemented |
| Linux Boot Protocol structures | Implemented |
| Linux `boot_params` builder | Implemented |
| Kernel command-line validation | Implemented |
| Physical memory regions and ranges | Implemented |
| Physical page allocator | Implemented |
| Kernel physical placement | Implemented |
| Initrd physical placement | Implemented |
| Kernel and initrd image copying in staging path | Implemented in experimental path |
| UEFI memory-map snapshot and validation | Implemented |
| UEFI memory-map allocator projection | Implemented |
| UEFI Memory Map to E820 conversion | Implemented |
| E820 normalization and validation | Implemented |
| E820 integration into Linux `boot_params` | Implemented |
| CPU paging-capability detection | Implemented |
| PML4 page-table builder | Implemented |
| PML5 page-table builder | Implemented |
| 4 KiB page mapping and translation | Implemented |
| Runtime page-table mapping validation | Experimental integration implemented |
| Large-page mappings | Not implemented |
| Loading page-table root into `CR3` | Planned |
| Enabling / switching `CR4.LA57` | Planned |
| UEFI `ExitBootServices()` invocation | Implemented in experimental runtime |
| Final UEFI memory-map capture after exit | Implemented in experimental runtime |
| Final E820 reconstruction and validation after exit | Implemented in experimental runtime |
| Post-exit x86_64 halt path | Implemented |
| Persistent kernel/initrd/page-table allocations through handoff | Planned |
| Final Linux boot-parameter physical placement | Planned |
| Native Linux kernel handoff | Planned |
| Final runtime architecture | Planned |
| CSS-based UI styling layer | Planned |
| Legacy BIOS entry and boot path | Planned |
| Persistent boot configuration | Planned |
| Boot-entry autodetection | Planned |
| Recovery environment | Planned |

---

## Roadmap

### Phase 1 — UEFI foundation

- [x] UEFI application entry point
- [x] UEFI service initialization
- [x] Storage and filesystem discovery
- [x] GPT parsing and Device Path handling
- [x] EFI image loading
- [x] EFI chainloading
- [x] Physical-hardware chainloading test

### Phase 2 — Graphics and UI foundation

- [x] Framebuffer abstraction
- [x] Custom renderer
- [x] Bitmap font and text rendering
- [x] Graphics compositor
- [x] UI element tree
- [x] Layout engine
- [x] Styling API
- [x] Widget system
- [x] Keyboard navigation
- [x] Dirty-region rendering
- [ ] CSS-based styling layer

### Phase 3 — Native Linux preparation (x86_64)

- [x] Linux kernel image parsing
- [x] Linux kernel header parsing
- [x] Linux Boot Protocol structures
- [x] Linux `boot_params` construction
- [x] Kernel command-line validation
- [x] Physical page allocator
- [x] Kernel physical placement
- [x] Initrd physical placement
- [x] Kernel and initrd staging copies
- [x] UEFI memory-map capture and validation
- [x] UEFI Memory Map to E820 conversion
- [x] E820 normalization and integration
- [x] CPU paging-capability detection
- [x] PML4 page-table construction
- [x] PML5 page-table construction
- [x] Mapping and translation validation
- [ ] Persistent allocations for final handoff
- [ ] Final command-line and boot-parameter physical placement
- [x] UEFI `ExitBootServices()` invocation in the experimental runtime
- [x] Final UEFI memory-map capture after exit
- [x] Final E820 reconstruction and validation after exit
- [x] Post-exit x86_64 halt path
- [ ] Processor paging-state transition
- [ ] Native Linux kernel handoff

### Phase 4 — Firmware and runtime expansion

- [ ] Final runtime architecture
- [ ] Legacy BIOS entry stage
- [ ] BIOS disk and memory discovery
- [ ] BIOS-to-long-mode transition
- [ ] Shared boot-core interfaces for UEFI and BIOS
- [ ] Persistent boot configuration
- [ ] Boot-entry autodetection
- [ ] Recovery environment
- [ ] Extended diagnostics

---

## Building

The current firmware target is `x86_64-unknown-uefi`.

Install or update the Rust toolchain:

```bash
rustup update
```

Install the UEFI target:

```bash
rustup target add x86_64-unknown-uefi
```

Build the UEFI binary:

```bash
cargo build --release --target x86_64-unknown-uefi
```

The exact build configuration and output artifact depend on the repository's Cargo manifest and target configuration.

## Testing

Run the library test suite:

```bash
cargo test --lib
```

Recommended environments:

- QEMU with OVMF firmware.
- UEFI-capable virtual machines.
- Physical x86_64 hardware with UEFI firmware.

Test bootloader changes in a virtual machine before using them on physical hardware. Native kernel handoff and firmware-transition work should be treated as experimental until the full transition path is implemented and validated.

---

## Part of the SIOS ecosystem

SIOS Bootloader is developed as part of **SIOS**, an independent operating-system project. It is intended to provide the boot infrastructure for the wider SIOS ecosystem.

---

## License

License information will be added when the project license is finalized.

---

<p align="center">
  <strong>SIOS Bootloader</strong>
  <br>
  <em>Built from the firmware up.</em>
  <br><br>
  Copyright 2026 SIOS Corporation
</p>