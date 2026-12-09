
    .text

    .globl __sios_x86_64_halt

__sios_x86_64_halt:
    cli

.L__sios_x86_64_halt_loop:
    hlt
    jmp .L__sios_x86_64_halt_loop