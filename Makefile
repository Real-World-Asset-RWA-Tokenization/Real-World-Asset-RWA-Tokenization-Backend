.PHONY: all build test clean build-contracts build-cli build-sdk install-rust

all: build test

install-rust:
	@which rustc > /dev/null 2>&1 || (echo "Installing Rust..." && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y)

build: build-contracts build-cli

build-contracts:
	cd contracts/rwa-token && cargo build --release
	cd contracts/compliance && cargo build --release
	cd contracts/investor-registry && cargo build --release
	cd contracts/dividend && cargo build --release

build-cli:
	cargo build -p rwa-cli --release

build-sdk:
	cd sdk && npm install && npm run build

test:
	cargo test

test-contracts:
	cargo test -p rwa-token
	cargo test -p compliance
	cargo test -p investor-registry
	cargo test -p dividend

clean:
	cargo clean
	rm -rf sdk/dist sdk/node_modules

release: build test
	@echo "✅ Release build complete"
	@echo "  Contract WASM files:"
	@ls -la target/wasm32-unknown-unknown/release/*.wasm 2>/dev/null || echo "  (no wasm targets configured)"
	@echo "  CLI binary: target/release/rwa-cli"
