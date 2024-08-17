#![no_std]
#![no_main]

mod structs;
mod address_map;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

//Put the actual boot loader's bytes in the .boot2 section
#[no_mangle]
#[link_section = ".boot2"]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

//Put the SRAM_END memory location value as the 1st entry in the .vector_table
#[no_mangle]
#[link_section = ".vector_table"]
static SP: u32 = address_map::sram::SRAM_END;

//Put the pointer to the main() as the 2nd entry in the .vector_table
#[no_mangle]
#[link_section = ".vector_table"]
static RESET: unsafe fn() -> ! = main;

unsafe fn main() -> ! {
    let RESETS = (address_map::apb_peripherals::RESETS_BASE+0x0u32) as *mut u32;
    let GPIO_OUT_SET = (address_map::ioport_peripherals::SIO_BASE+0x014u32) as *mut u32;
    let GPIO_OUT_CLR = (address_map::ioport_peripherals::SIO_BASE+0x018u32) as *mut u32;
    let GPIO_OE_SET = (address_map::ioport_peripherals::SIO_BASE+0x024u32) as *mut u32;
    let GPIO25_CTRL = (address_map::apb_peripherals::IO_BANK0_BASE+0x0cc) as *mut u32;

    *RESETS &= 1u32<<8 & 1u32<<5;
    *GPIO25_CTRL = 5u32;
    *GPIO_OE_SET |= 1u32<<25;

    loop {
        *GPIO_OUT_SET = 1u32<<25;

        for _i in 0..100000 {
            cortex_m::asm::nop();
        }

        *GPIO_OUT_CLR = 1u32<<25;

        for _i in 0..100000 {
            cortex_m::asm::nop();
        }
    }
}
