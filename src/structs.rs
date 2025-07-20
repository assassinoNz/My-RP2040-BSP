struct Register(*const u32);

impl Register {
    pub fn set(&self, bit: u8) {
        unsafe {
            let value_ptr = self.0 as *mut u32;
            *value_ptr |= 1 << bit;
        }
    }
}

pub mod rom {}

pub mod xip {
    #[repr(C)]
    pub union Vector {
        pub handler: unsafe fn() -> !,
        pub addr: u32,
    }

    impl Default for Vector {
        fn default() -> Self {
            Self { handler: crate::default_irq_handler }
        }
    }

    #[repr(C)]
    pub struct VectorTable {
        pub SP: Vector,
        pub RESET: Vector,
        pub NMI: Vector,
        pub HARD_FAULT: Vector,
        pub Res0: Vector,
        pub Res1: Vector,
        pub Res2: Vector,
        pub Res3: Vector,
        pub Res4: Vector,
        pub Res5: Vector,
        pub Res6: Vector,
        pub SV_CALL: Vector,
        pub Res7: Vector,
        pub Res8: Vector,
        pub PEND_SV: Vector,
        pub SYS_TICK: Vector,
        pub TIMER_IRQ_0: Vector,
        pub TIMER_IRQ_1: Vector,
        pub TIMER_IRQ_2: Vector,
        pub TIMER_IRQ_3: Vector,
        pub PWM_IRQ_WRAP: Vector,
        pub USBCTRL_IRQ: Vector,
        pub XIP_IRQ: Vector,
        pub PIO0_IRQ_0: Vector,
        pub PIO0_IRQ_1: Vector,
        pub PIO1_IRQ_0: Vector,
        pub PIO1_IRQ_1: Vector,
        pub DMA_IRQ_0: Vector,
        pub DMA_IRQ_1: Vector,
        pub IO_IRQ_BANK0: Vector,
        pub IO_IRQ_QSPI: Vector,
        pub SIO_IRQ_PROC0: Vector,
        pub SIO_IRQ_PROC1: Vector,
        pub CLOCKS_IRQ: Vector,
        pub SPI0_IRQ: Vector,
        pub SPI1_IRQ: Vector,
        pub UART0_IRQ: Vector,
        pub UART1_IRQ: Vector,
        pub ADC_IRQ_FIFO: Vector,
        pub I2C0_IRQ: Vector,
        pub I2C1_IRQ: Vector,
        pub RTC_IRQ: Vector,
        pub SW0_IRQ: Vector,
        pub SW1_IRQ: Vector,
        pub SW2_IRQ: Vector,
        pub SW3_IRQ: Vector,
        pub SW4_IRQ: Vector,
        pub SW5_IRQ: Vector,
    }
}

pub mod sram {}

pub mod apb_peripherals {
    pub mod sysinfo {
        #[repr(C)]
        pub struct RegisterBlock {
            pub CHIP_ID: crate::structs::Register,
            pub PLATFORM: crate::structs::Register,
            RES0: crate::structs::Register,
            RES1: crate::structs::Register,
            RES2: crate::structs::Register,
            RES3: crate::structs::Register,
            RES4: crate::structs::Register,
            RES5: crate::structs::Register,
            RES6: crate::structs::Register,
            RES7: crate::structs::Register,
            RES8: crate::structs::Register,
            RES9: crate::structs::Register,
            RES10: crate::structs::Register,
            RES11: crate::structs::Register,
            RES12: crate::structs::Register,
            RES13: crate::structs::Register,
            pub GITREF_RP2040: crate::structs::Register,
        }

        pub struct SysInfo(pub core::marker::PhantomData<*const RegisterBlock>);

        impl SysInfo {
            pub const PTR: *const RegisterBlock =
                crate::addresses::apb_peripherals::SYSINFO_BASE as *const _;
        }

        impl core::ops::Deref for SysInfo {
            type Target = RegisterBlock;

            fn deref(self: &SysInfo) -> &Self::Target {
                unsafe { &*Self::PTR }
            }
        }
    }

    pub mod syscfg {
        #[repr(C)]
        pub struct RegisterBlock {
            pub PROC0_NMI_MASK: crate::structs::Register,
            pub PROC1_NMI_MASK: crate::structs::Register,
            pub PROC_CONFIG: crate::structs::Register,
            pub PROC_IN_SYNC_BYPASS: crate::structs::Register,
            pub PROC_IN_SYNC_BYPASS_HI: crate::structs::Register,
            pub DBGFORCE: crate::structs::Register,
            pub MEMPOWERDOWN: crate::structs::Register,
        }

        pub struct SysCfg(pub core::marker::PhantomData<*const RegisterBlock>);

        impl SysCfg {
            pub const PTR: *const RegisterBlock =
                crate::addresses::apb_peripherals::SYSCFG_BASE as *const _;
        }

        impl core::ops::Deref for SysCfg {
            type Target = RegisterBlock;

            fn deref(self: &SysCfg) -> &Self::Target {
                unsafe { &*Self::PTR }
            }
        }
    }

    pub mod clocks {
        #[repr(C)]
        pub struct RegisterBlock {
            pub CLK_GPOUT0_CTRL: crate::structs::Register,
            pub CLK_GPOUT0_DIV: crate::structs::Register,
            pub CLK_GPOUT0_SELECTED: crate::structs::Register,
            pub CLK_GPOUT1_CTRL: crate::structs::Register,
            pub CLK_GPOUT1_DIV: crate::structs::Register,
            pub CLK_GPOUT1_SELECTED: crate::structs::Register,
            pub CLK_GPOUT2_CTRL: crate::structs::Register,
            pub CLK_GPOUT2_DIV: crate::structs::Register,
            pub CLK_GPOUT2_SELECTED: crate::structs::Register,
            pub CLK_GPOUT3_CTRL: crate::structs::Register,
            pub CLK_GPOUT3_DIV: crate::structs::Register,
            pub CLK_GPOUT3_SELECTED: crate::structs::Register,
            pub CLK_REF_CTRL: crate::structs::Register,
            pub CLK_REF_DIV: crate::structs::Register,
            pub CLK_REF_SELECTED: crate::structs::Register,
            pub CLK_SYS_CTRL: crate::structs::Register,
            pub CLK_SYS_DIV: crate::structs::Register,
            pub CLK_SYS_SELECTED: crate::structs::Register,
            pub CLK_PERI_CTRL: crate::structs::Register,
            pub CLK_PERI_SELECTED: crate::structs::Register,
            pub CLK_USB_CTRL: crate::structs::Register,
            pub CLK_USB_DIV: crate::structs::Register,
            pub CLK_USB_SELECTED: crate::structs::Register,
            pub CLK_ADC_CTRL: crate::structs::Register,
            pub CLK_ADC_DIV: crate::structs::Register,
            pub CLK_ADC_SELECTED: crate::structs::Register,
            pub CLK_RTC_CTRL: crate::structs::Register,
            pub CLK_RTC_DIV: crate::structs::Register,
            pub CLK_RTC_SELECTED: crate::structs::Register,
            pub CLK_SYS_RESUS_CTRL: crate::structs::Register,
            pub CLK_SYS_RESUS_STATUS: crate::structs::Register,
            pub FC0_REF_KHZ: crate::structs::Register,
            pub FC0_MIN_KHZ: crate::structs::Register,
            pub FC0_MAX_KHZ: crate::structs::Register,
            pub FC0_DELAY: crate::structs::Register,
            pub FC0_INTERVAL: crate::structs::Register,
            pub FC0_SRC: crate::structs::Register,
            pub FC0_STATUS: crate::structs::Register,
            pub FC0_RESULT: crate::structs::Register,
            pub WAKE_EN0: crate::structs::Register,
            pub WAKE_EN1: crate::structs::Register,
            pub SLEEP_EN0: crate::structs::Register,
            pub SLEEP_EN1: crate::structs::Register,
            pub ENABLED0: crate::structs::Register,
            pub ENABLED1: crate::structs::Register,
            pub INTR: crate::structs::Register,
            pub INTE: crate::structs::Register,
            pub INTF: crate::structs::Register,
            pub INTS: crate::structs::Register,
        }

        pub struct Clocks(pub core::marker::PhantomData<*const RegisterBlock>);

        impl Clocks {
            pub const PTR: *const RegisterBlock = crate::addresses::apb_peripherals::CLOCKS_BASE as *const _;
        }

        impl core::ops::Deref for Clocks {
            type Target = RegisterBlock;

            fn deref(self: &Clocks) -> &Self::Target {
                unsafe { &*Self::PTR }
            }
        }
    }

    pub mod resets {
        #[repr(C)]
        pub struct RegisterBlock {
            pub RESET: crate::structs::Register,
            pub WDSEL: crate::structs::Register,
            pub REST_DONE: crate::structs::Register,
        }

        pub struct Resets(pub core::marker::PhantomData<*const RegisterBlock>);

        impl Resets {
            pub const PTR: *const RegisterBlock = crate::addresses::apb_peripherals::RESETS_BASE as *const _;
        }

        impl core::ops::Deref for Resets {
            type Target = RegisterBlock;

            fn deref(self: &Resets) -> &Self::Target {
                unsafe { &*Self::PTR }
            }
        }
    }

    #[repr(C)]
    pub struct Psm {}

    #[repr(C)]
    pub struct IoBank0 {}

    #[repr(C)]
    pub struct IoQspi {}

    #[repr(C)]
    pub struct PadsBank0 {}

    #[repr(C)]
    pub struct PadsQspi {}

    #[repr(C)]
    pub struct Xosc {}

    #[repr(C)]
    pub struct PllSys {}

    #[repr(C)]
    pub struct PllUsb {}

    #[repr(C)]
    pub struct Busctrl {}

    #[repr(C)]
    pub struct Uart0 {}

    #[repr(C)]
    pub struct Uart1 {}

    #[repr(C)]
    pub struct Spi0 {}

    #[repr(C)]
    pub struct Spi1 {}

    #[repr(C)]
    pub struct I2c0 {}

    #[repr(C)]
    pub struct I2c1 {}

    #[repr(C)]
    pub struct Adc {}

    #[repr(C)]
    pub struct Pwm {}

    #[repr(C)]
    pub struct Timer {}

    #[repr(C)]
    pub struct Watchdog {}

    #[repr(C)]
    pub struct Rtc {}

    #[repr(C)]
    pub struct Rosc {}

    #[repr(C)]
    pub struct VregAndChipReset {}

    #[repr(C)]
    pub struct Tbman {}
}
