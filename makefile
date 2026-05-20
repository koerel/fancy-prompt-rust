UNAME := $(shell uname)
steps := clean build

.PHONY: $(steps)

default: $(steps)

clean:
	rm target/* || true

build:
	if [ "$(UNAME)" = "Darwin" ]; then make macos; fi
	if [ "$(UNAME)" = "Linux" ]; then make linux; fi

macos:
	cargo build --release

linux:
	cargo build --release --target x86_64-unknown-linux-gnu

install:
	cp target/release/$(shell basename $(CURDIR)) /usr/local/bin
