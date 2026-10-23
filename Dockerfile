# syntax=docker/dockerfile:1

# Debian release shared by the build and runtime images. Both must match so the
# `server` binary finds the glibc it was linked against (`rust:1` alone now
# tracks a newer Debian than `debian:bookworm-slim`).
# trixie, not bookworm: the prebuilt `dx` 0.7.10 that cargo-binstall downloads
# needs GLIBC_2.39 and bookworm ships 2.36 (`dx: ... GLIBC_2.39' not found`,
# first CI run, 23/10/2026). trixie has 2.41.
ARG DEBIAN=trixie

# Must match the `dioxus` version in Cargo.lock (0.7.10), otherwise `dx` and the
# library disagree on the bundle format.
ARG DX_VERSION=0.7.10

# ---------------------------------------------------------------------------
# Phase 1: dependency recipe
# ---------------------------------------------------------------------------
FROM rust:1-${DEBIAN} AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---------------------------------------------------------------------------
# Phase 2: build the server binary and the wasm client
# ---------------------------------------------------------------------------
FROM chef AS builder
ARG DX_VERSION

RUN rustup target add wasm32-unknown-unknown

# Cache the dependencies of both halves of the fullstack app: the native
# server (`server` feature) and the wasm client (`web` feature). Only re-run
# when Cargo.toml / Cargo.lock change.
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --no-default-features --features server --recipe-path recipe.json
RUN cargo chef cook --release --target wasm32-unknown-unknown --no-default-features --features web --recipe-path recipe.json

COPY . .

# Install `dx` (same version as the `dioxus` crate).
RUN curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
RUN cargo binstall dioxus-cli@${DX_VERSION} --root /.cargo -y --force
ENV PATH="/.cargo/bin:$PATH"

# Bundle with the release profile. `dx` also downloads the Tailwind CLI,
# wasm-bindgen and wasm-opt on first use, so the build needs network access.
RUN dx bundle --web --release

# ---------------------------------------------------------------------------
# Phase 3: slim runtime
# ---------------------------------------------------------------------------
FROM debian:${DEBIAN}-slim AS runtime

# CA certificates: the contact form talks to smtp.gmail.com over TLS.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --uid 10001 app

# `server` binary + `public/` (wasm, JS, CSS, assets).
COPY --from=builder /app/target/dx/meme-de-web/release/web/ /usr/local/app

# The server reads the news posts from `content/news` at runtime, relative to
# its working directory (src/data/news_post.rs), so they ship with the image.
COPY --from=builder /app/content /usr/local/app/content

# Listen on all interfaces. 8080 because the container runs as a non-root user
# and can't bind ports below 1024; map it to 80/443 on the host or proxy.
ENV PORT=8080
ENV IP=0.0.0.0
EXPOSE 8080

# The contact form (src/data/company_lead.rs) needs these at runtime. Don't
# bake them into the image; pass them with `-e` / `--env-file` / your
# orchestrator's secrets:
#   FORM_USER   Gmail account that sends the mails
#   FORM_PASS   its app password

WORKDIR /usr/local/app
USER app
ENTRYPOINT ["/usr/local/app/server"]
