#![no_main]
#![no_std]

use core::panic::PanicInfo;
use core::time::Duration;
use uefi::prelude::*;
use uefi::println;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("lightloader-rs: panic: {}", info.message());

    loop {
        core::hint::spin_loop();
    }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    println!("hello world");

    boot::stall(Duration::from_secs(5));

    Status::SUCCESS
}
