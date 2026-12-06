.PHONY: build run test clean

build:
	cargo build

run:
	cargo run -- run examples/hello.luma

test:
	cargo test

clean:
	cargo clean
