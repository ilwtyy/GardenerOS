use core::arch::asm;

use crate::trap::TrapContext;
use crate::task::TaskContext;
use crate::config::*;

#[repr(align(4096))]
#[derive(Copy, Clone)]
struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

#[repr(align(4096))]
#[derive(Copy, Clone)]
struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

static mut KERNEL_STACK: [KernelStack; MAX_APP_NUM] = [
    KernelStack {
        data: [0; KERNEL_STACK_SIZE],
    };
    MAX_APP_NUM
];

static mut USER_STACK: [UserStack; MAX_APP_NUM] = [
    UserStack {
        data: [0; USER_STACK_SIZE],
    };
    MAX_APP_NUM
];

fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

pub fn get_num_app() -> usize {
    unsafe extern "C" {
        fn _num_app();
    }

    unsafe {
        (_num_app as *const () as *const usize)
            .read_volatile()
    }
}

pub fn load_apps() {
    unsafe extern "C" {
        fn _num_app();
    }

    let num_app_ptr =
        _num_app as *const () as *const usize;

    let num_app = get_num_app();

    assert!(num_app > 0 && num_app <= MAX_APP_NUM);

    let app_start = unsafe {
        core::slice::from_raw_parts(
            num_app_ptr.add(1),
            num_app + 1,
        )
    };

    println!("[kernel] num_app = {}", num_app);

    for i in 0..num_app {
        let base_i = get_base_i(i);

        println!(
            "[kernel] Loading app_{} at {:#x}",
            i, base_i
        );

        (base_i..base_i + APP_SIZE_LIMIT)
            .for_each(|addr| unsafe {
                (addr as *mut u8).write_volatile(0);
            });

        let src = unsafe {
            core::slice::from_raw_parts(
                app_start[i] as *const u8,
                app_start[i + 1] - app_start[i],
            )
        };

        assert!(src.len() <= APP_SIZE_LIMIT);

        let dst = unsafe {
            core::slice::from_raw_parts_mut(
                base_i as *mut u8,
                src.len(),
            )
        };

        dst.copy_from_slice(src);
    }

    unsafe {
        asm!("fence.i");
    }
}

pub fn init_app_cx(app_id: usize) -> usize {
    assert!(app_id < MAX_APP_NUM);

    unsafe {
        let kernel_sp =
            core::ptr::addr_of_mut!(KERNEL_STACK)
                .cast::<KernelStack>()
                .add(app_id) as usize
                + KERNEL_STACK_SIZE;

        let user_sp =
            core::ptr::addr_of_mut!(USER_STACK)
                .cast::<UserStack>()
                .add(app_id) as usize
                + USER_STACK_SIZE;

        let trap_cx_ptr = (
            kernel_sp
            - core::mem::size_of::<TrapContext>()
        ) as *mut TrapContext;

        trap_cx_ptr.write(
            TrapContext::app_init_context(
                get_base_i(app_id),
                user_sp,
            )
        );

        let task_cx_ptr = (
            trap_cx_ptr as usize
            - core::mem::size_of::<TaskContext>()
        ) as *mut TaskContext;

        task_cx_ptr.write(TaskContext::goto_restore());

        task_cx_ptr as usize
    }
}
