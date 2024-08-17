# My BSP for RP2040

## Prerequisites


## Installing Toolchain
### 1. Add rustup necessities
```bash
rustup target add thumbv6m-none-eabi
rustup component add llvm-tools
```

### 2. Install cargo-binutils
```bash
cargo install cargo-binutils
```

### 3. Install Probe-rs
- Make sure to update Linux udev rules

## Useful Resources
### 1. Vector table
![](./etc/img/vector_table.svg)

## Notes
### 1. Preserving BOOT2 bytes, SP vector and RESET vector

> **TIP** : Use `elf: view section headers (debug)` and `elf: view section headers (release)` tasks to view the compiled section header table.

#### 1.1 Linker's KEEP() function

- When the `KEEP()` function is used by passing the section name as an argument, the section will be preserved in the binary. Otherwise, it will be removed.

#### 1.2 Cargo's `#[no_mangle]` behavior

- In Cargo's debug mode (which is default), it is enough to have a `#[link_section = "{secion_name}"]` attribute for them to be preserved in the binary.


```rust
#[link_section = ".boot2"]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

#[link_section = ".vector_table"]
static SP: u32 = address_map::sram::SRAM_END;

#[link_section = ".vector_table"]
static RESET: unsafe fn() -> ! = main;
```

- In Cargo's release mode however, the additional `#[no_mangle]` attribute must be used for them to be preserved in the binary.

```rust
#[no_mangle]
#[link_section = ".boot2"]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

#[no_mangle]
#[link_section = ".vector_table"]
static SP: u32 = address_map::sram::SRAM_END;

#[no_mangle]
#[link_section = ".vector_table"]
static RESET: unsafe fn() -> ! = main;
```