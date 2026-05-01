#![no_std]
#![no_main]

use rp2040_pac::{self as pac, Peripherals};

mod addr;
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
pub static VECTOR_TABLE: structs::xip::VectorTable = structs::xip::VectorTable {
    SP: structs::xip::Vector {
        addr: addr::sram::SRAM_END,
    },
    RESET: structs::xip::Vector {
        handler: reset_core0,
    },
    NMI: Some(structs::xip::Vector {
        handler: default_irq_handler,
    }),
    HARD_FAULT: None,
    Res0: None,
    Res1: None,
    Res2: None,
    Res3: None,
    Res4: None,
    Res5: None,
    Res6: None,
    SV_CALL: None,
    Res7: None,
    Res8: None,
    PEND_SV: None,
    SYS_TICK: None,
    TIMER_IRQ_0: None,
    TIMER_IRQ_1: None,
    TIMER_IRQ_2: None,
    TIMER_IRQ_3: None,
    PWM_IRQ_WRAP: None,
    USBCTRL_IRQ: None,
    XIP_IRQ: None,
    PIO0_IRQ_0: None,
    PIO0_IRQ_1: None,
    PIO1_IRQ_0: None,
    PIO1_IRQ_1: None,
    DMA_IRQ_0: None,
    DMA_IRQ_1: None,
    IO_IRQ_BANK0: None,
    IO_IRQ_QSPI: None,
    SIO_IRQ_PROC0: None,
    SIO_IRQ_PROC1: None,
    CLOCKS_IRQ: None,
    SPI0_IRQ: None,
    SPI1_IRQ: None,
    UART0_IRQ: None,
    UART1_IRQ: None,
    ADC_IRQ_FIFO: None,
    I2C0_IRQ: None,
    I2C1_IRQ: None,
    RTC_IRQ: None,
    SW0_IRQ: None,
    SW1_IRQ: None,
    SW2_IRQ: None,
    SW3_IRQ: None,
    SW4_IRQ: None,
    SW5_IRQ: None,
};

unsafe fn default_irq_handler() -> ! {
    let ref p = pac::Peripherals::steal();

    loop {
        blink_once(p, 13, 100000)
    }
}

unsafe fn enable_core1(p: &Peripherals) {
    let fifo_st = p.SIO.fifo_st();
    let fifo_wr = p.SIO.fifo_wr();
    let fifo_rd = p.SIO.fifo_rd();

    //Drain FIFO
    while fifo_st.read().vld().bit_is_clear() {
        let _ = fifo_rd.read().bits();
    }

    let launch_step = |val: u32| {
        while fifo_st.read().rdy().bit_is_clear() {} // Wait until ready to write
        fifo_wr.write(|w| w.bits(val));

        core::arch::asm!("sev");

        while fifo_st.read().vld().bit_is_clear() {} // Wait for Core 1 to echo the value back
        if fifo_rd.read().bits() != val {
            blink_once(p, 11, 10000)
        }
    };

    //Perform Handshake
    launch_step(0u32);
    launch_step(0u32);
    launch_step(1u32);
    launch_step(&VECTOR_TABLE as *const _ as u32); // Vector Table
    launch_step(addr::sram::SRAM5_BASE); // Stack Pointer (top of stack)
    launch_step(reset_core1 as *const () as u32); // Entry Point
}

unsafe fn into_push_pull(p: &Peripherals, gpio_n: u32) {
    let gpio_n_ctrl = p.IO_BANK0.gpio(gpio_n as usize).gpio_ctrl();
    gpio_n_ctrl.write(|w| w.funcsel().sio()); //Hand over GPIO to SIO

    let gpio_oe_set = p.SIO.gpio_oe_set();
    gpio_oe_set.write(|w| w.gpio_oe_set().bits(1u32 << gpio_n)); //Configure GPIO as output
}

unsafe fn blink_once(p: &Peripherals, gpio_n: u32, duration: u32) {
    let gpio_out_set = p.SIO.gpio_out_set();
    let gpio_out_clr = p.SIO.gpio_out_clr();

    gpio_out_set.write(|w| w.gpio_out_set().bits(1u32 << gpio_n));

    for _i in 0..duration {
        core::arch::asm!("nop");
    }

    gpio_out_clr.write(|w| w.gpio_out_clr().bits(1u32 << gpio_n));

    for _i in 0..duration {
        core::arch::asm!("nop");
    }
}

unsafe fn reset_core0() -> ! {
    let ref p = pac::Peripherals::steal();

    let reset = p.RESETS.reset();
    // reset.write(|w| {
    //     w.io_bank0().clear_bit();
    //     w.pads_bank0().clear_bit()
    // });
    reset.write(|w| w.bits(0));

    for gpio_n in 11..=15 {
        into_push_pull(p, gpio_n);
    }

    enable_core1(p);

    into_push_pull(p, 25);
    loop {
        blink_once(p, 25, 100000);
    }
}

unsafe fn reset_core1() -> ! {
    let ref p = pac::Peripherals::steal();

    loop {
        blink_once(p,  15,10000);
    }
}
