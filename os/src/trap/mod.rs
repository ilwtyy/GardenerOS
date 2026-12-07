mod context;

use core::arch::global_asm;

use riscv::register::{
    mtvec::TrapMode,
    stvec,
    scause::{
        self,
        Trap,
        Exception,
    },
    stval,
};

use crate::syscall::syscall;
use crate::task::exit_current_and_run_next;

pub use context::TrapContext;

global_asm!(include_str!("trap.S"));

pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }

    unsafe {
        stvec::write(
            __alltraps as *const () as usize,
            TrapMode::Direct,
        );
    }
}

#[unsafe(no_mangle)]
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause = scause::read();
    let stval = stval::read();

    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            cx.sepc += 4;

            cx.x[10] = syscall(
                cx.x[17],
                [cx.x[10], cx.x[11], cx.x[12]],
            ) as usize;
        }

        Trap::Exception(Exception::StoreFault)
        | Trap::Exception(Exception::StorePageFault) => {
            println!(
                "[kernel] PageFault in application, core dumped."
            );
            exit_current_and_run_next();
            panic!("Unreachable after task exit!");
        }

        Trap::Exception(Exception::IllegalInstruction) => {
            println!(
                "[kernel] IllegalInstruction in application, core dumped."
            );
            exit_current_and_run_next();
            panic!("Unreachable after task exit!");
        }

        Trap::Interrupt(riscv::register::scause::Interrupt::SupervisorTimer) => {
            crate::timer::set_next_trigger();
            crate::task::suspend_current_and_run_next();
        }
        _ => {
            panic!(
                "Unsupported trap {:?}, stval = {:#x}!",
                scause.cause(),
                stval
            );
        }
    }

    cx
}

pub fn enable_timer_interrupt() {
    unsafe {
        riscv::register::sie::set_stimer();
    }
}
