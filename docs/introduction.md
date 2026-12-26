# SIOS Bootloader

SIOS Bootloader is an independent x86_64 UEFI bootloader
written in Rust.

It provides a configurable boot environment capable of loading
Linux kernels directly and executing compatible EFI applications.

## Design

The runtime separates firmware access, storage management,
boot configuration, display handling and operating system execution.

Boot entries are represented independently of the active
display backend.

## Display Compatibility

Starting with version 2.2.0, SIOS attempts graphical output
through GOP and UGA.

When graphical initialization or rendering fails, SIOS
attempts to use the UEFI text console.

The active display backend does not change the configured
boot target or its execution method.

## Execution Environment

SIOS operates without the Rust standard library and uses
UEFI services during firmware-dependent initialization.

Native Linux execution transitions to architecture-specific
code after successful termination of UEFI boot services.