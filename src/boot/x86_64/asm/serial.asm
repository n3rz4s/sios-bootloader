    .text
    .balign 16

    .globl __sios_x86_64_serial_init
    .globl __sios_x86_64_serial_write_byte


__sios_x86_64_serial_init:

    movw $0x3F9, %dx
    xorb %al, %al
    outb %al, %dx

    movw $0x3FB, %dx
    movb $0x80, %al
    outb %al, %dx

    movw $0x3F8, %dx
    movb $0x01, %al
    outb %al, %dx

    movw $0x3F9, %dx
    xorb %al, %al
    outb %al, %dx

    movw $0x3FB, %dx
    movb $0x03, %al
    outb %al, %dx

    movw $0x3FA, %dx
    movb $0xC7, %al
    outb %al, %dx

    movw $0x3FC, %dx
    movb $0x0B, %al
    outb %al, %dx

    ret


__sios_x86_64_serial_write_byte:
    movb %cl, %r8b

    movl $100000, %ecx

.Lserial_wait:
    movw $0x3FD, %dx
    inb %dx, %al

    testb $0x20, %al
    jnz .Lserial_ready

    loop .Lserial_wait
    ret

.Lserial_ready:

    movw $0x3F8, %dx
    movb %r8b, %al
    outb %al, %dx

    ret