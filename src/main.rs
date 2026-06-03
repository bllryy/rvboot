#![no_std]
#![no_main]

use core::panic::PanicInfo;

// QEMU virt UART0 base address
const UART0: *mut u8 = 0x1000_0000 as *mut u8;

fn uart_write_byte(b: u8) {
    unsafe { UART0.write_volatile(b) }
}

fn uart_print(s: &str) {
    for b in s.bytes() {
        uart_write_byte(b);
    }
}

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.boot")]
pub extern "C" fn _start() -> ! {
    uart_print("rvboot: alive\n");
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    uart_print("PANIC\n");
    loop {}
}
