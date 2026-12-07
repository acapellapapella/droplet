DEST = $(HOME)/.local/bin
BIN = target/release/droplet

$(BIN): Cargo.toml Cargo.lock $(wildcard src/*)
	cargo build --release

install: $(BIN)
	install -Dm755 $(BIN) $(DEST)/droplet

test:
	cargo test

clean:
	cargo clean

.PHONY: install test clean
