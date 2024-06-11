build:
	cargo build --release --verbose

run: build
	./target/release/revec

clean:
	cargo clean
