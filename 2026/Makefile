DAYS := $(shell seq 1 12)

.PHONY: all $(DAYS) lint format test input

all: $(DAYS)

$(DAYS):
	@cargo solve $@

lint:
	@cargo clippy

format:
	@cargo fmt

test:
	@cargo test

input:
	@../tools/downloadInput.sh
