# Checks of the mod and of liteperms-sync. The WebAssembly build is the release workflow's (or
# craftorio-launcher's `make horizon-mods`).
.PHONY: hooks check
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	cd sync && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
