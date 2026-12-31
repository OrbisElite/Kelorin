# ==========================================================================
# KELORIN / Build orchestration
#
# File     : Makefile
# Purpose  : Build and verify the language engine, reference, and preview
#            components.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

.PHONY: all clean test icons test-desktop test-reference test-selfhost test-native test-editor editor-package engine
CFLAGS ?= -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror
RUSTC ?= rustc
RUSTFLAGS ?= -C opt-level=3 -C codegen-units=1 -C overflow-checks=yes -D warnings
RUST_SOURCES = $(wildcard compiler/rust/*.rs) $(wildcard compiler/rust/templates/*) $(wildcard compiler/selfhost/*.kn)
REFERENCE_SOURCES = $(wildcard bootstrap/compiler/*.c) $(wildcard bootstrap/runtime/*.c)

all: engine build/kelorin-preview

engine: build/kelorin build/kelorinc

build/kelorin: $(RUST_SOURCES) Cargo.toml
	mkdir -p build
	$(RUSTC) --edition=2021 $(RUSTFLAGS) compiler/rust/main.rs -o $@

build/kelorinc: build/kelorin
	cp build/kelorin build/kelorinc

build/kelorin-preview: preview/main.c preview/thumbnail.c preview/thumbnail.h preview/icon_data.h
	mkdir -p build
	$(CC) $(CFLAGS) -o $@ preview/main.c preview/thumbnail.c

icons: build/KelorinDocument.ico build/KelorinDocument.icns

build/KelorinDocument.ico: integrations/resources/kelorin-document.ico
	mkdir -p build
	cp $< $@

build/KelorinDocument.icns: integrations/resources/kelorin-document.icns
	mkdir -p build
	cp $< $@

build/runtime-tests: $(RUST_SOURCES)
	mkdir -p build
	$(RUSTC) --edition=2021 $(RUSTFLAGS) --test compiler/rust/main.rs -o $@

build/kelorin-reference: $(REFERENCE_SOURCES) bootstrap/compiler/program.h bootstrap/runtime/value.h bootstrap/compiler/project.h
	mkdir -p build
	$(CC) $(CFLAGS) -o $@ $(REFERENCE_SOURCES)

build/reference-tests: bootstrap/tests/bytecode.c bootstrap/compiler/program.c bootstrap/compiler/program.h
	mkdir -p build
	$(CC) $(CFLAGS) -o $@ bootstrap/tests/bytecode.c bootstrap/compiler/program.c

test-reference: all build/kelorin-reference build/reference-tests
	./build/reference-tests
	sh tests/compatibility.sh

test: all build/runtime-tests
	sh tests/test_compiler.sh
	sh tests/conformance.sh
	sh tests/loops.sh
	sh tests/values.sh
	sh tests/floats.sh
	sh tests/modules.sh
	sh tests/data.sh
	sh tests/library.sh
	sh tests/standard-library.sh
	sh tests/io.sh
	sh tests/projects.sh
	sh tests/selfhost.sh
	sh tests/semantics.sh
	sh tests/ir.sh
	sh tests/backend.sh
	sh tests/kelorin-compiler.sh
	sh tests/compiler-generations.sh
	sh tests/native.sh
	sh tests/native-modules.sh
	sh tests/native-data.sh
	sh tests/native-values.sh
	sh tests/native-contract.sh
	sh tests/native-files.sh
	sh tests/native-diagnostics.sh
	sh tests/native-memory.sh
	sh tests/native-lifetime.sh
	sh tests/native-reuse.sh
	sh tests/native-network.sh
	sh tests/native-collector.sh
	sh tests/native-service-profile.sh
	sh tests/native-net.sh
	sh tests/native-generations.sh
	sh tests/tasks.sh
	KELORIN_TASKS_STRESS=1 sh tests/tasks.sh
	sh tests/tasks-collector.sh
	sh tests/tasks-network.sh
	sh tests/http-tasks.sh
	sh tests/tls.sh
	sh tests/https.sh
	sh tests/lsp.sh
	sh tests/navigate.sh
	sh tests/identity.sh
	sh tests/format.sh
	sh tests/lock-integrity.sh
	sh tests/packages.sh
	sh tests/publish-recovery.sh
	sh tests/diagnostics-aggregate.sh
	sh tests/check.sh
	sh tests/hardening-corpus.sh
	./build/runtime-tests
	sh tests/preview.sh
	sh tests/desktop-workflow.sh
	$(MAKE) test-editor

test-editor: engine
	sh tests/lsp-features.sh
	sh tests/editor.sh
	sh tests/editor-modal.sh
	sh tests/editor-support.sh

# The build script never replaces a package, so this target does it on purpose.
editor-package:
	rm -f "$(CURDIR)/Packages/Kelorin-Language.vsix"
	sh integrations/editors/build.sh "$(CURDIR)/Packages/Kelorin-Language.vsix"

test-selfhost: engine
	sh tests/compiler-generations.sh

test-native: engine
	sh tests/native.sh
	sh tests/native-modules.sh
	sh tests/native-data.sh
	sh tests/native-values.sh
	sh tests/native-contract.sh
	sh tests/native-files.sh
	sh tests/native-diagnostics.sh
	sh tests/native-memory.sh
	sh tests/native-lifetime.sh
	sh tests/native-reuse.sh
	sh tests/native-network.sh
	sh tests/native-collector.sh
	sh tests/native-service-profile.sh
	sh tests/native-net.sh
	sh tests/native-generations.sh
	sh tests/tasks.sh
	KELORIN_TASKS_STRESS=1 sh tests/tasks.sh
	sh tests/tasks-collector.sh
	sh tests/tasks-network.sh
	sh tests/http-tasks.sh
	sh tests/tls.sh
	sh tests/https.sh

test-desktop:
	sh tests/desktop-workflow.sh

clean:
	rm -f build/kelorin build/kelorinc build/kelorin-preview build/runtime-tests build/kelorin-reference build/reference-tests build/KelorinDocument.ico build/KelorinDocument.icns
