MEMORY {
    ROM                  : ORIGIN = 0x00000000, LENGTH = 0x4000         /* 16KB ROM */
    XIP                  : ORIGIN = 0x10000000, LENGTH = 0x1000000      /* 16MB XIP Flash */
    SRAM                 : ORIGIN = 0x20000000, LENGTH = 0x42000        /* 264KB SRAM */
    APB_PERIPHERALS      : ORIGIN = 0x40000000, LENGTH = 0x6c000
    AHB_LITE_PERIPHERALS : ORIGIN = 0x50000000, LENGTH = 0x400000
    IOPORT_REGISTERS     : ORIGIN = 0xd0000000, LENGTH = 0x17c
    CORTEXM0_REGISTERS   : ORIGIN = 0xe0000000, LENGTH = 0xeda0
}

SECTIONS {
    /* 
        The .xip section starts with 2 main sections
        1. BOOT2 bootloader
        2. Vector table
    */

    .xip.boot2 ORIGIN(XIP) : {
        KEEP(*(.xip.boot2));                                            /* Keep everything related to .xip.boot2 even if they are not used */
    } > XIP                                                             /* This section must be inserted to XIP area */

    .xip.vector_table : AT(ORIGIN(XIP) + SIZEOF(.xip.boot2)) {
        KEEP(*(.xip.vector_table));                                     /* Keep everything related to .xip.vector_table even if they are not used */
    } > XIP                                                             /* This section must be inserted to XIP area */
}