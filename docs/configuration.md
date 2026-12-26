# Boot Configuration

SIOS uses a declarative configuration format.

Configuration is loaded from:

```text
/EFI/SIOS/cfg/config.sios
```

## Boot Entries

Each boot entry identifies an execution target and its
associated parameters.

| Field | Description |
|---|---|
| `id` | Boot entry identifier |
| `type` | Execution backend |
| `text` | Visible entry name |
| `button` | Interface binding |
| `volume` | Storage selector |
| `kernel` | Native Linux kernel path |
| `initrd` | Initial RAM disk path |
| `image` | EFI executable path |
| `root-uuid` | Root filesystem UUID |
| `args` | Kernel command line |

## Display Independence

Boot entries are shared between graphical and text interfaces.

GOP, UGA and TUI do not require separate boot configurations.

## Multiple Initrd Images

Repeated initrd fields are processed in declaration order.

```text
initrd: "/amd-ucode.img"
initrd: "/initramfs-linux.img"
```

## Root Filesystem

The root filesystem UUID must be provided without
the UUID= prefix.

```text
root-uuid: "01234567-89ab-4cde-8123-456789abcdef"
```

## Automatic Boot

```text
timeout {
    id: "boot-timeout"
    duration: 15s
    text: "Boot in {timeout}s"
}
```

The countdown is shared between graphical and text interfaces.

## Configuration Limits

| Resource | Maximum |
|---|---|
| Configuration size | 64 KiB |
| Boot entries | 128 |
| Initrd images per entry | 16 |
| Timeout template length | 200 |
| Root UUID field length | 128 |