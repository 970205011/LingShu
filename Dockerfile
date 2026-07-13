# ─── Stage 1: Build ───────────────────────────────────────────────────────────
FROM rust:1-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    cmake \
    ninja-build \
    golang-go \
    clang \
    libclang-dev \
    git \
    make \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Cache dependency compilation — copy manifests first
COPY Cargo.toml Cargo.lock ./

# Copy all crate manifests for dependency resolution
COPY crates/lingshu-command-catalog/Cargo.toml crates/lingshu-command-catalog/
COPY crates/lingshu-types/Cargo.toml           crates/lingshu-types/
COPY crates/lingshu-security/Cargo.toml        crates/lingshu-security/
COPY crates/lingshu-state/Cargo.toml           crates/lingshu-state/
COPY crates/lingshu-plugins/Cargo.toml         crates/lingshu-plugins/
COPY crates/lingshu-cron/Cargo.toml            crates/lingshu-cron/
COPY crates/lingshu-lsp/Cargo.toml             crates/lingshu-lsp/
COPY crates/lingshu-tools/Cargo.toml           crates/lingshu-tools/
COPY crates/lingshu-core/Cargo.toml            crates/lingshu-core/
COPY crates/lingshu-cli/Cargo.toml             crates/lingshu-cli/
COPY crates/lingshu-gateway/Cargo.toml         crates/lingshu-gateway/
COPY crates/lingshu-acp/Cargo.toml             crates/lingshu-acp/
COPY crates/lingshu-migrate/Cargo.toml         crates/lingshu-migrate/
COPY crates/lingshu-sdk-core/Cargo.toml        crates/lingshu-sdk-core/
COPY crates/lingshu-sdk-macros/Cargo.toml      crates/lingshu-sdk-macros/
COPY crates/lingshu-sdk/Cargo.toml             crates/lingshu-sdk/
COPY sdks/python/Cargo.toml                     sdks/python/
COPY sdks/nodejs-native/Cargo.toml              sdks/nodejs-native/

# Dummy build to cache dependencies
RUN for dir in crates/*/ sdks/python/ sdks/nodejs-native/; do \
      mkdir -p "$dir/src"; \
      name=$(basename "$dir"); \
      if [ "$name" = "lingshu-cli" ]; then \
        echo 'fn main() {}' > "$dir/src/main.rs"; \
      else \
        echo '' > "$dir/src/lib.rs"; \
      fi; \
    done \
    && cargo build --release -p lingshu-cli 2>/dev/null || true \
    && rm -rf crates/*/src sdks/python/src sdks/nodejs-native/src

# Copy real source and rebuild
COPY crates/ crates/
COPY skills/ skills/
COPY sdks/python/ sdks/python/
COPY sdks/nodejs-native/ sdks/nodejs-native/
RUN find crates/ sdks/python/ sdks/nodejs-native/ -name '*.rs' -exec touch {} + \
    && cargo build --release -p lingshu-cli

# ─── Stage 2: Runtime ─────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -s /bin/false -d /home/lingshu -m lingshu

COPY --from=builder /build/target/release/lingshu /usr/local/bin/lingshu

# Create data directory for config/state
RUN mkdir -p /home/lingshu/.lingshu && chown -R lingshu:lingshu /home/lingshu

USER lingshu
WORKDIR /home/lingshu

# Gateway default port
EXPOSE 8642

ENTRYPOINT ["/usr/local/bin/lingshu"]
CMD ["gateway", "start", "--foreground"]
