    .text
    .balign 16

.macro __sios_debug_mark code
    movb $0x48, %al
    outb %al, $0xe9

    movb $\code, %al
    outb %al, $0xe9

    movb $0x0D, %al
    outb %al, $0xe9

    movb $0x0A, %al
    outb %al, $0xe9
.endm

    .globl __sios_x86_64_linux_handoff_start
    .globl __sios_x86_64_linux_handoff
    .globl __sios_x86_64_linux_handoff_end

__sios_x86_64_linux_handoff_start:
__sios_x86_64_linux_handoff:
    __sios_debug_mark 0x30

    cli
    cld

    movq %rcx, %r12
    movq %rdx, %r13
    movq %r8,  %r14
    movq %r9,  %rsp

    andq $-16, %rsp

    leaq .L__sios_x86_64_linux_gdt(%rip), %rax

    subq $16, %rsp

    movw $31, (%rsp)

    movq %rax, 2(%rsp)

    lgdt (%rsp)

    addq $16, %rsp

    __sios_debug_mark 0x31

    movq %cr4, %r15

    testq $0x80, %r15
    jz .L__sios_x86_64_linux_no_pge

    movq %r15, %rax
    andq $-129, %rax
    movq %rax, %cr4

.L__sios_x86_64_linux_no_pge:
    movq %r12, %cr3

    __sios_debug_mark 0x32

    testq $0x80, %r15
    jz .L__sios_x86_64_linux_tlb_flushed

    movq %r15, %cr4

.L__sios_x86_64_linux_tlb_flushed:
    pushq $0x10

    leaq .L__sios_x86_64_linux_cs_reloaded(%rip), %rax
    pushq %rax

    lretq

.L__sios_x86_64_linux_cs_reloaded:
    movw $0x18, %ax

    movw %ax, %ds
    movw %ax, %es
    movw %ax, %ss
    movw %ax, %fs
    movw %ax, %gs

    __sios_debug_mark 0x33

    movq %r14, %rsi

    xorq %rbx, %rbx
    xorq %rbp, %rbp
    xorq %rdi, %rdi
    xorq %rdx, %rdx
    xorq %rcx, %rcx

    xorq %r8, %r8
    xorq %r9, %r9
    xorq %r10, %r10
    xorq %r11, %r11
    xorq %r12, %r12
    xorq %r14, %r14
    xorq %r15, %r15

    __sios_debug_mark 0x34

    movq %r13, %rax
    xorq %r13, %r13

    jmp *%rax

    .balign 8

.L__sios_x86_64_linux_gdt:
    .quad 0x0000000000000000
    .quad 0x0000000000000000
    .quad 0x00AF9B000000FFFF
    .quad 0x00CF93000000FFFF

.L__sios_x86_64_linux_gdt_end:

__sios_x86_64_linux_handoff_end: