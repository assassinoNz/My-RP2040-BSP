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
        NOTE:
        The XIP is always read-only.
        The only difference from ROM is that it allows executing instructions without copying to SRAM.
    */
    .xip ORIGIN(XIP) : {
        .xip.boot2 = .;
        KEEP(*(.boot2));                          /* Keep everything related to .xip.boot2 even if they are not used. */
        . = ALIGN(4);

        .xip.vector_table = .;
        KEEP(*(.vector_table));                   /* Keep everything related to .xip.vector_table even if they are not used. */
        . = ALIGN(4);

        .xip.text = .;
        *(.text*)                                 /* .text is instructions. It is okay to eliminate unused instructions. */
        . = ALIGN(4);

        .xip.rodata = .;
        *(.rodata*)                               /* .rodata is read-only data. It is okay to eliminate unused read-only data. */
        . = ALIGN(4);

        _xip_data_start = LOADADDR(.data);        /* Create a custom symbol from the linker for us to target start of .data in XIP from Rust */
    } > XIP                                       /* These section must be inserted to XIP area. */

    /* 
        NOTE
        .data contains static mut COUNTER: i32 = 10; like value-initialized declarations.
        Since they have an initial value other than 0, they must be inside the XIP section. If not inside XIP, the value is lost after power loss.
        But if we ever need to write to them, they must be inside the SRAM section.
        To handle this discrepancy, following procedure must be followed.

        1. Store the value in XIP.
        2. But tell Rust to read and write them from SRAM by telling linker to assign an SRAM address for each declaration.
        3. Before any other code runs, at the beginning of the reset routine, make sure Rust copies the initial value of each declaration from XIP to its corresponding SRAM location.
    */
    .data : {
        .sram.data = .;

        _sram_data_start = .;                           /* Create a custom symbol from the linker for us to target start of .data in SRAM from Rust */
        *(.data*)
        . = ALIGN(4);

        _sram_data_end = .;                             /* Create a custom symbol from the linker for us to target end of .data in SRAM from Rust */
    } > SRAM AT > XIP                                   /* Place the section in XIP but assign SRAM addresses */

    /* 
        NOTE
        .bss contains static mut COUNTER: i32 = 0; like zero-initialized declarations.
        Since they have an initial value of 0, we don't want to waste binary space by storing zeros. So we are not putting them in XIP section.
        But if we ever need to write to them, they must be inside the SRAM section.
        To handle this discrepancy, following procedure must be followed.

        1. Tell Rust to read and write them from SRAM by telling linker to assign an SRAM address for each declaration.
        2. Before any other code runs, at the beginning of the reset routine, make sure Rust places zero for each declaration in its corresponding SRAM location.
    */
    .bss : {
        .sram.bss = .;

        _sram_bss_start = .;                           /* Create a custom symbol from the linker for us to target start of .bss in SRAM from Rust */
        *(.bss*)
        . = ALIGN(4);

        _sram_bss_end = .;                             /* Create a custom symbol from the linker for us to target start of .bss in SRAM from Rust */
        
    } > SRAM
}