.altmacro

.macro SAVE_GP n
    sd x\n, \n*8(sp)
.endm

.macro LOAD_GP n
    ld x\n, \n*8(sp)
.endm

.section .text
.globl __alltraps
.globl __restore
.align 2

__alltraps:
    # Switch to kernel stack
    csrrw sp, sscratch, sp

    # Allocate TrapContext
    addi sp, sp, -34*8

    # Save general-purpose registers
    sd x1, 1*8(sp)
    sd x3, 3*8(sp)

    # Save x5 through x31
    .set n, 5
    .rept 27
        SAVE_GP %n
        .set n, n+1
    .endr

    # Save sstatus and sepc
    csrr t0, sstatus
    csrr t1, sepc
    sd t0, 32*8(sp)
    sd t1, 33*8(sp)

    # Save user stack pointer
    csrr t2, sscratch
    sd t2, 2*8(sp)

    # Call Rust trap handler
    mv a0, sp
    call trap_handler

    # Restore context returned by handler
    j __restore

__restore:
    # a0 points to TrapContext
    mv sp, a0

    # Restore sstatus, sepc and user sp
    ld t0, 32*8(sp)
    ld t1, 33*8(sp)
    ld t2, 2*8(sp)

    csrw sstatus, t0
    csrw sepc, t1
    csrw sscratch, t2

    # Restore general-purpose registers
    ld x1, 1*8(sp)
    ld x3, 3*8(sp)

    .set n, 5
    .rept 27
        LOAD_GP %n
        .set n, n+1
    .endr

    # Release TrapContext
    addi sp, sp, 34*8

    # Switch back to user stack
    csrrw sp, sscratch, sp

    # Return to user mode
    sret
