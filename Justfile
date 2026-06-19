setup:
	#!/bin/sh
	ln -sf libyarts.so rust/target/debug/yarts.so
	#ln -sf libyarts.so rust/target/release/yarts.so

build:
	cd rust && cargo build && cd ..

build-release:
	cd rust ; cargo build --release ; cd ..

run LOG="yarts=info,pyarts=debug": build
	#!/bin/sh
	set -ue
	export RUST_LOG={{LOG}}
	export RUST_BACKTRACE=1
	uv run rsmain.py

