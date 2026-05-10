# Default target
all: build optimize

# Build the WASM contract
build:
	cargo build --target wasm32-unknown-unknown --release

# Optimize the WASM for deployment
optimize: build
	soroban contract optimize \
		--wasm target/wasm32-unknown-unknown/release/liquidity_escrow.wasm \
		--wasm-out target/wasm32-unknown-unknown/release/liquidity_escrow.optimized.wasm

# Deploy to Testnet (requires CLI configuration and funded account)
deploy: optimize
	soroban contract deploy \
		--wasm target/wasm32-unknown-unknown/release/liquidity_escrow.optimized.wasm \
		--source alice \
		--network testnet

# Run tests
test:
	cargo test

.PHONY: all build optimize deploy test
