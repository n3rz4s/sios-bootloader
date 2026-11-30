# SIOS Bootloader

<p align="center">
  <strong>A modern UEFI bootloader written entirely in Rust.</strong>
  <br>
  <em>Built from the ground up with a custom graphics renderer, declarative UI engine, storage subsystem, EFI image loader, physical memory manager, and native Linux boot infrastructure.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Firmware-UEFI-blue?style=for-the-badge" alt="UEFI">
  <img src="https://img.shields.io/badge/Architecture-x86__64-informational?style=for-the-badge" alt="x86_64">
  <img src="https://img.shields.io/badge/Environment-no__std-purple?style=for-the-badge" alt="no_std">
  <img src="https://img.shields.io/badge/Status-Active%20Development-yellow?style=for-the-badge" alt="Active Development">
</p>

---

## Overview

**SIOS Bootloader** is an independent UEFI bootloader developed as part of the SIOS ecosystem.

Unlike traditional bootloaders that depend on external graphical interfaces or existing boot management frameworks, SIOS Bootloader is being developed around its own internal architecture.

The project provides a custom graphical rendering pipeline, a declarative UI engine, firmware interaction abstractions, storage discovery, EFI executable loading, physical memory management, and architecture-specific Linux boot infrastructure.

The primary objective is to build a modular and extensible boot environment capable of supporting both EFI chainloading and native Linux kernel booting.

The entire core is written in Rust using a `no_std` environment with explicit memory management.

## Features

### UEFI Runtime

- Native UEFI application entry point.
- Firmware service initialization.
- UEFI protocol discovery and interaction.
- Graphics Output Protocol integration.
- UEFI keyboard input.
- Firmware console integration for diagnostics.
- Boot-time resource management.

### Storage Subsystem

A dedicated storage subsystem provides access to firmware-exposed storage devices.

Current capabilities:

- UEFI Block I/O discovery.
- Simple File System protocol discovery.
- Block device abstraction.
- Filesystem volume enumeration.
- File metadata inspection.
- File and directory access.
- Device Path parsing.
- GPT partition table discovery and parsing.
- GPT partition metadata extraction.
- Partition type identification.
- Storage error tracking and reporting.
- Volume-to-GPT partition association.
- Reading kernel and initrd files from discovered storage volumes.

### EFI Image Loader

SIOS Bootloader includes an EFI executable loading subsystem.

Current capabilities:

- EFI image loading through UEFI Boot Services.
- File Device Path construction.
- EFI image startup.
- Load options support.
- EFI chainloading.
- Structured loading errors with execution stages.

The chainloading subsystem supports launching external EFI applications without requiring a separate boot management framework.

### Boot Configuration and Management

The boot management subsystem provides structured boot entry representation and selection.

Current capabilities:

- Boot entry identifiers.
- Boot entry names and targets.
- EFI chainload targets.
- Linux native boot targets.
- Linux EFI Stub targets.
- Boot entry validation.
- Duplicate identifier detection.
- Default boot entry validation.
- Enabled and disabled boot entries.
- Configurable boot timeout.
- Boot entry selection.
- Circular navigation between entries.

Supported boot target types:

| Target | Description |
|---|---|
| `LinuxNative` | Native Linux kernel boot preparation |
| `LinuxEfiStub` | Linux kernel launched through its EFI Stub |
| `EfiChainload` | External EFI executable loading |

### Linux Kernel Image Parser

SIOS Bootloader contains an architecture-specific Linux kernel image parsing subsystem.

The implementation is located under:

`boot/x86_64/linux/`

Current capabilities:

- x86_64-specific Linux boot subsystem.
- Linux kernel image representation.
- Linux kernel header parsing.
- Linux `bzImage` identification.
- Linux `zImage` identification.
- Kernel payload format inspection.
- Kernel image metadata extraction.
- 64-bit kernel validation.
- Native x86_64 boot compatibility validation.
- Relocatable kernel metadata extraction.
- Preferred physical address extraction.
- Kernel alignment information.
- Initrd address limit extraction.
- Kernel initialization size extraction.
- Structured parsing errors.

Supported payload format identification:

- Gzip
- Bzip2
- LZMA
- XZ
- LZ4
- Zstandard
- ELF
- Unknown

The parser provides the foundation for the native Linux boot pipeline.

### Linux Boot Protocol

SIOS Bootloader includes an implementation of Linux Boot Protocol infrastructure for x86_64.

This subsystem provides the structures and interfaces required to construct Linux kernel boot parameters.

Current capabilities:

- Linux Boot Protocol structures.
- Linux `boot_params` representation.
- Linux boot header integration.
- Kernel command-line abstraction.
- Kernel command-line size validation.
- Physical address abstractions.
- Initrd address and size representation.
- Extended physical address fields.
- E820 memory entry representation.
- EFI boot information representation.
- Secure Boot information.
- ACPI RSDP address support.
- Screen information fields.
- Structured boot-related error handling.
- Boot parameter validation.
- E820 table serialization.
- E820 entry count validation.
- E820 ordering and overlap validation.

The `BootParamsBuilder` provides an interface for constructing and configuring the Linux boot parameter structure.

### Kernel Physical Placement

SIOS Bootloader includes a physical placement subsystem for preparing a parsed x86_64 Linux `bzImage` for loading into physical memory.

The implementation is located in:

`boot/x86_64/linux/kernel_placement.rs`

Current capabilities:

- Validation of the supplied setup header against the kernel image.
- Validation of Linux image type.
- Boot protocol version validation.
- 64-bit kernel support validation.
- Relocatable and non-relocatable kernel support.
- Preferred physical load address handling through `pref_address`.
- Kernel alignment handling through `kernel_alignment`.
- Minimum alignment handling through `min_alignment`.
- Fallback placement for relocatable kernels.
- Exact-address allocation for non-relocatable kernels.
- Kernel memory sizing through `init_size`.
- Protected kernel image sizing through `syssize`.
- Page-aligned physical allocation.
- Above-4-GiB placement when supported by the kernel header.
- Below-4-GiB address restrictions when above-4-GiB loading is unsupported.
- Kernel entry point calculation.
- Copying the protected kernel image into a destination buffer.
- Zero-filling the remaining allocated memory.
- Explicit allocation release.
- Structured placement and memory allocation errors.

The `KernelPlacement` result retains the allocation and exposes:

- Selected load address.
- Runtime start address.
- Preferred physical address.
- Kernel entry point.
- Required memory size.
- Kernel alignment.
- Page count.
- Total allocation size.

It also provides an image-copy operation and an explicit release operation.

### Initrd Loading and Physical Placement

SIOS Bootloader includes a dedicated initrd placement subsystem for x86_64 Linux kernels.

The implementation is located in:

`boot/x86_64/linux/initrd_placement.rs`

The subsystem handles physical memory allocation for Linux initrd images using the requirements specified in the Linux kernel setup header.

Current capabilities:

- Initrd image validation.
- Empty image rejection.
- Linux Boot Protocol version validation.
- `initrd_addr_max` handling.
- Address overflow protection.
- Page-aligned allocation.
- Allocation size calculation.
- Physical placement above 4 GiB when supported.
- Placement below the kernel's permitted address limit when required.
- Highest-address allocation strategy.
- Minimum physical address restriction.
- Physical allocation ownership.
- Initrd image copying.
- Zero-filling unused allocation space.
- Source image size validation.
- Destination buffer size validation.
- Explicit allocation release.
- Structured placement errors.

The placement algorithm prefers suitable memory above the 4-GiB boundary when the kernel supports it. Otherwise, it searches for a suitable allocation below the permitted initrd address limit.

`InitrdPlacement` exposes the selected physical address, original image size, page count, allocation size, and allocation boundaries.

It also provides an image-copy operation and an explicit release operation.

### Physical Memory Management

SIOS Bootloader includes an architecture-specific physical memory management subsystem for x86_64.

The subsystem is located under:

`boot/x86_64/memory/`

Current capabilities:

- Physical memory region representation.
- Physical memory range abstraction.
- Memory region classification.
- Physical page allocator.
- Free physical memory range tracking.
- Allocation record management.
- Contiguous physical page allocation.
- 4 KiB physical page management.
- Configurable allocation alignment.
- Minimum physical address constraints.
- Exclusive maximum physical address constraints.
- Lowest-address allocation strategy.
- Highest-address allocation strategy.
- Physical memory range reservation.
- Physical page deallocation.
- Adjacent free range merging.
- Allocation ownership validation.
- Structured memory management errors.
- Allocation statistics.
- Free memory tracking.
- Largest available contiguous range tracking.

The `PhysicalPageAllocator` operates on explicitly supplied memory regions and considers only regions classified as `Usable` available for allocation.

It maintains separate collections for free physical ranges and active allocations.

Allocation requests are configured through `AllocationRequest`, allowing the caller to specify:

- Page count.
- Alignment.
- Minimum physical address.
- Maximum physical address.
- Allocation strategy.

The allocator establishes the foundation for kernel and initrd physical memory placement.

### UEFI Memory Map Integration

SIOS Bootloader implements a dedicated UEFI memory map subsystem for capturing, validating, and interpreting firmware-provided physical memory descriptors.

The implementation is located in:

`boot/x86_64/uefi/memory_map.rs`

The subsystem provides an immutable memory map snapshot through `UefiMemoryMapSnapshot`.

Current capabilities:

- UEFI memory map descriptor capture.
- Memory descriptor enumeration.
- Physical address extraction.
- Page count validation.
- Descriptor alignment validation.
- Address overflow protection.
- Empty memory map rejection.
- Descriptor sorting by physical address.
- Overlapping descriptor detection.
- UEFI memory type identification.
- UEFI memory attribute extraction.
- Write-back memory attribute detection.
- Special-purpose memory attribute detection.
- Conversion into internal `MemoryRegion` representations.
- Physical allocator memory region generation.
- Structured memory map errors.

Supported UEFI memory classifications include:

- Reserved
- Loader Code
- Loader Data
- Boot Services Code
- Boot Services Data
- Runtime Services Code
- Runtime Services Data
- Conventional Memory
- Unusable Memory
- ACPI Reclaimable Memory
- ACPI NVS Memory
- MMIO
- MMIO Port Space
- PAL Code
- Persistent Memory
- Unaccepted Memory
- Unknown Memory Types

The allocator projection distinguishes usable conventional write-back memory from reserved, firmware, ACPI, persistent, unusable, and MMIO regions.

Conventional memory is considered usable by the physical allocator only when the write-back attribute is present and the special-purpose attribute is absent.

This subsystem provides the firmware memory information required by the physical memory manager and Linux boot preparation pipeline.

### UEFI Memory Map → E820

SIOS Bootloader implements conversion of the UEFI memory map into the E820 memory map format required by the Linux x86_64 boot protocol.

The implementation is located in:

`boot/x86_64/linux/e820.rs`

The subsystem provides `E820Map`, which constructs Linux-compatible E820 entries from a captured `UefiMemoryMapSnapshot`.

Current capabilities:

- UEFI memory region to E820 conversion.
- Linux E820 memory type mapping.
- RAM classification.
- Reserved memory classification.
- ACPI Reclaimable classification.
- ACPI NVS classification.
- Unusable memory classification.
- Persistent memory classification.
- Soft Reserved memory classification.
- Configurable Soft Reserved handling.
- `efi=nosoftreserve` command-line option support.
- E820 entry validation.
- Physical address overflow protection.
- E820 entry sorting.
- Overlapping region detection.
- Adjacent region merging when memory types match.
- Output capacity validation.
- Structured E820 conversion errors.

The conversion supports the following Linux E820 memory types:

| E820 Type | Value | Description |
|---|---:|---|
| `Ram` | 1 | System RAM |
| `Reserved` | 2 | Reserved physical memory |
| `AcpiReclaimable` | 3 | ACPI reclaimable memory |
| `AcpiNvs` | 4 | ACPI non-volatile memory |
| `Unusable` | 5 | Unusable memory |
| `PersistentMemory` | 7 | Persistent memory |
| `ReservedKernel` | 128 | Kernel-reserved memory type |
| `SoftReserved` | `0xEFFFFFFF` | Soft-reserved memory |

E820 normalization ensures that entries are sorted by physical base address and that adjacent regions of the same memory type are merged.

Overlapping regions and invalid address ranges are rejected.

Soft Reserved memory handling follows the Linux EFI command-line policy. When `efi=nosoftreserve` is present, special-purpose memory is no longer exposed as `SoftReserved` in the generated E820 map.

The resulting E820 entries are passed into the Linux boot parameter builder.

### Native Kernel Preparation

The runtime contains an experimental integration of the Linux kernel and initrd preparation pipeline.

The current preparation flow performs the following operations:

1. Reads a Linux kernel image from a discovered filesystem volume.
2. Reads configured initrd images.
3. Combines multiple initrd images when necessary.
4. Parses and validates the Linux kernel.
5. Validates the kernel command line.
6. Retrieves the current UEFI memory map.
7. Captures and validates UEFI memory descriptors.
8. Generates the Linux E820 memory map.
9. Converts UEFI memory descriptors into internal allocator regions.
10. Initializes the physical page allocator.
11. Calculates kernel physical placement.
12. Calculates initrd physical placement.
13. Constructs Linux boot parameters.
14. Integrates the generated E820 entries into `boot_params`.
15. Reserves the selected kernel and initrd physical memory.
16. Copies the kernel image into its destination.
17. Copies the initrd image into its destination.
18. Verifies prepared physical addresses and reports the staging result.

The runtime currently provides an experimental physical staging path.

**Important:** Kernel and initrd physical staging are implemented, but the current runtime releases its temporary UEFI page allocations after staging. The final Linux kernel handoff has not yet been implemented.

This subsystem is an intermediate development stage, not a completed native Linux boot implementation.

### Graphics Engine

The graphics subsystem is developed independently rather than relying on an external UI framework.

Components include:

- Framebuffer abstraction.
- Custom software renderer.
- Rectangle and primitive rendering.
- Line drawing.
- Circle rendering.
- Rounded rectangle rendering.
- Color management.
- RGBA support.
- Bitmap font rendering.
- Text measurement and drawing.
- Image representation.
- Compositing system.
- Layer management.
- Clipping support.
- Region-based rendering.

### Declarative UI Engine

SIOS Bootloader contains its own lightweight UI engine designed specifically for the boot environment.

The engine separates UI structure, layout calculation, styling, and rendering.

Current capabilities:

- Element tree management.
- Fixed-capacity UI tree.
- Parent-child relationships.
- Element identification.
- Element visibility and enabled state.
- Layout engine.
- Declarative styling API.
- Dimension abstractions.
- Layout direction support.
- Widget-based UI construction.
- Custom painting pipeline.
- Dirty-region rendering.
- Background and foreground styling.
- Border and border radius support.
- Font scaling.
- Element opacity control using an 8-bit value (`0–255`).

Built-in widgets:

- `Panel`
- `Label`
- `Button`
- `List`

### Keyboard Input

- UEFI keyboard input.
- Navigation events.
- Selection confirmation.
- Cancellation events.
- Keyboard-driven boot menu navigation.

---

## Architecture

The project is organized into independent subsystems to keep firmware interaction, graphics, UI logic, storage, and architecture-specific boot functionality separated.

### Source Structure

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
│       ├── mod.rs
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
│       │   └── region.rs
│       │
│       └── uefi/
│           ├── memory_map.rs
│           └── mod.rs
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
│   │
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

### Boot Architecture

The boot subsystem is divided into independent functional and architecture-specific modules.

**`boot/efi/`**

Responsible for EFI executable loading and chainloading through UEFI Boot Services.

**`boot/storage/`**

Responsible for storage discovery, block device access, filesystem volumes, GPT parsing, and Device Path handling.

**`boot/x86_64/`**

Contains functionality specific to the x86_64 architecture, including physical memory management, address-related abstractions, UEFI memory map processing, and Linux boot infrastructure.

**`boot/x86_64/linux/`**

Contains the Linux-specific boot implementation for x86_64.

The Linux subsystem includes separate modules for:

- Kernel image parsing.
- Linux kernel header handling.
- Linux Boot Protocol structures.
- Boot parameter representation.
- Kernel command-line handling.
- E820 memory map generation.
- Kernel physical placement.
- Initrd physical placement.
- Relocatable and fixed-address kernel allocation.
- Kernel and initrd image copying.
- Protocol-related error handling.

**`boot/x86_64/linux/e820.rs`**

Implements conversion and normalization of UEFI memory information into Linux-compatible E820 entries.

**`boot/x86_64/uefi/`**

Contains UEFI-specific x86_64 memory map functionality.

The subsystem is responsible for capturing firmware memory descriptors, validating physical memory ranges, interpreting UEFI memory types and attributes, and exposing memory regions to other boot subsystems.

**`boot/x86_64/uefi/memory_map.rs`**

Implements the UEFI memory map snapshot and allocator memory region projection.

**`boot/x86_64/linux/kernel_placement.rs`**

Implements physical placement for x86_64 Linux `bzImage` kernels.

The placement subsystem validates kernel metadata, determines the required memory size, and obtains a suitable physical allocation from `PhysicalPageAllocator`.

Relocatable kernels may be placed at or above their preferred address while respecting the alignment constraints in the setup header.

Non-relocatable kernels must be allocated at their exact preferred address.

**`boot/x86_64/linux/initrd_placement.rs`**

Implements physical memory placement for Linux initrd images.

The placement subsystem validates the kernel's initrd requirements, calculates the required allocation, and searches for a suitable physical memory range.

It supports above-4-GiB placement when allowed by the kernel header and applies the appropriate address limit when such placement is unavailable.

**`boot/x86_64/memory/`**

Contains architecture-specific physical memory management functionality.

The memory subsystem is divided into the following modules:

- `allocator.rs` — Physical page allocation, deallocation, reservation, and free range management.
- `region.rs` — Physical memory region and range representations, including memory region classification.
- `error.rs` — Structured errors for physical memory operations.
- `mod.rs` — Memory subsystem module organization and public interfaces.

The subsystem exposes the following primary types:

| Type | Responsibility |
|---|---|
| `PhysicalPageAllocator` | Manages physical page allocation and deallocation. |
| `AllocationRequest` | Defines allocation requirements and constraints. |
| `AllocationStrategy` | Controls lowest-address or highest-address allocation. |
| `PageAllocation` | Represents an allocated physical memory region. |
| `MemoryRegion` | Represents a physical memory region with a specific type. |
| `MemoryRegionKind` | Classifies physical memory regions. |
| `PhysicalRange` | Represents a physical memory address range. |
| `MemoryError` | Provides structured memory management errors. |

The UEFI memory map subsystem exposes:

| Type | Responsibility |
|---|---|
| `UefiMemoryMapSnapshot` | Stores a validated snapshot of UEFI memory descriptors. |
| `UefiMemoryRegion` | Represents a physical region obtained from a UEFI descriptor. |
| `UefiMemoryType` | Identifies the firmware memory type. |
| `UefiMemoryMapError` | Provides structured memory map processing errors. |

The Linux E820 subsystem exposes:

| Type | Responsibility |
|---|---|
| `E820Map` | Builds and normalizes Linux E820 memory entries. |
| `E820MapError` | Provides structured E820 conversion errors. |
| `E820Entry` | Represents a Linux E820 memory region. |
| `E820MemoryType` | Identifies the Linux E820 memory classification. |

The Linux kernel placement subsystem exposes:

| Type | Responsibility |
|---|---|
| `KernelPlacement` | Represents a kernel's selected physical memory placement and owns its allocation. |
| `KernelPlacementError` | Provides structured errors for kernel placement and image-copy operations. |
| `InitrdPlacement` | Represents an initrd's selected physical memory placement and owns its allocation. |
| `InitrdPlacementError` | Provides structured errors for initrd placement and image-copy operations. |

The physical page allocator supports:

- Allocation of contiguous physical pages.
- Configurable power-of-two alignment.
- Minimum physical address constraints.
- Exclusive maximum physical address constraints.
- Lowest-address and highest-address allocation strategies.
- Reservation of physical address ranges.
- Deallocation of previously allocated pages.
- Automatic merging of adjacent free ranges.
- Allocation statistics and free range tracking.

The default physical page size is 4096 bytes (4 KiB).

Both kernel and initrd placement use this allocator to reserve page-aligned physical memory ranges.

This separation allows architecture-specific memory management to evolve independently from the general boot infrastructure.

---

## Design Philosophy

### 1. Independent Components

Each subsystem has its own responsibilities and public interfaces.

The graphics renderer does not depend on the UI tree, the UI tree does not directly interact with UEFI protocols, and boot management does not need to know how individual widgets are rendered.

Architecture-specific boot implementations are isolated from the general boot infrastructure.

### 2. No Standard Library

The bootloader operates in a `no_std` environment.

This means the project cannot rely on the usual operating system facilities and must explicitly manage firmware-facing operations and runtime requirements.

The project uses Rust's `core` and `alloc` facilities where appropriate.

### 3. Minimal Dependencies

The project uses Rust and the UEFI ecosystem while implementing its own higher-level infrastructure.

External dependencies are intentionally kept limited.

### 4. Rendering Efficiency

The rendering pipeline supports region-based painting, allowing individual UI elements to be updated without repainting the entire framebuffer.

This is particularly important in firmware environments where rendering performance and unnecessary framebuffer operations matter.

### 5. Architecture Isolation

Architecture-specific implementations are kept separate from general boot infrastructure.

This allows platform-dependent functionality, such as Linux kernel loading and physical memory management, to be implemented without coupling it to unrelated boot subsystems.

### 6. Explicit Physical Memory Management

Physical memory allocation is implemented as an independent subsystem rather than relying on implicit allocation behavior.

The physical page allocator tracks available memory ranges and active allocations explicitly.

Allocation requests provide control over alignment, address boundaries, and allocation strategies.

UEFI memory descriptors are validated and translated into internal memory regions before being supplied to the allocator.

Linux E820 entries are generated independently from the UEFI snapshot and passed into Linux boot parameter construction.

This design provides a foundation for deterministic physical memory placement and firmware-to-kernel memory handoff preparation.

---

## Technology Stack

| Component | Technology |
|---|---|
| Programming language | Rust |
| Rust edition | 2024 |
| Firmware interface | UEFI |
| UEFI crate | `uefi` 0.35 |
| Runtime | `no_std` |
| Memory allocation | Rust `alloc` + custom physical page allocator |
| Graphics | Custom software renderer |
| UI | Custom declarative UI engine |
| Storage | UEFI protocols |
| Partition scheme | GPT |
| Input | UEFI keyboard |
| Physical memory management | Custom physical page allocator |
| Firmware memory map | UEFI Memory Map |
| Linux memory map | E820 |
| Physical page size | 4 KiB |
| Target architecture | x86_64 |
| Linux support | Kernel parsing, Boot Protocol infrastructure, E820 conversion, kernel and initrd placement |

---

## Development Status

SIOS Bootloader is under active development.

The following table distinguishes implemented functionality from experimental integration and planned work.

| Component | Status |
|---|---|
| UEFI application entry point | Implemented |
| UEFI runtime initialization | Implemented |
| UEFI protocol discovery | Implemented |
| Graphics Output Protocol integration | Implemented |
| Storage discovery | Implemented |
| Block I/O abstraction | Implemented |
| Filesystem volume discovery | Implemented |
| File metadata and file access | Implemented |
| GPT parsing | Implemented |
| Device Path parsing | Implemented |
| EFI image loading | Implemented |
| EFI chainloading | Implemented |
| Boot configuration | Implemented |
| Boot entry management | Implemented |
| Linux kernel image parser (x86_64) | Implemented |
| Linux kernel header parsing | Implemented |
| Linux Boot Protocol infrastructure | Implemented |
| Linux `boot_params` structures | Implemented |
| Kernel command-line validation | Implemented |
| x86_64 address abstractions | Implemented |
| Physical memory region representation | Implemented |
| Physical memory range abstraction | Implemented |
| Physical page allocator | Implemented |
| Configurable physical page allocation | Implemented |
| Physical memory range reservation | Implemented |
| Physical page deallocation | Implemented |
| Kernel physical memory placement | Implemented |
| Initrd physical memory placement | Implemented |
| Initrd image copying | Implemented |
| Kernel and initrd boot parameter integration | Implemented |
| UEFI memory map snapshot | Implemented |
| UEFI memory descriptor validation | Implemented |
| UEFI memory type classification | Implemented |
| UEFI memory map allocator projection | Implemented |
| UEFI Memory Map → E820 conversion | Implemented |
| E820 memory type mapping | Implemented |
| E820 sorting and normalization | Implemented |
| E820 adjacent region merging | Implemented |
| E820 overlap validation | Implemented |
| Soft Reserved memory handling | Implemented |
| E820 integration into Linux `boot_params` | Implemented |
| Custom framebuffer renderer | Implemented |
| Graphics and text rendering | Implemented |
| Graphics compositor | Implemented |
| Declarative UI tree | Implemented |
| Layout engine | Implemented |
| Styling system | Implemented |
| Widget system | Implemented |
| Keyboard navigation | Implemented |
| Dirty-region rendering | Implemented |
| Temporary kernel and initrd physical staging | Experimental |
| Persistent physical kernel and initrd allocations | Planned |
| Physical command-line placement | Planned |
| Final boot parameter physical placement | Planned |
| PML4 / PML5 page table construction | Planned |
| UEFI `ExitBootServices` integration | Planned |
| Native Linux kernel handoff | Planned |
| Persistent boot configuration | Planned |
| Boot entry autodetection | Planned |
| Advanced boot options | Planned |
| Recovery environment | Planned |

*Implementation status refers to the current development snapshot and does not imply production readiness.*

---

## Roadmap

The long-term goal is to turn SIOS Bootloader into a complete native boot environment.

### Phase 1 - Firmware Infrastructure

- [x] UEFI runtime initialization
- [x] Storage device discovery
- [x] Filesystem discovery
- [x] GPT partition parsing
- [x] Device Path handling
- [x] EFI executable loading
- [x] EFI chainloading

### Phase 2 - Graphics and UI

- [x] Framebuffer abstraction
- [x] Custom renderer
- [x] Bitmap font rendering
- [x] Text rendering
- [x] Graphics compositor
- [x] UI element tree
- [x] Layout engine
- [x] Styling system
- [x] Widget system
- [x] Keyboard navigation
- [x] Partial framebuffer updates

### Phase 3 - Native Linux Boot (x86_64)

- [x] Linux kernel image parsing
- [x] Linux kernel header parsing
- [x] Linux Boot Protocol infrastructure
- [x] Linux `boot_params` structures
- [x] Kernel command-line validation
- [x] x86_64 address abstractions
- [x] Physical memory region representation
- [x] Physical page allocator
- [x] Physical memory range reservation
- [x] Physical page deallocation
- [x] Kernel physical memory placement
- [x] Initrd physical memory placement
- [x] Initrd image copying
- [x] Kernel and initrd boot parameter integration
- [x] UEFI memory map retrieval
- [x] UEFI memory descriptor validation
- [x] UEFI memory type classification
- [x] UEFI memory map allocator projection
- [x] UEFI Memory Map → E820 conversion
- [x] E820 memory type mapping
- [x] E820 sorting and normalization
- [x] E820 adjacent region merging
- [x] Soft Reserved memory handling
- [x] E820 integration into Linux `boot_params`
- [x] Temporary kernel and initrd physical staging
- [ ] Persistent kernel and initrd physical allocations
- [ ] Command-line physical memory placement
- [ ] Final boot parameter placement
- [ ] PML4 / PML5 page table construction
- [ ] UEFI `ExitBootServices` integration
- [ ] Native Linux kernel handoff

### Phase 4 - Advanced Boot Environment

- [ ] Persistent boot configuration
- [ ] Boot entry autodetection
- [ ] Advanced boot options
- [ ] Recovery environment
- [ ] Improved diagnostics
- [ ] Extended hardware support

---

## Building

The project uses Cargo.

A compatible Rust toolchain and the appropriate UEFI target are required.

Update Rust:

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

The resulting EFI executable can be found under the corresponding Cargo target directory.

**Note:** The exact build configuration, target features, and firmware setup depend on the project's current Cargo configuration.

## Testing

The bootloader includes unit tests for its individual subsystems and integration logic.

Run library tests:

```bash
cargo test --lib
```

The bootloader is intended to be tested in a UEFI environment.

Recommended testing environments:

- QEMU with OVMF firmware.
- UEFI-capable virtual machines.
- Physical x86_64 hardware with UEFI firmware.

Always test experimental bootloader changes in a virtual machine before using them on physical hardware.

---

## Part of the SIOS Ecosystem

SIOS Bootloader is developed as part of **SIOS**, an independent operating system project.

The broader SIOS ecosystem aims to provide a custom Linux-based operating system with independently developed system components and desktop infrastructure.

SIOS Bootloader is intended to become the foundation of its boot infrastructure.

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