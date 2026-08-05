.PHONY: all build test clean build-contracts build-cli build-sdk install-rust install-wasm-target release

all: build test

install-rust:
	@which rustc > /dev/null 2>&1 || (echo "Installing Rust..." && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y)

# Soroban SDK 27 requires the wasm32v1-none target (Rust 1.84+),
# NOT wasm32-unknown-unknown (which enables unsupported features on 1.82+).
install-wasm-target:
	@rustup target list --installed | grep -q wasm32v1-none || rustup target add wasm32v1-none

build: install-wasm-target build-contracts build-cli

# Build all Soroban contracts to WASM (release, size-optimized via workspace profile)
build-contracts:
	cargo build --release --target wasm32v1-none \
		-p rwa-token -p compliance -p investor-registry -p dividend -p identity-verifier

build-cli:
	cargo build -p rwa-cli --release

build-sdk:
	cd sdk && npm install && npm run build

test:
	cargo test

test-contracts:
	cargo test -p rwa-token -p compliance -p investor-registry -p dividend -p identity-verifier

clean:
	cargo clean
	rm -rf sdk/dist sdk/node_modules

release: build test
	@echo "✅ Release build complete"
	@echo "  Contract WASM files:"
	@ls -la target/wasm32v1-none/release/*.wasm 2>/dev/null || echo "  (no wasm targets configured)"
	@echo "  CLI binary: target/release/rwa-cli"
