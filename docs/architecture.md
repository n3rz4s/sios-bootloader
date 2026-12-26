# Runtime Architecture

SIOS Bootloader separates firmware protocols, display
initialization, boot management and architecture-specific
execution into independent subsystems.

## Display Subsystem

Version 2.2.0 introduces separate graphics backends
and a firmware text interface.

| Module | Responsibility |
|---|---|
| `src/firmware/protocols.rs` | Protocol discovery and selection |
| `src/graphics/gop.rs` | GOP graphics output |
| `src/graphics/uga.rs` | UGA graphics output |
| `src/graphics/framebuffer.rs` | Framebuffer abstraction |
| `src/graphics/renderer.rs` | Rendering operations |
| `src/runtime/menu.rs` | Boot menu interaction |
| `src/runtime/tui.rs` | Text-mode boot interface |

## Graphics Output Protocol

GOP is the primary graphics backend.

SIOS enumerates available protocol handles and attempts
to initialize a usable graphics output.

## Universal Graphics Adapter

UGA provides an alternative graphics output path on firmware
implementing the UGA Draw protocol.

The backend obtains the current display dimensions and
provides graphics operations through the firmware protocol.

## Text User Interface

The text interface uses UEFI console output.

It provides:

- Centered boot selection panel.
- Keyboard navigation.
- Selected entry highlighting.
- Automatic boot countdown.
- Console cursor visibility management.
- Pagination for available entries.

The interface supports up to ten simultaneously visible entries,
subject to available console dimensions.

## Display Diagnostics

Display selection is reported through serial output.

```text
[VIDEO] GOP 1920x1080
```

```text
[VIDEO] UGA 1024x768
```

```text
[VIDEO] TUI
```

Resolution values depend on the current firmware display mode.

## Native Linux Execution

The native Linux backend prepares the kernel, initial RAM
disk images, command line, memory map and boot parameters.

The loader constructs transition page tables and preserves
the firmware information needed during early kernel startup.

Following successful ExitBootServices execution, control
is transferred through architecture-specific assembly code.

## EFI Execution

EFI applications and Linux EFI stub images are executed through
UEFI image services.

These execution paths remain separate from the native Linux
kernel handoff.