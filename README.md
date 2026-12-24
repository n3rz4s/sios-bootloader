<p align="center">
    <img
        src="assets/bootloader-logo.png"
        width="320"
        alt="SIOS Bootloader"
    >
</p>

<h1 align="center">SIOS Bootloader v2.1.0</h1>

<p align="center">
    <strong>Critical EFI Handoff Fix</strong>
</p>

<p align="center">
    An independent, open-source x86_64 UEFI bootloader written in Rust.
</p>

<p align="center">
    Native Linux Kernel Handoff • EFI Chainloading • Declarative Boot Configuration
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Version-2.1.0-a78bfa?style=for-the-badge" alt="Version">
    <img src="https://img.shields.io/badge/Release-Stable-83ddb1?style=for-the-badge" alt="Release">
    <img src="https://img.shields.io/badge/Rust-2024-e78a4e?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/Architecture-x86__64-8973de?style=for-the-badge" alt="Architecture">
    <img src="https://img.shields.io/badge/Firmware-UEFI-7089cf?style=for-the-badge" alt="Firmware">
    <img src="https://img.shields.io/badge/License-GPL--3.0-8056cf?style=for-the-badge" alt="License">
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Physical_Hardware-Tested-83ddb1?style=flat-square" alt="Physical Hardware">
    <img src="https://img.shields.io/badge/QEMU-OVMF-83ddb1?style=flat-square" alt="QEMU">
    <img src="https://img.shields.io/badge/Environment-no__std-a78bfa?style=flat-square" alt="no_std">
    <img src="https://img.shields.io/badge/Native_Linux_Boot-Supported-83ddb1?style=flat-square" alt="Native Linux Boot">
    <img src="https://img.shields.io/badge/EFI_Chainloading-Supported-83ddb1?style=flat-square" alt="EFI Chainloading">
</p>

<p align="center">
    <a href="https://n3rz4s.github.io/sios-bootloader/">
        <strong>Website</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://n3rz4s.github.io/sios-bootloader/docs/">
        <strong>Documentation</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://n3rz4s.github.io/sios-bootloader/docs/installation.html">
        <strong>Installation</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://n3rz4s.github.io/sios-bootloader/docs/configuration.html">
        <strong>Configuration</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://n3rz4s.github.io/sios-bootloader/docs/architecture.html">
        <strong>Architecture</strong>
    </a>
    &nbsp;•&nbsp;
    <a href="https://github.com/n3rz4s/sios-bootloader/releases">
        <strong>Releases</strong>
    </a>
</p>

<p align="center">
    <a href="https://github.com/n3rz4s/sios-bootloader/releases/tag/v2.1.0">
        <img src="https://img.shields.io/badge/Download-SIOS_Bootloader_v2.1.0-8957e5?style=for-the-badge&logo=github&logoColor=white" alt="Download SIOS Bootloader">
    </a>
</p>

---

## Overview

**SIOS Bootloader** is an independent, open-source UEFI bootloader
developed by SIOS Corporation for modern x86_64 systems.

Written in Rust with architecture-specific assembly routines,
SIOS Bootloader implements its own graphical boot environment,
physical memory management, storage abstraction, boot configuration
system and native Linux kernel loading infrastructure.

SIOS Bootloader can transfer execution directly to the Linux kernel
without relying on intermediate bootloaders such as GRUB or systemd-boot.

The project operates in a `no_std` environment and implements
the low-level infrastructure required to transition from UEFI
firmware services to native operating system execution.

Its modular architecture separates firmware interaction, boot management,
configuration parsing, graphical rendering, memory management and
architecture-specific execution.

## v2.1.0 — Critical EFI handoff fix

**Users of native Linux entries should upgrade to v2.1.0.** Keep your
existing `config.sios` and a working fallback boot entry. Verify the
release files, back up the installed executable and replace only
`BOOTX64.EFI`.

### Missing EFI variables in v2.0.0

SIOS passed an E820 memory map but left `boot_params.efi_info` empty.
Linux could reach the desktop without exposing `/sys/firmware/efi`.
In that state, `efibootmgr` could not read or change boot entries.
The entries remained in firmware.

### Early reset in an intermediate development build

After SIOS started passing EFI pointers, the Linux decompressor could
read the EFI System Table during AMD SEV detection while still using
the SIOS page tables. The required page was missing. In QEMU a page
fault escalated to a double fault and then a triple fault. Automatic
boot could repeat the reset before Linux displayed an error.

### How v2.1.0 fixes both issues

SIOS passes the `EL64` signature, EFI System Table address and final
EFI memory map. Its transition page tables now identity-map both the
system table and the configuration table array. These changes apply
to the native Linux path (`type: linux`).

After booting through SIOS, run `cat /sys/firmware/efi/fw_platform_size`
and `sudo efibootmgr -v`. On x86_64 UEFI with EFI variables enabled,
expect `64` and the firmware boot entries.

[Release notes](RELEASE-v2.1.0.md) · [Upgrade guide](https://n3rz4s.github.io/sios-bootloader/docs/installation.html#upgrade)

## Quick Access

| Resource | Link |
|---|---|
| Official website | [SIOS Bootloader](https://n3rz4s.github.io/sios-bootloader/) |
| Stable release | [v2.1.0](https://github.com/n3rz4s/sios-bootloader/releases/tag/v2.1.0) |
| Download EFI executable | [BOOTX64.EFI](https://github.com/n3rz4s/sios-bootloader/releases/download/v2.1.0/BOOTX64.EFI) |
| Example configuration | [config.sios](https://github.com/n3rz4s/sios-bootloader/releases/download/v2.1.0/config.sios) |
| Documentation | [Getting started](https://n3rz4s.github.io/sios-bootloader/docs/) |
| Installation | [Installation guide](https://n3rz4s.github.io/sios-bootloader/docs/installation.html) |
| Configuration | [Configuration reference](https://n3rz4s.github.io/sios-bootloader/docs/configuration.html) |
| Architecture | [Technical documentation](https://n3rz4s.github.io/sios-bootloader/docs/architecture.html) |
| Release history | [All releases](https://github.com/n3rz4s/sios-bootloader/releases) |
| Bug reports | [GitHub Issues](https://github.com/n3rz4s/sios-bootloader/issues) |
| License | [GNU GPL v3.0](LICENSE) |

---

## Table of Contents

- [Hardware Validation](#hardware-validation)
- [Screenshots](#screenshots)
- [Features](#features)
- [System Requirements](#system-requirements)
- [Installation](#installation)
- [Boot Configuration](#boot-configuration)
- [Boot Targets](#boot-targets)
- [Storage Selectors](#storage-selectors)
- [Root Filesystem UUID](#root-filesystem-uuid)
- [Automatic Boot](#automatic-boot)
- [Keyboard Controls](#keyboard-controls)
- [Linux Boot Protocol Compatibility](#linux-boot-protocol-compatibility)
- [Boot Pipeline](#boot-pipeline)
- [Memory Management](#memory-management)
- [Graphics and UI](#graphics-and-ui)
- [Project Architecture](#project-architecture)
- [Building from Source](#building-from-source)
- [Testing](#testing)
- [Release Optimizations](#release-optimizations)
- [Development Roadmap](#development-roadmap)
- [Contributing](#contributing)
- [License](#license)

---

## Hardware Validation

**SIOS Bootloader has successfully booted Linux on physical x86_64 UEFI hardware.**

Native Linux kernel handoff has been validated through a successful
CachyOS startup reaching the SDDM graphical login environment.

The bootloader has also been tested in virtualized environments
using QEMU and OVMF firmware.

These tests cover the transition from firmware initialization
through kernel preparation, memory management, UEFI boot services
termination and native Linux execution.

| Environment | Status |
|---|---|
| Physical x86_64 UEFI hardware | Tested |
| QEMU / OVMF | Tested |
| Native Linux kernel handoff | Tested |
| CachyOS | Successfully booted |
| Linux kernel initialization | Successful |
| Graphical login environment | Reached |
| Graphical boot interface | Tested |
| Declarative boot configuration | Tested |
| Automatic boot countdown | Tested |

SIOS Bootloader is designed to support x86_64 UEFI machines
across hardware vendors without requiring machine-specific
bootloader builds.

> [!IMPORTANT]
> Actual compatibility depends on firmware implementations,
> available graphics and storage protocols, CPU capabilities
> and the requirements of the selected operating system.
>
> Physical hardware testing was performed with Secure Boot disabled.

---

## Screenshots

### Graphical Boot Environment

The graphical boot manager provides a unified interface for selecting
Linux kernels, EFI applications and other configured boot targets.

<p align="center">
    <img
        src="assets/boot-menu.png"
        width="1000"
        alt="SIOS Bootloader graphical boot environment"
    >
</p>

### Native Linux Kernel Handoff

Successful termination of UEFI boot services, architecture-specific
CPU transition and early Linux kernel initialization.

<p align="center">
    <img
        src="assets/boot-test.png"
        width="1000"
        alt="SIOS Bootloader native Linux kernel handoff"
    >
</p>

---

## Features

### Boot Management

- Graphical operating system selection.
- Multiple independent boot entries.
- Configurable default entry.
- Keyboard-driven navigation.
- Automatic boot countdown.
- Real-time countdown updates.
- Custom countdown text templates.
- Independent UI binding identifiers.
- Declarative boot configuration.
- Structured boot target dispatch.
- Runtime error reporting.

### Native Linux Boot

- Linux bzImage parsing.
- Linux setup header validation.
- Native x86_64 kernel execution.
- Linux boot protocol capability evaluation.
- Kernel command-line construction.
- Root filesystem UUID support.
- Multiple initrd images.
- Kernel relocation handling.
- Physical kernel placement.
- Initrd placement.
- Linux boot parameter preparation.
- Boot resource validation.
- Architecture-specific kernel handoff.

### EFI Support

- EFI application chainloading.
- Linux EFI stub execution.
- EFI load options.
- UEFI filesystem access.
- UEFI Graphics Output Protocol integration.
- Firmware memory map processing.
- ExitBootServices handling.

### Storage

- Firmware filesystem discovery.
- Bootloader volume selection.
- Automatic volume discovery.
- GPT partition UUID selection.
- Independent boot volume and root filesystem selection.
- Configurable kernel and initrd paths.
- Boot file resolution.
- Storage selector validation.

### Memory Management

- Physical page allocation.
- Physical memory range tracking.
- Reserved memory region handling.
- Kernel alignment validation.
- Kernel placement constraints.
- Initrd placement constraints.
- UEFI memory map conversion to E820.
- Extended E820 entry handling.
- Four-level paging.
- Five-level paging infrastructure.
- Native handoff memory validation.

### Graphics and User Interface

- Custom framebuffer renderer.
- Graphics Output Protocol integration.
- Declarative UI tree.
- Layout engine.
- Panels, labels and buttons.
- Keyboard-driven interaction.
- Region-based rendering.
- Dynamic selection updates.
- Runtime countdown rendering.

### Runtime Architecture

- Modular runtime initialization.
- Dedicated configuration loading.
- Dedicated event processing.
- Independent boot target dispatch.
- Native boot request preparation.
- Physical memory preparation.
- Paging preparation.
- Boot resource validation.
- Architecture-specific handoff.
- Structured runtime errors.

---

## System Requirements

| Component | Requirement |
|---|---|
| CPU architecture | x86_64 |
| Firmware | 64-bit UEFI |
| Graphics | Supported UEFI GOP framebuffer |
| Storage | Firmware-readable filesystem |
| Native Linux protocol | 2.12 or newer with required capabilities |
| Linux target | Compatible x86_64 Linux kernel |
| EFI target | Compatible x86_64 EFI executable |
| Configuration | Valid `config.sios` file |

Legacy BIOS and 32-bit UEFI firmware are outside the current
target platform.

> [!NOTE]
> Unsigned EFI executables require a firmware trust policy
> that permits their execution. Secure Boot environments
> require an appropriately signed and trusted executable.

---

## Installation

The following installation example assumes that the EFI system
partition is mounted at `/boot`.

If your EFI system partition is mounted at `/efi` or `/boot/efi`,
adjust the installation paths accordingly.

> [!WARNING]
> Back up your EFI system partition and keep a working boot
> manager available until SIOS Bootloader has been successfully
> tested on your machine.
>
> Prepare recovery media before changing firmware boot settings.

### 1. Download the release

Download the required files from the
[official release page](https://github.com/n3rz4s/sios-bootloader/releases/tag/v2.1.0).

| File | Description |
|---|---|
| `BOOTX64.EFI` | Compiled x86_64 UEFI executable |
| `config.sios` | Example boot configuration |
| `SHA256SUMS` | Release file checksums |

Alternatively, download the release files through the terminal.

```bash
mkdir -p sios-release
cd sios-release

curl -fLO https://github.com/n3rz4s/sios-bootloader/releases/download/v2.1.0/BOOTX64.EFI

curl -fLO https://github.com/n3rz4s/sios-bootloader/releases/download/v2.1.0/config.sios

curl -fLO https://github.com/n3rz4s/sios-bootloader/releases/download/v2.1.0/SHA256SUMS
```

### 2. Verify downloaded files

```bash
sha256sum --check SHA256SUMS
```

Confirm that both files pass verification before proceeding.

### 3. Identify the EFI system partition

```bash
lsblk -o NAME,FSTYPE,MOUNTPOINTS,UUID,PARTUUID
```

```bash
findmnt /boot
```

Verify that the correct EFI system partition is mounted.

### 4. Prepare the boot configuration

Edit `config.sios` and replace the example kernel paths,
initrd paths, root UUID and kernel arguments with values
appropriate for your Linux installation.

See [Boot Configuration](#boot-configuration).

### 5. Install the bootloader

```bash
sudo mkdir -p /boot/EFI/SIOS/cfg

sudo cp -n BOOTX64.EFI /boot/EFI/SIOS/
sudo cp -n config.sios /boot/EFI/SIOS/cfg/

sync
```

The `-n` option preserves existing destination files.

For an upgrade, back up and replace the previous files explicitly.

### Directory structure

```text
/boot/
├── EFI/
│   └── SIOS/
│       ├── BOOTX64.EFI
│       └── cfg/
│           └── config.sios
│
├── vmlinuz-linux
└── initramfs-linux.img
```

Kernel and initramfs filenames depend on your Linux distribution.

### 6. Register a UEFI boot entry

SIOS Bootloader can be started directly through the firmware's
Boot from File option or registered using `efibootmgr`.

The following example assumes that the EFI system partition
is `/dev/nvme0n1p1`.

```bash
sudo efibootmgr --create-only \
    --disk /dev/nvme0n1 \
    --part 1 \
    --label "SIOS Bootloader" \
    --loader '\EFI\SIOS\BOOTX64.EFI'
```

Inspect the registered firmware entries.

```bash
sudo efibootmgr -v
```

The `--create-only` option preserves the existing boot order.

To perform a one-time boot test, use the entry number assigned
to SIOS Bootloader.

```bash
sudo efibootmgr --bootnext 0007
```

Replace `0007` with the actual entry number.

After a successful boot, SIOS Bootloader can be selected as
the default boot manager through the firmware settings.

### 7. Verify the running system

After Linux starts, inspect the active kernel command line
and root filesystem.

```bash
cat /proc/cmdline
```

```bash
findmnt /
```

```bash
uname -a
```

For additional information, see the complete
[installation guide](https://n3rz4s.github.io/sios-bootloader/docs/installation.html).

---

## Boot Configuration

SIOS Bootloader v2.0.0 introduces an external declarative
configuration system.

The configuration file is loaded from the volume containing
the bootloader executable.

```text
/EFI/SIOS/cfg/config.sios
```

The configuration defines operating systems, boot targets,
storage selectors, kernel arguments and automatic boot behavior.

### Example configuration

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
        text: "CachyOS"
        button: "cachyos"

        volume: "self"

        kernel: "/vmlinuz-linux-cachyos"
        initrd: "/initramfs-linux-cachyos.img"

        root-uuid: "01234567-89ab-4cde-8123-456789abcdef"

        args: "rw loglevel=3 quiet"
    }

    entry {
        id: 2
        type: linux
        text: "Arch Linux"
        button: "arch-linux"

        volume: "self"

        kernel: "/vmlinuz-linux"
        initrd: "/initramfs-linux.img"

        root-uuid: "12345678-90ab-4cde-8123-456789abcdef"

        args: "rw quiet"
    }

    entry {
        id: 3
        type: efi
        text: "Windows Boot Manager"
        button: "windows"

        volume: "auto"

        image: "/EFI/Microsoft/Boot/bootmgfw.efi"
    }
}
```

> [!IMPORTANT]
> The UUIDs and file paths above are examples.
> Replace them with the actual values of your installation.

### Global configuration fields

| Field | Type | Description |
|---|---|---|
| `default` | Integer | Default boot entry identifier |
| `timeout` | Duration or block | Automatic boot configuration |
| `entry` | Block | Operating system or EFI application |

### Entry configuration fields

| Field | Type | Description |
|---|---|---|
| `id` | Integer | Unique boot entry identifier |
| `type` | Identifier | Boot backend |
| `text` | String | Visible entry label |
| `button` | String | Unique UI binding identifier |
| `volume` | String | Storage selector |
| `kernel` | String | Native Linux kernel path |
| `image` | String | EFI executable path |
| `initrd` | String | Initial RAM disk path |
| `root-uuid` | String | Linux root filesystem UUID |
| `args` | String | Kernel arguments or EFI load options |

### Configuration limits

| Resource | Maximum |
|---|---:|
| Configuration file size | 64 KiB |
| Boot entries | 128 |
| Initrd images per entry | 16 |
| Boot path length | 1024 bytes |
| Entry label length | 80 bytes |
| Button identifier length | 64 bytes |
| Timeout identifier length | 64 bytes |
| Timeout template length | 200 bytes |
| Root UUID field length | 128 bytes |
| Timeout duration | 65535 seconds |

Entry identifiers and button identifiers must be unique.

See the complete
[configuration reference](https://n3rz4s.github.io/sios-bootloader/docs/configuration.html).

---

## Boot Targets

SIOS Bootloader provides three independent boot backends.

| Target | Type | Required path |
|---|---|---|
| Native Linux | `linux` | `kernel` |
| Linux EFI Stub | `stub` | `image` |
| EFI Chainloading | `efi` | `image` |

### Native Linux

The native Linux backend implements direct Linux kernel loading
through the x86 Linux boot protocol.

```text
entry {
    id: 1
    type: linux
    text: "Arch Linux"
    button: "arch-linux"

    volume: "self"

    kernel: "/vmlinuz-linux"
    initrd: "/initramfs-linux.img"

    root-uuid: "01234567-89ab-4cde-8123-456789abcdef"

    args: "rw quiet"
}
```

### Multiple initrd images

Multiple initial RAM disk images can be specified using repeated
`initrd` fields.

```text
entry {
    id: 2
    type: linux
    text: "Arch Linux with AMD Microcode"
    button: "arch-microcode"

    volume: "self"

    kernel: "/vmlinuz-linux"

    initrd: "/amd-ucode.img"
    initrd: "/initramfs-linux.img"

    root-uuid: "01234567-89ab-4cde-8123-456789abcdef"

    args: "rw quiet"
}
```

Initrd images are processed in their declared order.

When a separate CPU microcode image is required, place it before
the main initramfs.

### Linux EFI Stub

The EFI stub backend starts an EFI-compatible Linux image
through firmware image services.

```text
entry {
    id: 3
    type: stub
    text: "Linux EFI Stub"
    button: "linux-stub"

    volume: "self"

    image: "/EFI/Linux/linux.efi"

    args: "quiet"
}
```

The stub backend accepts optional kernel arguments and a root UUID.

Use an appropriate self-contained EFI image or provide the
required stub-specific load options.

### EFI Chainloading

The EFI chainloading backend starts compatible EFI applications,
including other boot managers.

```text
entry {
    id: 4
    type: efi
    text: "Windows Boot Manager"
    button: "windows"

    volume: "auto"

    image: "/EFI/Microsoft/Boot/bootmgfw.efi"
}
```

Linux-specific configuration fields are rejected for generic
EFI chainloading targets.

---

## Storage Selectors

SIOS Bootloader supports multiple methods of locating boot files
across firmware-accessible storage volumes.

### Self Volume

```text
volume: "self"
```

Uses the same volume from which SIOS Bootloader was started.

This is the default storage selector.

For example, when the EFI system partition is mounted at `/boot`,
the following Linux filesystem path:

```text
/boot/vmlinuz-linux
```

is represented in `config.sios` as:

```text
kernel: "/vmlinuz-linux"
```

### Automatic Volume Discovery

```text
volume: "auto"
```

Searches available firmware-readable volumes for the requested
kernel or EFI executable.

Automatic resolution requires a unique matching volume.

### GPT Partition UUID

```text
volume: "PARTUUID=00112233-4455-6677-8899-aabbccddeeff"
```

Explicitly selects a GPT partition using its unique partition
identifier.

Retrieve partition identifiers using:

```bash
lsblk -o NAME,FSTYPE,UUID,PARTUUID,MOUNTPOINTS
```

### Selector comparison

| Selector | Purpose |
|---|---|
| `self` | Use the bootloader volume |
| `auto` | Discover the boot file automatically |
| `PARTUUID=...` | Select a specific GPT partition |

Native Linux initrd images are loaded from the selected kernel volume.

---

## Root Filesystem UUID

The `root-uuid` field identifies the filesystem that Linux
should mount as its root filesystem.

```text
root-uuid: "01234567-89ab-4cde-8123-456789abcdef"
```

SIOS automatically constructs the corresponding Linux kernel
command-line argument.

```text
root=UUID=01234567-89ab-4cde-8123-456789abcdef
```

Combined with additional arguments:

```text
args: "rw loglevel=3 quiet"
```

The resulting kernel command line becomes:

```text
root=UUID=01234567-89ab-4cde-8123-456789abcdef rw loglevel=3 quiet
```

### Retrieve the current root UUID

```bash
findmnt -no UUID /
```

### Inspect available filesystems

```bash
lsblk -f
```

### Storage volume and root filesystem

The boot volume and Linux root filesystem are independent configuration
properties.

| Property | Purpose |
|---|---|
| `volume` | Locates boot files accessible to SIOS |
| `root-uuid` | Identifies the Linux root filesystem |

The kernel and initramfs can reside on the EFI system partition
while the Linux root filesystem resides on another partition or disk.

> [!WARNING]
> Do not specify `root-uuid` together with an existing `root=`
> kernel argument. Conflicting root definitions are rejected
> during configuration parsing.

Encrypted root filesystems, logical volumes and Btrfs subvolumes
may require additional kernel arguments.

---

## Automatic Boot

SIOS Bootloader supports automatic booting of a configured
default operating system.

### Simple timeout

```text
default: 1
timeout: 15s
```

### Custom countdown panel

```text
default: 1

timeout {
    id: "boot-timeout"
    duration: 15s
    text: "Boot in {timeout}s"
}
```

The `{timeout}` placeholder is replaced with the remaining number
of seconds at runtime.

```text
Boot in 15s
Boot in 14s
Boot in 13s
...
Boot in 1s
```

When the countdown expires, the default entry is started automatically.

### Timeout properties

| Field | Description |
|---|---|
| `id` | Optional timeout panel identifier |
| `duration` | Countdown duration in seconds |
| `text` | Countdown display template |

The countdown template must contain exactly one `{timeout}` placeholder.

A nonzero timeout requires a valid default boot entry.

Keyboard navigation and Escape cancel the active countdown.

### Disable automatic boot

```text
timeout: 0s
```

---

## Keyboard Controls

| Key | Action |
|---|---|
| `↑` | Select the previous boot entry |
| `↓` | Select the next boot entry |
| `Enter` | Start the selected boot entry |
| `Escape` | Cancel automatic boot |

---

## Linux Boot Protocol Compatibility

SIOS Bootloader evaluates Linux boot protocol versions together
with the capabilities exposed by the kernel setup header.

The native boot backend determines whether the kernel satisfies
the requirements of the selected execution path.

### Backward Compatibility

Older supported Linux kernels can be loaded when they provide
the capabilities required by the native x86_64 boot backend.

The current minimum native Linux boot protocol version is `2.12`.

### Forward Compatibility

A protocol version higher than the latest known revision does
not automatically cause kernel rejection.

SIOS evaluates the known header fields and capabilities available
to the bootloader.

This allows compatible protocol extensions to be handled without
requiring an immediate bootloader update.

### Protocol handling

| Protocol version | Handling |
|---|---|
| Below 2.12 | Outside the supported native protocol range |
| 2.12 | Supported protocol handling |
| 2.13 | Supported protocol handling |
| 2.14 | Interpreted using 2.13 semantics |
| 2.15 | Supported protocol handling |
| Above 2.15 | Extended capability evaluation |

### Kernel capabilities

The compatibility subsystem evaluates information including:

- Linux boot protocol version.
- Native 64-bit kernel entry support.
- Kernel relocation capabilities.
- Above-4-GiB loading capabilities.
- Five-level paging capabilities.
- Kernel information availability.
- Setup header boundaries.
- Memory placement requirements.

> [!NOTE]
> Forward compatibility describes the ability to accommodate
> compatible protocol extensions.
>
> Future mandatory requirements or incompatible protocol changes
> may still require updates to the bootloader.

---

## Boot Pipeline

SIOS Bootloader implements separate execution paths for native
Linux kernels, Linux EFI stubs and generic EFI applications.

```mermaid
flowchart TD
    A[UEFI Firmware] --> B[SIOS Bootloader]
    B --> C[Runtime Initialization]
    C --> D[Storage Discovery]
    D --> E[Configuration Parser]
    E --> F[Boot Manager]
    F --> G[Graphical Boot Interface]

    G --> H{Boot Event}

    H -->|Keyboard selection| I[Selected Entry]
    H -->|Timeout expired| J[Default Entry]

    I --> K{Boot Target}
    J --> K

    K -->|Native Linux| L[Native Linux Backend]
    K -->|Linux EFI Stub| M[EFI Stub Backend]
    K -->|EFI Application| N[EFI Chainloader]

    L --> O[Linux Boot Protocol]
    M --> P[UEFI Image Services]
    N --> P

    O --> Q[Native Kernel Handoff]
    P --> R[EFI Image Entry Point]

    Q --> S[Linux Kernel]

    style A fill:#1c1730,stroke:#a78bfa,color:#ffffff
    style B fill:#7042ca,stroke:#c4a8ff,color:#ffffff
    style G fill:#2b1e49,stroke:#a78bfa,color:#ffffff
    style K fill:#2b1e49,stroke:#a78bfa,color:#ffffff
    style Q fill:#23483b,stroke:#83ddb1,color:#ffffff
    style S fill:#23483b,stroke:#83ddb1,color:#ffffff
```

### Native Linux Handoff Pipeline

```mermaid
flowchart TD
    A[Native Boot Request] --> B[Storage Volume Resolution]

    B --> C[Kernel Image Loading]

    C --> D[bzImage Parser]

    D --> E[Setup Header Validation]

    E --> F[Kernel Capability Evaluation]

    F --> G{Compatible Kernel}

    G -->|No| H[Boot Error]
    G -->|Yes| I[Physical Memory Preparation]

    I --> J[Kernel Placement]

    J --> K[Initrd Placement]

    K --> L[Kernel Command Line]

    L --> M[Linux Boot Parameters]

    M --> N[Page Table Construction]

    N --> O[Handoff Validation]

    O --> P{Valid Boot Environment}

    P -->|No| H
    P -->|Yes| Q[Final Firmware Memory Map]

    Q --> R[ExitBootServices]

    R --> S[E820 Memory Map Finalization]

    S --> T[x86_64 CPU Transition]

    T --> U[Linux 64-bit Entry Point]

    U --> V[Linux Kernel Initialization]

    style A fill:#7042ca,stroke:#c4a8ff,color:#ffffff
    style G fill:#2b1e49,stroke:#a78bfa,color:#ffffff
    style P fill:#2b1e49,stroke:#a78bfa,color:#ffffff
    style H fill:#48232f,stroke:#ef8b9d,color:#ffffff
    style R fill:#482f20,stroke:#edc47d,color:#ffffff
    style U fill:#23483b,stroke:#83ddb1,color:#ffffff
    style V fill:#23483b,stroke:#83ddb1,color:#ffffff
```

See the complete
[architecture documentation](https://n3rz4s.github.io/sios-bootloader/docs/architecture.html).

---

## Memory Management

SIOS Bootloader implements physical memory management infrastructure
for native Linux kernel preparation.

The memory subsystem processes UEFI memory descriptors and identifies
suitable physical memory regions for boot resources.

### Physical memory allocation

The physical page allocator is responsible for:

- Managing available physical memory.
- Allocating physical page ranges.
- Tracking reserved memory regions.
- Preventing overlapping allocations.
- Enforcing alignment requirements.
- Respecting placement constraints.

### Kernel placement

Kernel placement evaluates the requirements provided by the Linux
setup header, including alignment, relocation capabilities and
required memory size.

### Initrd placement

Initial RAM disk images are placed into compatible physical memory
ranges while respecting kernel and address constraints.

### Paging

The x86_64 paging subsystem includes infrastructure for:

- Four-level page tables (PML4).
- Five-level page tables (PML5).
- Physical address mapping.
- Page table allocation.
- Boot-time mapping validation.
- CPU paging capability detection.

### E820 memory map

SIOS converts UEFI memory descriptors into the Linux E820
memory map representation.

Extended E820 entry handling allows additional memory descriptors
to be represented when the standard boot parameter table is insufficient.

### ExitBootServices

Before native Linux handoff, SIOS completes firmware-dependent
operations and terminates UEFI boot services.

The final firmware memory map is used to complete the Linux
memory information required during kernel initialization.

---

## Graphics and UI

SIOS Bootloader includes a custom graphical environment operating
before the operating system starts.

The graphics subsystem uses the framebuffer provided by the
UEFI Graphics Output Protocol.

### Rendering infrastructure

- Framebuffer access.
- Color representation.
- Rectangle drawing.
- Text rendering.
- UI element rendering.
- Layout calculation.
- Region-based repainting.

### UI architecture

The graphical interface is constructed through a declarative
UI tree and layout engine.

The current implementation includes:

- Panels.
- Labels.
- Buttons.
- Lists.
- Element identifiers.
- Layout dimensions.
- Selection states.
- Dynamic countdown rendering.

The boot configuration system provides independent entry labels
and button identifiers to support future interface customization.

---

## Project Architecture

SIOS Bootloader follows a modular architecture with separate
responsibilities for boot management, firmware interaction,
runtime orchestration and architecture-specific operations.

### Source structure

```text
src/
├── bin/
│
├── boot/
│   ├── config/
│   │   ├── cmdline.rs
│   │   ├── cursor.rs
│   │   ├── error.rs
│   │   ├── mod.rs
│   │   ├── parser.rs
│   │   ├── selector.rs
│   │   └── timeout.rs
│   │
│   ├── efi/
│   │
│   ├── x86_64/
│   │   ├── asm/
│   │   ├── linux/
│   │   ├── memory/
│   │   ├── uefi/
│   │   ├── cpu.rs
│   │   └── serial.rs
│   │
│   ├── entry.rs
│   ├── error.rs
│   ├── manager.rs
│   └── mod.rs
│
├── firmware/
├── graphics/
├── input/
│
├── runtime/
│   ├── native/
│   │   ├── handoff.rs
│   │   ├── memory.rs
│   │   ├── mod.rs
│   │   ├── paging.rs
│   │   ├── placement.rs
│   │   ├── prepare.rs
│   │   ├── request.rs
│   │   └── validate.rs
│   │
│   ├── config.rs
│   ├── console.rs
│   ├── countdown.rs
│   ├── dispatch.rs
│   ├── error.rs
│   ├── events.rs
│   ├── menu.rs
│   └── mod.rs
│
├── ui/
├── lib.rs
└── main.rs
```

The directory tree above highlights the main architectural modules.

### Module responsibilities

| Module | Responsibility |
|---|---|
| `boot` | Boot targets and boot management |
| `boot/config` | Declarative configuration parsing and validation |
| `boot/efi` | EFI application chainloading |
| `boot/x86_64` | Architecture-specific boot infrastructure |
| `boot/x86_64/asm` | Assembly routines |
| `boot/x86_64/linux` | Native Linux boot protocol |
| `boot/x86_64/memory` | Physical memory and paging |
| `boot/x86_64/uefi` | Architecture-specific firmware integration |
| `firmware` | Firmware interfaces |
| `graphics` | Framebuffer rendering |
| `input` | Input processing |
| `runtime` | Runtime orchestration |
| `runtime/native` | Native boot preparation and handoff |
| `ui` | UI tree, layout and rendering |

### Low-level naming conventions

SIOS uses dedicated naming conventions for low-level operations
and architecture-specific routines.

| Prefix | Responsibility |
|---|---|
| `__sios_` | General low-level operations |
| `__sios_x86_64_` | x86_64-specific operations |
| `__sios_uefi_` | UEFI-specific operations |

Architecture-specific assembly routines are maintained separately
from the higher-level Rust orchestration code.

---

## Building from Source

### Requirements

- Git.
- Rust toolchain with Rust 2024 edition support.
- Cargo.
- rustup.
- `x86_64-unknown-uefi` compilation target.

### Clone the repository

```bash
git clone https://github.com/n3rz4s/sios-bootloader.git
cd sios-bootloader
```

### Select the stable release

```bash
git switch --detach v2.1.0
```

### Install the UEFI target

```bash
rustup target add x86_64-unknown-uefi
```

### Check the library

```bash
cargo check --locked --lib --target x86_64-unknown-uefi
```

### Check formatting

```bash
cargo fmt --all -- --check
```

### Run unit tests

```bash
cargo test --locked --lib
```

### Build the release executable

```bash
cargo build --locked --release \
    --target x86_64-unknown-uefi \
    --bin sios-bootloader
```

### Build output

```text
target/x86_64-unknown-uefi/release/sios-bootloader.efi
```

### Prepare the EFI executable

```bash
mkdir -p dist

cp target/x86_64-unknown-uefi/release/sios-bootloader.efi \
    dist/BOOTX64.EFI
```

The resulting executable can be installed on an EFI system partition
or tested in a virtualized UEFI environment.

---

## Testing

### Unit testing

Run the library test suite using the host Rust toolchain.

```bash
cargo test --locked --lib
```

The test suite covers subsystems including:

- Boot configuration parsing.
- Configuration validation.
- Storage selector parsing.
- Root UUID processing.
- Kernel command-line construction.
- Linux image handling.
- Physical memory allocation.
- Memory range management.
- Page table construction.
- Firmware memory map processing.

### QEMU and OVMF

SIOS Bootloader can be tested in a virtualized x86_64 UEFI environment
using QEMU and OVMF.

The following example assumes an Arch Linux environment with
QEMU and OVMF installed.

### Prepare a virtual EFI system partition

```bash
mkdir -p /tmp/sios-esp/EFI/BOOT
mkdir -p /tmp/sios-esp/EFI/SIOS/cfg
```

```bash
cp target/x86_64-unknown-uefi/release/sios-bootloader.efi \
    /tmp/sios-esp/EFI/BOOT/BOOTX64.EFI
```

```bash
cp config.sios /tmp/sios-esp/EFI/SIOS/cfg/config.sios
```

Place the required test kernel and initrd images in the corresponding
locations inside the virtual EFI system partition.

### Prepare writable firmware variables

```bash
cp /usr/share/edk2/x64/OVMF_VARS.4m.fd \
    /tmp/SIOS_OVMF_VARS.fd
```

### Start QEMU

```bash
qemu-system-x86_64 \
    -machine q35 \
    -enable-kvm \
    -cpu host \
    -smp 4 \
    -m 2G \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
    -drive if=pflash,format=raw,file=/tmp/SIOS_OVMF_VARS.fd \
    -drive format=raw,file=fat:rw:/tmp/sios-esp \
    -device virtio-vga \
    -display gtk \
    -serial stdio \
    -no-reboot \
    -no-shutdown
```

OVMF firmware paths may differ between distributions.

The example prepares a bootloader test environment.
A complete Linux userspace boot also requires an appropriate
root filesystem or a self-contained initramfs.

### Physical hardware testing

Before testing on physical hardware:

1. Back up the EFI system partition.
2. Preserve an existing working boot manager.
3. Verify the EFI executable and boot configuration.
4. Confirm kernel and initrd accessibility.
5. Verify the root filesystem UUID.
6. Prepare recovery media.
7. Perform a one-time boot test.
8. Confirm successful Linux initialization before changing the default boot order.

---

## Release Optimizations

SIOS Bootloader uses an optimized Cargo release profile.

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
debug = false
incremental = false
overflow-checks = true
```

| Optimization | Purpose |
|---|---|
| `opt-level = 3` | Enable aggressive compiler optimizations |
| `lto = "fat"` | Enable cross-module link-time optimization |
| `codegen-units = 1` | Increase compiler optimization opportunities |
| `panic = "abort"` | Avoid panic unwinding infrastructure |
| `strip = true` | Remove unnecessary symbols |
| `debug = false` | Exclude debug information |
| `incremental = false` | Disable incremental release compilation |
| `overflow-checks = true` | Preserve integer overflow checks |

The release configuration prioritizes optimized execution,
binary size and explicit runtime validation.

---

## Development Milestones

| Milestone | Status |
|---|---|
| Boot Core | Completed |
| Boot Manager | Completed |
| UEFI Storage Infrastructure | Completed |
| EFI Chainloader | Completed |
| Linux bzImage Parser | Completed |
| Linux Boot Protocol | Completed |
| Physical Page Allocator | Completed |
| Kernel Placement | Completed |
| Initrd Placement | Completed |
| UEFI Memory Map to E820 | Completed |
| PML4 and PML5 Infrastructure | Completed |
| ExitBootServices | Completed |
| Native Linux Kernel Handoff | Completed |
| Native Handoff Hardening | Completed |
| Storage Selectors | Completed |
| Declarative Boot Configuration | Completed |
| Root Filesystem UUID Support | Completed |
| Automatic Boot Countdown | Completed |
| Protocol Compatibility Handling | Completed |
| Modular Runtime Architecture | Completed |
| Physical Hardware Validation | Completed |
| Project Website | Completed |
| User Documentation | Completed |

---

## Development Roadmap

The release of SIOS Bootloader 2.0.0 establishes the foundation
for continued development of the SIOS boot environment.

Planned areas of development include:

- Extended graphical customization.
- External UI configuration.
- Theme management.
- Custom layout definitions.
- Stylesheet-based interface customization.
- Extended graphical rendering capabilities.
- Additional hardware compatibility testing.
- Further memory and runtime optimizations.
- Extended boot diagnostics.

### Planned theme architecture

```text
/boot/EFI/SIOS/
├── BOOTX64.EFI
│
└── cfg/
    ├── config.sios
    │
    └── themes/
        └── rose-pine/
            ├── ui-config.sios
            ├── style.css
            └── metadata.json
```

The planned architecture separates operating system configuration,
interface structure, visual styling and theme metadata.

| File | Responsibility |
|---|---|
| `config.sios` | Boot entries and operating system configuration |
| `ui-config.sios` | Interface structure and layout |
| `style.css` | Visual presentation and element styling |
| `metadata.json` | Theme metadata and identification |

> [!NOTE]
> External UI configuration and theme loading are planned features.
> Version 2.0.0 provides the boot configuration infrastructure
> and UI binding identifiers required for future integration.

---

## Website and Documentation

The official SIOS Bootloader website is hosted through GitHub Pages.

**[https://n3rz4s.github.io/sios-bootloader/](https://n3rz4s.github.io/sios-bootloader/)**

### Available documentation

- [Introduction](https://n3rz4s.github.io/sios-bootloader/docs/)
- [Installation guide](https://n3rz4s.github.io/sios-bootloader/docs/installation.html)
- [Boot configuration reference](https://n3rz4s.github.io/sios-bootloader/docs/configuration.html)
- [Technical architecture](https://n3rz4s.github.io/sios-bootloader/docs/architecture.html)
- [Release downloads](https://n3rz4s.github.io/sios-bootloader/releases.html)

The website is maintained directly within this repository
using static HTML, modular CSS, JavaScript and independent SVG assets.

---

## Contributing

Contributions, hardware compatibility reports, documentation
improvements and reproducible bug reports are welcome.

### Development workflow

1. Fork the repository.
2. Create a dedicated development branch.
3. Implement and document the proposed changes.
4. Format the source code.
5. Run the library test suite.
6. Verify the UEFI release build.
7. Submit a pull request.

### Code quality

```bash
cargo fmt --all
```

```bash
cargo check --locked --lib --target x86_64-unknown-uefi
```

```bash
cargo test --locked --lib
```

```bash
cargo build --locked --release \
    --target x86_64-unknown-uefi \
    --bin sios-bootloader
```

Changes affecting native Linux boot, physical memory management,
paging or CPU handoff should include appropriate runtime testing.

### Reporting issues

When reporting a boot failure, include the following information
where available.

- SIOS Bootloader version.
- Processor model.
- Motherboard model.
- Firmware vendor and version.
- Secure Boot state.
- Linux distribution.
- Linux kernel version.
- Boot target type.
- Relevant boot configuration.
- Storage layout.
- Serial output or screenshots.
- Steps required to reproduce the failure.

Remove sensitive information before submitting configuration
files or diagnostic logs.

[Report an issue](https://github.com/n3rz4s/sios-bootloader/issues)

---

## About SIOS

SIOS Bootloader is developed as part of the **SIOS ecosystem**,
an independent systems programming project focused on operating
system infrastructure, low-level software engineering, graphical
environments and custom system components.

The bootloader represents one of the foundational components
of the SIOS project.

### Developer

**n3rz4s**

- GitHub — [@n3rz4s](https://github.com/n3rz4s)
- Project — [SIOS Bootloader](https://github.com/n3rz4s/sios-bootloader)
- Website — [Official website](https://n3rz4s.github.io/sios-bootloader/)

---

## License

SIOS Bootloader is distributed under the
**GNU General Public License v3.0**.

You may use, study, modify and redistribute this software
under the terms of the GNU General Public License.

This software is provided without warranty.

See the [LICENSE](LICENSE) file for the complete license text.

---

<p align="center">
    <img
        src="assets/favicon.png"
        width="64"
        alt="SIOS"
    >
</p>

<p align="center">
    <strong>SIOS Bootloader v2.1.0</strong>
    <br>
    Critical EFI Handoff Fix
</p>

<p align="center">
    Copyright © 2026 SIOS Corporation
    <br>
    Developed by <a href="https://github.com/n3rz4s">n3rz4s</a>
</p>

<p align="center">
    <a href="https://n3rz4s.github.io/sios-bootloader/">Website</a>
    &nbsp;•&nbsp;
    <a href="https://n3rz4s.github.io/sios-bootloader/docs/">Documentation</a>
    &nbsp;•&nbsp;
    <a href="https://github.com/n3rz4s/sios-bootloader/releases">Releases</a>
    &nbsp;•&nbsp;
    <a href="https://github.com/n3rz4s/sios-bootloader/issues">Issues</a>
</p>