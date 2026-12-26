<p align="center">
    <img
        src="https://sios-corporation.github.io/sios-bootloader/assets/bootloader-logo.png"
        width="300"
        alt="SIOS Bootloader"
    >
</p>

<h1 align="center">SIOS Bootloader</h1>

<p align="center">
    <strong>Independent Open-Source UEFI Bootloader</strong>
</p>

<p align="center">
    Native Linux Boot • EFI Chainloading • Graphical and Text Interfaces
</p>

<p align="center">
    <img src="https://img.shields.io/github/v/release/sios-corporation/sios-bootloader?style=for-the-badge&color=a78bfa" alt="Latest Release">
    <img src="https://img.shields.io/badge/Rust-2024-e78a4e?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/Architecture-x86__64-8973de?style=for-the-badge" alt="Architecture">
    <img src="https://img.shields.io/badge/Firmware-UEFI-7089cf?style=for-the-badge" alt="Firmware">
    <img src="https://img.shields.io/badge/License-GPL--3.0-8056cf?style=for-the-badge" alt="License">
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Environment-no__std-a78bfa?style=flat-square" alt="no_std">
    <img src="https://img.shields.io/badge/GOP-Supported-83ddb1?style=flat-square" alt="GOP">
    <img src="https://img.shields.io/badge/UGA-Supported-83ddb1?style=flat-square" alt="UGA">
    <img src="https://img.shields.io/badge/TUI-Supported-83ddb1?style=flat-square" alt="TUI">
    <img src="https://img.shields.io/github/downloads/sios-corporation/sios-bootloader/total?style=flat-square&color=8973de" alt="Downloads">
</p>

<p align="center">
    <a href="https://sios-corporation.github.io/sios-bootloader/">
        <strong>Website</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://sios-corporation.github.io/sios-bootloader/docs/">
        <strong>Documentation</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://sios-corporation.github.io/sios-bootloader/docs/installation.html">
        <strong>Installation</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://sios-corporation.github.io/sios-bootloader/docs/configuration.html">
        <strong>Configuration</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://sios-corporation.github.io/sios-bootloader/docs/architecture.html">
        <strong>Architecture</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://github.com/sios-corporation/sios-bootloader/releases">
        <strong>Releases</strong>
    </a>
</p>

<p align="center">
    <a href="https://github.com/sios-corporation/sios-bootloader/releases/latest">
        <img
            src="https://img.shields.io/badge/Download-Latest_Release-8957e5?style=for-the-badge&logo=github&logoColor=white"
            alt="Download Latest Release"
        >
    </a>
</p>

---

## Overview

**SIOS Bootloader** is an independent, open-source x86_64 UEFI
bootloader developed by SIOS Corporation.

Written in Rust and architecture-specific assembly, SIOS implements
native Linux kernel loading, EFI application chainloading,
physical memory management, storage discovery and a configurable
boot environment.

SIOS can transfer execution directly to a compatible Linux kernel
through the x86 Linux boot protocol.

The bootloader operates in a `no_std` environment and provides
its own graphics infrastructure, UI components, boot management
and architecture-specific execution routines.

## What's New in v2.2.0

### Graphics Compatibility & Text Mode Support

Version 2.2.0 expands display compatibility through automatic
selection of available UEFI graphics protocols and a text-mode
fallback interface.

- UEFI Universal Graphics Adapter support.
- Dedicated GOP and UGA graphics backends.
- Automatic graphics protocol selection.
- UEFI text console fallback.
- Centered text-mode boot menu.
- Shared boot selection and countdown logic.
- Improved display diagnostics through serial output.
- Graphics subsystem restructuring.

Display selection is performed automatically during runtime.

## Screenshots

### Boot Menu

<p align="center">
    <img
        src="assets/boot-menu.png"
        width="900"
        alt="SIOS Bootloader Graphical Boot Menu"
    >
</p>

### TUI Boot Menu

<p align="center">
    <img
        src="assets/tui-boot-menu.png"
        width="640"
        alt="SIOS Bootloader Text Mode Boot Menu"
    >
</p>

### Native Linux Boot

<p align="center">
    <img
        src="assets/boot-test.png"
        width="900"
        alt="SIOS Bootloader Native Linux Kernel Handoff"
    >
</p>

## Features

### Boot Management

- Native Linux kernel loading.
- Linux EFI stub execution.
- EFI application chainloading.
- Multiple configurable boot entries.
- Default boot entry selection.
- Automatic boot countdown.
- Configurable kernel command line.
- Multiple initrd image support.

### Firmware and Storage

- x86_64 UEFI execution.
- UEFI filesystem access.
- Block device discovery.
- GPT partition discovery.
- Storage volume selection.
- EFI System Table preservation.
- ACPI RSDP discovery.
- UEFI memory map handling.

### Memory Management

- Physical page allocation.
- Linux kernel placement.
- Initrd placement.
- Four-level paging.
- Five-level paging support.
- E820 memory map generation.
- Transition page table construction.
- Native kernel execution handoff.

### Graphics and User Interface

- Graphics Output Protocol (GOP).
- Universal Graphics Adapter (UGA).
- UEFI text-mode interface (TUI).
- Automatic display fallback.
- Framebuffer rendering.
- Software graphics composition.
- Custom UI widgets.
- Keyboard navigation.

## Display Architecture

SIOS automatically attempts available display backends
in the following order.

```mermaid
flowchart TD
    A["UEFI Initialization"] --> B["GOP"]
    B -->|Available and functional| C["Graphical Boot Menu"]
    B -->|Unavailable or failed| D["UGA"]
    D -->|Available and functional| C
    D -->|Unavailable or failed| E["UEFI Text Console"]
    E -->|Functional| F["TUI Boot Menu"]
    E -->|Unavailable| G["Display Error"]
    C --> H["Boot Manager"]
    F --> H
```

| Backend | Interface | Purpose |
|---|---|---|
| GOP | Graphical | Primary UEFI graphics output |
| UGA | Graphical | Alternative firmware graphics output |
| TUI | Text | Firmware text console fallback |

The graphical and text interfaces share boot selection,
keyboard input and automatic boot behavior.

The text interface requires a functional UEFI text console.

## Supported Boot Targets

| Target | Configuration type | Required field |
|---|---|---|
| Native Linux | `linux` | `kernel` |
| Linux EFI Stub | `stub` | `image` |
| EFI Chainloading | `efi` | `image` |

## System Requirements

| Component | Requirement |
|---|---|
| Architecture | x86_64 |
| Firmware | 64-bit UEFI |
| Display | GOP, UGA or functional UEFI text console |
| Storage | UEFI-accessible filesystem |
| Native Linux | Compatible x86 Linux boot protocol |
| EFI Applications | Compatible x86_64 EFI executable |

Legacy BIOS execution is currently unsupported.

Official unsigned binaries require firmware settings that
permit their execution.

## Installation

Download the latest release from
[GitHub Releases](https://github.com/sios-corporation/sios-bootloader/releases/latest).

| File | Purpose |
|---|---|
| `BOOTX64.EFI` | Bootloader executable |
| `config.sios` | Example boot configuration |
| `SHA256SUMS` | File integrity checksums |

Verify the downloaded files before installation.

```bash
sha256sum -c SHA256SUMS
```

### EFI System Partition Layout

```text
EFI/
└── SIOS/
    ├── BOOTX64.EFI
    └── cfg/
        └── config.sios
```

For a fresh installation with the EFI system partition
mounted at `/boot`:

```bash
sudo mkdir -p /boot/EFI/SIOS/cfg

sudo cp -n BOOTX64.EFI /boot/EFI/SIOS/

sudo cp -n config.sios /boot/EFI/SIOS/cfg/

sync
```

Update the example configuration to match your local system
before attempting to boot.

Keep a working alternative boot entry and back up your
existing EFI files.

See the
[Installation Guide](https://sios-corporation.github.io/sios-bootloader/docs/installation.html)
for firmware entry registration and upgrade instructions.

## Configuration

SIOS Bootloader reads its configuration from:

```text
/EFI/SIOS/cfg/config.sios
```

### Example

```text
boot {
    default: 1

    timeout {
        id: "boot-timeout"
        duration: 15s
        text: "Boot in {timeout}s"
    }

    entry {
        id: 1
        type: linux
        text: "Arch Linux"
        button: "arch-linux"

        volume: "self"

        kernel: "/vmlinuz-linux"
        initrd: "/initramfs-linux.img"

        root-uuid: "01234567-89ab-4cde-8123-456789abcdef"

        args: "rw loglevel=3 quiet"
    }

    entry {
        id: 2
        type: efi
        text: "Windows Boot Manager"
        button: "windows"

        volume: "auto"

        image: "/EFI/Microsoft/Boot/bootmgfw.efi"
    }
}
```

Replace the example root filesystem UUID, kernel paths
and volume selectors with values appropriate for your system.

The `root-uuid` field accepts the UUID value without
the `UUID=` prefix.

See the
[Configuration Reference](https://sios-corporation.github.io/sios-bootloader/docs/configuration.html)
for available options.

## Keyboard Controls

| Key | Action |
|---|---|
| `↑` | Select previous entry |
| `↓` | Select next entry |
| `Enter` | Boot selected entry |

## Native Linux Boot Pipeline

```mermaid
flowchart TD
    A["UEFI Firmware"] --> B["Runtime Initialization"]
    B --> C["Storage Discovery"]
    C --> D["Configuration Parsing"]
    D --> E["Boot Manager"]
    E --> F["Kernel and Initrd Loading"]
    F --> G["Physical Memory Placement"]
    G --> H["Boot Parameters"]
    H --> I["Transition Page Tables"]
    I --> J["Final Memory Map"]
    J --> K["ExitBootServices"]
    K --> L["Native Linux Handoff"]
    L --> M["Linux Kernel"]
```

## Project Architecture

| Directory | Responsibility |
|---|---|
| `src/boot/` | Boot management and execution |
| `src/boot/config/` | Configuration parsing |
| `src/boot/efi/` | EFI application execution |
| `src/boot/storage/` | Storage and partition discovery |
| `src/boot/x86_64/` | Architecture-specific infrastructure |
| `src/boot/x86_64/asm/` | Assembly routines |
| `src/boot/x86_64/linux/` | Linux boot protocol |
| `src/boot/x86_64/memory/` | Physical memory and paging |
| `src/boot/x86_64/uefi/` | UEFI memory and firmware integration |
| `src/firmware/` | Firmware protocol access |
| `src/graphics/` | Graphics and display backends |
| `src/input/` | Input processing |
| `src/runtime/` | Runtime orchestration and text interface |
| `src/runtime/native/` | Native kernel preparation |
| `src/ui/` | Graphical interface and widgets |

## Building from Source

### Requirements

- Rust with Rust 2024 edition support.
- Cargo.
- Rustup.
- x86_64 UEFI compilation target.

### Clone

```bash
git clone https://github.com/sios-corporation/sios-bootloader.git

cd sios-bootloader
```

### Build

```bash
rustup target add x86_64-unknown-uefi

cargo build --locked --release \
    --target x86_64-unknown-uefi \
    --bin sios-bootloader
```

### Output

```text
target/x86_64-unknown-uefi/release/sios-bootloader.efi
```

### Run Tests

```bash
cargo test --locked --lib
```

## Documentation

- [Introduction](docs/introduction.md)
- [Installation](docs/installation.md)
- [Configuration](docs/configuration.md)
- [Architecture](docs/architecture.md)

## Contributing

Contributions, bug reports and hardware compatibility reports
are welcome.

When reporting a boot issue, include:

- SIOS Bootloader version.
- Motherboard or device model.
- Firmware version.
- CPU and GPU.
- Boot target.
- Display backend, if known.
- Relevant serial logs.
- Steps required to reproduce the issue.

Remove sensitive information from diagnostic logs
before publishing them.

## Maintainer

Developed and maintained by
[n3rz4s](https://github.com/n3rz4s).

An open-source project by
[SIOS Corporation](https://sios-corporation.github.io/).

## License

SIOS Bootloader is distributed under the
[GNU General Public License v3.0](LICENSE).