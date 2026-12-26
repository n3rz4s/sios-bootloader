# Installation

## Preparing the System

Identify the EFI system partition and the root filesystem
before installing SIOS.

```bash
lsblk -o NAME,FSTYPE,MOUNTPOINTS,UUID,PARTUUID

findmnt -no UUID /
```

Ensure that the selected EFI system partition is accessible
to the firmware.

## Installation Layout

```text
EFI/
└── SIOS/
    ├── BOOTX64.EFI
    └── cfg/
        └── config.sios
```

The executable and configuration must be accessible from
the bootloader's filesystem.

## Firmware Registration

Register the executable using the firmware boot manager
or an appropriate operating system utility.

The EFI executable path is:

```text
\EFI\SIOS\BOOTX64.EFI
```

## Upgrading

Back up the installed executable before replacing it.

Preserve the existing configuration and verify compatibility
with the target release.

Keep an alternative boot entry available until successful
startup has been confirmed.

## Display Initialization

SIOS automatically selects an available display backend.

A working UEFI text console is required when neither
GOP nor UGA can provide a usable graphical interface.