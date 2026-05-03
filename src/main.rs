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
#[link_section = ".boot2"]
pub static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

#[no_mangle]
#[link_section = ".vector_table"]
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

unsafe extern "C" {
    // .data symbols
    static mut _sram_data_start: u32;
    static mut _sram_data_end: u32;
    static _xip_data_start: u32;

    // .bss symbols
    static mut _sram_bss_start: u32;
    static mut _sram_bss_end: u32;
}

unsafe fn reset_core0() -> ! {
    //Copy value-initialized variables from XIP to SRAM
    let mut xip_data_start: *const u32 = &_xip_data_start;
    let mut sram_data_start: *mut u32 = &mut _sram_data_start;
    let sram_data_end: *const u32 = &mut _sram_data_end;

    while (sram_data_start as *const u32) < sram_data_end {
        core::ptr::write_volatile(sram_data_start, core::ptr::read_volatile(xip_data_start));
        sram_data_start = sram_data_start.add(1usize);
        xip_data_start = xip_data_start.add(1usize);
    }

    //Zero out zero-initialized variables in SRAM
    let mut sram_bss_start: *mut u32 = &mut _sram_bss_start;
    let sram_bss_end: *const u32 = &mut _sram_bss_end;

    while (sram_bss_start as *const u32) < sram_bss_end {
        core::ptr::write_volatile(sram_bss_start, 0);
        sram_bss_start = sram_bss_start.add(1);
    }

    main()
}

const ITERATIONS: u32 = 10000;
static mut SHARED_COUNTER_ZERO: u32 = 0;
static mut SHARED_COUNTER_INIT: u32 = 10;

unsafe fn main() -> ! {
    let ref p = pac::Peripherals::steal();

    //Enable peripherals
    let reset = p.RESETS.reset();
    reset.write(|w| {
        w.io_bank0().clear_bit();
        w.pads_bank0().clear_bit();
        w.io_qspi().clear_bit()
    });

    //Enable GPIOs
    for gpio_n in 11..=15 {
        into_push_pull(p, gpio_n);
    }

    //Enable Core1
    enable_core1(p);

    //Mutate shared counter
    for _ in 0..ITERATIONS {
        // Read-Modify-Write: This is NOT atomic
        let current = core::ptr::read_volatile(&SHARED_COUNTER_ZERO);
        core::ptr::write_volatile(&mut SHARED_COUNTER_ZERO, current + 1);

        // let current = core::ptr::read_volatile(&SHARED_COUNTER_INIT);
        // core::ptr::write_volatile(&mut SHARED_COUNTER_INIT, current + 1);
    }

    //Wait for Core1
    wait(10000);

    //Audit the result
    //If the data race occurred, SHARED_COUNTER will be less than 2,000_000
    if core::ptr::read_volatile(&SHARED_COUNTER_ZERO) < (ITERATIONS * 2) {
        //Light up error LED
        into_push_pull(p, 25);
        p.SIO.gpio_out_set().write(|w| w.gpio_out_set().bits(1 << 25));
    }

    loop {
        blink_once(p, 11, 10000);
    }
}

unsafe fn reset_core1() -> ! {
    let ref p = pac::Peripherals::steal();

    //Mutate shared counter
    for _ in 0..ITERATIONS {
        let current = core::ptr::read_volatile(&SHARED_COUNTER_ZERO);
        core::ptr::write_volatile(&mut SHARED_COUNTER_ZERO, current + 1);
    }

    loop {
        blink_once(p,  12,10000);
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

unsafe fn blink_once(p: &Peripherals, gpio_n: u32, wait_cycles: u32) {
    let gpio_out_set = p.SIO.gpio_out_set();
    let gpio_out_clr = p.SIO.gpio_out_clr();

    gpio_out_set.write(|w| w.gpio_out_set().bits(1u32 << gpio_n));
    wait(wait_cycles);

    gpio_out_clr.write(|w| w.gpio_out_clr().bits(1u32 << gpio_n));
    wait(wait_cycles);
}

unsafe fn wait(cycle_count: u32) {
    for _ in 0..cycle_count { core::arch::asm!("nop"); }
}