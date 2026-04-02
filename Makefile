.PHONY: help dev api web test lint clean fixtures

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

# ─── Development ──────────────────────────────────────────────────────────────

dev: ## Start API + frontend in parallel (requires concurrently: npm i -g concurrently)
	@echo "Starting txguard-api on :3001 and Next.js on :3000"
	concurrently \
	  --names "API,WEB" \
	  --prefix-colors "cyan,magenta" \
	  "cargo run -p txguard-api" \
	  "cd apps/web && npm run dev"

api: ## Start only the Rust API server
	PORT=3001 cargo run -p txguard-api

api-release: ## Start API in release mode
	PORT=3001 cargo run --release -p txguard-api

web: ## Start only the Next.js frontend
	cd apps/web && npm run dev

# ─── Tests ────────────────────────────────────────────────────────────────────

test: ## Run all Rust tests
	cargo test

test-core: ## Run txguard-core tests only (fast)
	cargo test -p txguard-core

test-verbose: ## Run tests with output
	cargo test -- --nocapture

# ─── Code Quality ─────────────────────────────────────────────────────────────

lint: ## Run clippy + tsc
	cargo clippy --all-targets -- -D warnings
	cd apps/web && npm run type-check

fmt: ## Format Rust + TypeScript
	cargo fmt
	cd apps/web && npx prettier --write .

# ─── Setup ────────────────────────────────────────────────────────────────────

install-web: ## Install frontend dependencies
	cd apps/web && npm install

setup: install-web ## Full first-time setup
	@echo "Setup complete. Run 'make dev' to start."

# ─── Fixtures ─────────────────────────────────────────────────────────────────

fixtures: ## Generate test transaction fixtures (requires cargo-script)
	cargo script fixtures/gen_fixtures.rs

# ─── Build ────────────────────────────────────────────────────────────────────

build: ## Build everything (release)
	cargo build --release
	cd apps/web && npm run build

clean: ## Remove build artifacts
	cargo clean
	rm -rf apps/web/.next apps/web/node_modules

# ─── Demo ─────────────────────────────────────────────────────────────────────

demo: fixtures ## Quick smoke-test against running API
	@echo "Testing health endpoint..."
	curl -s http://localhost:3001/health | python3 -m json.tool
	@echo "\nAnalyzing suspicious fixture..."
	@curl -s -X POST http://localhost:3001/analyze \
	  -H "Content-Type: application/json" \
	  -d "{\"transaction\": \"$$(cat fixtures/suspicious_transfer.b64)\", \"simulate\": false}" \
	  | python3 -c "import sys,json; d=json.load(sys.stdin); \
	    print(f\"Score: {d['risk_report']['risk_score']}/100 ({d['risk_report']['severity'].upper()})\"); \
	    [print(f\"  ⚠  {w['code']}: {w['message'][:60]}...\") for w in d['risk_report']['warnings']]"
