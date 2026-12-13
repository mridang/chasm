.PHONY: docs clean

# Builds the wasm bindings, writes their TypeScript declarations, and renders the
# TypeDoc HTML that the docs workflow uploads and breakdance compares.
docs:
	cargo build -p chasm-wasm --target wasm32-unknown-unknown
	mkdir -p build/wasm build/docs
	wasm-bindgen --target bundler --typescript --out-dir build/wasm target/wasm32-unknown-unknown/debug/chasm_wasm.wasm
	npx --yes typedoc@0.28.20 --entryPointStrategy resolve --skipErrorChecking --out build/docs build/wasm/chasm_wasm.d.ts

# Lists git-ignored paths, and removes them only when DELETE=1 is set.
# Paths marked clean=keep in .gitattributes are never removed.
clean:
	git ls-files --others --ignored --exclude-standard --directory | sed 's:/$$::' | while IFS= read -r path; do \
		if git check-attr --all -- "$$path" | grep -q ': clean: keep$$'; then \
			echo "keep $$path"; \
		elif [ "$(DELETE)" = 1 ]; then \
			echo "remove $$path"; rm -rf -- "$$path"; \
		else \
			echo "would remove $$path"; \
		fi; \
	done
