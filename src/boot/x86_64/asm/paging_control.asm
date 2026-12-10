    .text

    .globl __sios_x86_64_read_cr4

__sios_x86_64_read_cr4:
    movq %cr4, %rax

    retq