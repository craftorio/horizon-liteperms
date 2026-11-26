# Checks of the mod. The native build is the release workflow's.
.PHONY: hooks check
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test
