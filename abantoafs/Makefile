TARGET = x86_64-unknown-none
KERNEL = target/$(TARGET)/release/abantofs_v24

.PHONY: all kernel build-bios build-uefi test clean

all: kernel build-bios

kernel:
	cargo build --release --target $(TARGET)

build-bios: kernel
	dd if=/dev/zero of=bios.img bs=512 count=65536
	dd if=$(KERNEL) of=bios.img bs=512 seek=1 conv=notrunc

run-bios-qemu: build-bios
	qemu-system-x86_64 -drive file=bios.img,format=raw -serial stdio -display none

test:
	cargo test --workspace

clean:
	cargo clean
	rm -f *.img
