.altmacro

.macro SAVE_SN n
    sd s\n, (\n+1)*8(sp)
.endm

.macro LOAD_SN n
    ld s\n, (\n+1)*8(sp)
.endm

.section .text
.globl __switch
.align 2

__switch:
    # Save current task context
    addi sp, sp, -13*8
    sd sp, 0(a0)

    sd ra, 0(sp)

    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n+1
    .endr

    # Switch to next task stack
    ld sp, 0(a1)

    # Restore next task context
    ld ra, 0(sp)

    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n+1
    .endr

    addi sp, sp, 13*8
    ret
