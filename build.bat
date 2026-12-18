@echo on

cargo +nightly build
cargo +nightly build --release
cargo +nightly build --profile profiling

cutechess
