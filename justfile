# Install oxdown locally
install:
    cargo install --path .

# Run clippy linter
lint:
    cargo clippy

# Build the project
build:
    cargo build

# Build the project in release mode
build-release:
    cargo build --release

# Run the project
run OXDOWN_CONFIG="":
    cargo run -- {{OXDOWN_CONFIG}}

# Run the project, rebuilding the site when files change
watch OXDOWN_CONFIG="":
    cargo run -- --watch {{OXDOWN_CONFIG}}

# Lint, then build
check: lint build

# Clean build artifacts
clean:
    cargo clean

# Serve the generated site, rebuilding it when files change
serve OXDOWN_CONFIG="":
    cargo run -- --watch --serve {{OXDOWN_CONFIG}}
