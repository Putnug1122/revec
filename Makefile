build:
	cargo build --release

run: build
	./target/release/revec

clean:
	cargo clean
