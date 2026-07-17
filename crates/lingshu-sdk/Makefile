MODEL ?= ollama/gemma4:latest
OLLAMA_BASE ?= http://localhost:11434

.PHONY: help basic full batch e2e

help:
	@echo "Targets: basic, full, batch, e2e"

basic:
	cargo run --example basic_usage -p lingshu-sdk

full:
	cargo run --example full_conversation -p lingshu-sdk

batch:
	cargo run --example batch_processing -p lingshu-sdk

e2e:
	ANTHROPIC_BASE_URL=$(OLLAMA_BASE) ANTHROPIC_AUTH_TOKEN=ollama cargo run --example e2e_smoke -p lingshu-sdk
