# My BSP for RP2040

## Prerequisites
### 1. Picoprobe
Use a secondary Raspberry Pi Pico and flash it with pricoprbe firmware.

### 2. Visual Studio Code Extensions
- Debugger for probe-rs

## Installing Toolchain
### 1. Add rustup necessities
```bash
rustup target add thumbv6m-none-eabi;
rustup component add llvm-tools;
```

### 2. Install cargo-binutils
```bash
cargo install cargo-binutils;
```

### 3. Install probe-rs
- Make sure to update Linux udev rules
```bash
sudo apt install -y pkg-config libudev-dev cmake git;
cargo install probe-rs-tools --locked;
```

## Performing Common tasks
### 1. Flashing
Use tasks in the tasks.json

### 2. Debugging
Use tasks in the launch.json

## Useful Resources
### 1. Vector table
![](./etc/img/vector_table.svg)

## Notes
### 1. Preserving unused sections in the binary

> **TIP** : Use `(debug) elf: view section headers` and `(release) elf: view section headers` tasks to view the compiled section headers.

#### 1.1 Linker's KEEP() function

- When the `KEEP()` function is used by passing the section name as an argument, the section will be preserved in the binary. Otherwise, it will be removed if not used in the Rust code.

#### 1.2 Cargo's `#[no_mangle]` behavior

- In Cargo's debug mode (which is default), it is enough to have a `#[link_section = "{secion_name}"]` attribute for them to be preserved in the binary.


```rust
#[link_section = ".boot2"]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;
```

- In Cargo's release mode however, the additional `#[no_mangle]` attribute must be used for them to be preserved in the binary.

```rust
#[no_mangle]
#[link_section = ".boot2"]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;
```