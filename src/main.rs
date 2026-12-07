#![no_main]
#![no_std]

extern crate alloc;

mod logger;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    print_log!(logger::MessageType::Panic, "{}", info.message()); 

    if let Some(location) = info.location() {
        print_log!(logger::MessageType::Panic, "   at {}:{}:{}", location.file(), location.line(), location.column());
    }

    loop {
        core::hint::spin_loop();
    }
}

#[uefi::entry]
fn main() -> uefi::Status {
    uefi::helpers::init().unwrap();

    print_log!(logger::MessageType::Log, "hello world"); 
    panic!("hello");
}
