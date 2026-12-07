# Base flags for fuzzing instrumentation
RUSTFLAGS_BASE:=
RUSTFLAGS_BASE+=-g
RUSTFLAGS_BASE+=-Cpasses=sancov-module
# rustc 1.99 (Agave's toolchain) segfaults in ModuleSummaryIndex.
# assign-guid is idempotent, so it is harmless on fixed toolchains
# and can be dropped once Agave moves to >=1.101.
RUSTFLAGS_BASE+=-Cpasses=assign-guid
RUSTFLAGS_BASE+=-Cllvm-args=-sanitizer-coverage-level=4
RUSTFLAGS_BASE+=-Cllvm-args=-sanitizer-coverage-pc-table
RUSTFLAGS_BASE+=-Cforce-frame-pointers=yes
RUSTFLAGS_BASE+=-Ctarget-feature=-crt-static

# 8-bit counter mode
RUSTFLAGS_8BIT:=$(RUSTFLAGS_BASE)
RUSTFLAGS_8BIT+=-Cllvm-args=-sanitizer-coverage-inline-8bit-counters

# PC guard mode
RUSTFLAGS_PCGUARD:=$(RUSTFLAGS_BASE)
RUSTFLAGS_PCGUARD+=-Cllvm-args=-sanitizer-coverage-trace-pc-guard

# Honggfuzz mode: PC guards and trace features
# - trace-pc-guard: per-edge function-call coverage (honggfuzz supervisor)
# - (CURRENTLY DISABLED) inline-8bit-counters: per-edge counter coverage (instrument8BitCountersCount)
# - trace-compares/divs/geps: value-profile feedback for comparison operands
# - stack-depth OMITTED: uses __sancov_lowest_stack with initial-exec TLS,
#   which sets DF_STATIC_TLS and crashes dlopen on glibc 2.34 (SIGFPE in
#   _dl_try_allocate_static_tls due to division by zero when the process
#   has no pre-existing static TLS alignment).
# Note: indirect-calls is enabled via level=4 in RUSTFLAGS_BASE
RUSTFLAGS_HFUZZ:=$(RUSTFLAGS_8BIT)
# RUSTFLAGS_HFUZZ+=-Cllvm-args=-sanitizer-coverage-inline-8bit-counters
RUSTFLAGS_HFUZZ+=-Cllvm-args=-sanitizer-coverage-trace-compares
RUSTFLAGS_HFUZZ+=-Cllvm-args=-sanitizer-coverage-trace-divs
RUSTFLAGS_HFUZZ+=-Cllvm-args=-sanitizer-coverage-trace-geps

RUSTFLAGS:=$(RUSTFLAGS_8BIT)

ifeq ($(ENABLE_COVERAGE),1)
RUSTFLAGS+=-Cinstrument-coverage
$(info "Coverage enabled")
endif

CARGO?=cargo

# Builds only the shared object.  Cargo does not run LTO when the Rust
# library is built in the same step.
BUILD:=$(CARGO) rustc --lib --crate-type cdylib

# Directory that holds one directory of fixtures per harness.
FIXTURES?=../fd-vectors

.PHONY: all clean conformance conformance_release shared_obj shared_obj_hfuzz shared_obj_pcguard shared_obj_cov shared_obj_inferno test test_vectors

all: shared_obj

conformance:
	$(BUILD) --target-dir target

conformance_release:
	$(BUILD) --release --target-dir target

shared_obj:
	RUSTFLAGS="$(RUSTFLAGS)" $(BUILD) --target x86_64-unknown-linux-gnu --release --target-dir target

shared_obj_hfuzz:
	RUSTFLAGS="$(RUSTFLAGS_HFUZZ)" $(BUILD) --target x86_64-unknown-linux-gnu --profile release-with-debug --target-dir target/hfuzz

shared_obj_pcguard:
	RUSTFLAGS="$(RUSTFLAGS_PCGUARD)" $(BUILD) --target x86_64-unknown-linux-gnu --release --target-dir target/pcguard

shared_obj_cov:
	RUSTFLAGS="$(RUSTFLAGS) -Cinstrument-coverage" $(BUILD) --target x86_64-unknown-linux-gnu --release \
	 --target-dir target/cov

	# to avoid conflicts when uploading as GH artifact
	cp target/cov/x86_64-unknown-linux-gnu/release/libagave_conformance.so target/x86_64-unknown-linux-gnu/release/libagave_conformance+cov.so

# Uninstrumented shared object for Inferno hardware coverage (no sancov).
INFERNO_RUSTFLAGS:=-g -Clink-dead-code -Cforce-frame-pointers=yes -Ctarget-feature=-crt-static
shared_obj_inferno:
	RUSTFLAGS="$(INFERNO_RUSTFLAGS)" $(BUILD) --target x86_64-unknown-linux-gnu --release --target-dir target/inferno
	mkdir -p target/x86_64-unknown-linux-gnu/release-inferno
	cp target/inferno/x86_64-unknown-linux-gnu/release/libagave_conformance.so target/x86_64-unknown-linux-gnu/release-inferno/libagave_conformance.so

test:
	$(CARGO) test --release -p agave-conformance -p solana-svm-conformance

# Runs every set, then fails if any set failed.
test_vectors:
	rc=0; \
	../ci/test-conformance.sh agave-conformance test_exec_block $(FIXTURES)/block || rc=1; \
	../ci/test-conformance.sh agave-conformance test_exec_cost $(FIXTURES)/cost || rc=1; \
	../ci/test-conformance.sh agave-conformance test_exec_gossip $(FIXTURES)/gossip || rc=1; \
	../ci/test-conformance.sh agave-conformance test_exec_shred $(FIXTURES)/shred || rc=1; \
	../ci/test-conformance.sh agave-conformance test_exec_txn $(FIXTURES)/txn || rc=1; \
	../ci/test-conformance.sh solana-svm-conformance test_exec_elf_loader $(FIXTURES)/elf_loader || rc=1; \
	../ci/test-conformance.sh solana-svm-conformance test_exec_instr $(FIXTURES)/instr || rc=1; \
	../ci/test-conformance.sh solana-svm-conformance test_exec_vm_serialization $(FIXTURES)/vm_serialization || rc=1; \
	../ci/test-conformance.sh solana-svm-conformance test_exec_vm_syscall $(FIXTURES)/syscall || rc=1; \
	exit $$rc

clean:
	rm -rf target
