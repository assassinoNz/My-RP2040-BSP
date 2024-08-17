MEMORY {
    BOOT2 : ORIGIN = 0x10000000, LENGTH = 0x100
    FLASH : ORIGIN = 0x10000100, LENGTH = 2048K - 0x100
    RAM   : ORIGIN = 0x20000000, LENGTH = 264K
}

SECTIONS {
    /* .boot2 section satrts at the begining of BOOT2 area */
    .boot2 ORIGIN(BOOT2) : {
        KEEP(*(.boot2)); /* Keep everything related to .boot2 even if they are not used */
    } > BOOT2 /* .boot2 section must be inserted to BOOT2 area */

    .vector_table ORIGIN(FLASH) : {
        /* 1. Initial Stack Pointer value. Recommended to point to end of RAM.
        * This can be done using either Rust or the linker
        * Currently, we are using Rust to place it (Check the Rust code)
        * If using the linker, the following line must be uncommented.
        */
        /* LONG(ORIGIN(RAM) + LENGTH(RAM)); */

        /* 2. Reset vector */
        KEEP(*(.vector_table));
    } > FLASH
}