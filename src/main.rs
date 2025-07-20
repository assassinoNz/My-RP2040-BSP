#![no_std]
#![no_main]

mod addresses;
mod structs;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
#[link_section = ".xip.boot2"]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

#[no_mangle]
#[link_section = ".xip.vector_table"]
pub static VECTOR_TABLE: crate::structs::xip::VectorTable = crate::structs::xip::VectorTable {
    SP: crate::structs::xip::Vector {
        addr: crate::addresses::sram::SRAM_END,
    },
    RESET: crate::structs::xip::Vector {
        handler: crate::reset,
    },
    NMI: crate::structs::xip::Vector { handler: crate::default_irq_handler },
    HARD_FAULT: crate::structs::xip::Vector { addr: 0 },
    Res0: crate::structs::xip::Vector { addr: 0 },
    Res1: crate::structs::xip::Vector { addr: 0 },
    Res2: crate::structs::xip::Vector { addr: 0 },
    Res3: crate::structs::xip::Vector { addr: 0 },
    Res4: crate::structs::xip::Vector { addr: 0 },
    Res5: crate::structs::xip::Vector { addr: 0 },
    Res6: crate::structs::xip::Vector { addr: 0 },
    SV_CALL: crate::structs::xip::Vector { addr: 0 },
    Res7: crate::structs::xip::Vector { addr: 0 },
    Res8: crate::structs::xip::Vector { addr: 0 },
    PEND_SV: crate::structs::xip::Vector { addr: 0 },
    SYS_TICK: crate::structs::xip::Vector { addr: 0 },
    TIMER_IRQ_0: crate::structs::xip::Vector { addr: 0 },
    TIMER_IRQ_1: crate::structs::xip::Vector { addr: 0 },
    TIMER_IRQ_2: crate::structs::xip::Vector { addr: 0 },
    TIMER_IRQ_3: crate::structs::xip::Vector { addr: 0 },
    PWM_IRQ_WRAP: crate::structs::xip::Vector { addr: 0 },
    USBCTRL_IRQ: crate::structs::xip::Vector { addr: 0 },
    XIP_IRQ: crate::structs::xip::Vector { addr: 0 },
    PIO0_IRQ_0: crate::structs::xip::Vector { addr: 0 },
    PIO0_IRQ_1: crate::structs::xip::Vector { addr: 0 },
    PIO1_IRQ_0: crate::structs::xip::Vector { addr: 0 },
    PIO1_IRQ_1: crate::structs::xip::Vector { addr: 0 },
    DMA_IRQ_0: crate::structs::xip::Vector { addr: 0 },
    DMA_IRQ_1: crate::structs::xip::Vector { addr: 0 },
    IO_IRQ_BANK0: crate::structs::xip::Vector { addr: 0 },
    IO_IRQ_QSPI: crate::structs::xip::Vector { addr: 0 },
    SIO_IRQ_PROC0: crate::structs::xip::Vector { addr: 0 },
    SIO_IRQ_PROC1: crate::structs::xip::Vector { addr: 0 },
    CLOCKS_IRQ: crate::structs::xip::Vector { addr: 0 },
    SPI0_IRQ: crate::structs::xip::Vector { addr: 0 },
    SPI1_IRQ: crate::structs::xip::Vector { addr: 0 },
    UART0_IRQ: crate::structs::xip::Vector { addr: 0 },
    UART1_IRQ: crate::structs::xip::Vector { addr: 0 },
    ADC_IRQ_FIFO: crate::structs::xip::Vector { addr: 0 },
    I2C0_IRQ: crate::structs::xip::Vector { addr: 0 },
    I2C1_IRQ: crate::structs::xip::Vector { addr: 0 },
    RTC_IRQ: crate::structs::xip::Vector { addr: 0 },
    SW0_IRQ: crate::structs::xip::Vector { addr: 0 },
    SW1_IRQ: crate::structs::xip::Vector { addr: 0 },
    SW2_IRQ: crate::structs::xip::Vector { addr: 0 },
    SW3_IRQ: crate::structs::xip::Vector { addr: 0 },
    SW4_IRQ: crate::structs::xip::Vector { addr: 0 },
    SW5_IRQ: crate::structs::xip::Vector { addr: 0 },
};

fn default_irq_handler() -> ! {
    loop {}
}

unsafe fn reset() -> ! {
    // rtt_target::rtt_init_print!();

    let RESET = (addresses::apb_peripherals::RESETS_BASE + 0x000u32) as *mut u32;
    let GPIO_OUT_SET = (addresses::ioport_peripherals::SIO_BASE + 0x014u32) as *mut u32;
    let GPIO_OUT_CLR = (addresses::ioport_peripherals::SIO_BASE + 0x018u32) as *mut u32;
    let GPIO_OE_SET = (addresses::ioport_peripherals::SIO_BASE + 0x024u32) as *mut u32;
    let GPIO25_CTRL = (addresses::apb_peripherals::IO_BANK0_BASE + 0x0cc) as *mut u32;

    *RESET &= 1u32 << 8 & 1u32 << 5;
    *GPIO25_CTRL = 5u32;
    *GPIO_OE_SET |= 1u32 << 25;

    loop {
        *GPIO_OUT_SET = 1u32 << 25;

        for _i in 0..100000 {
            cortex_m::asm::nop();
        }

        *GPIO_OUT_CLR = 1u32 << 25;

        for _i in 0..100000 {
            cortex_m::asm::nop();
        }

        // rtt_target::rprintln!("Hello World!");
    }
}