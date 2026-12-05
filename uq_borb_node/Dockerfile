# ============================================================
# UQ BORB Node — ledger + API HTTP (noeud_service)
# Render : BORB_API=0.0.0.0:$PORT via le shell wrapper du CMD.
# L'état (data/borb_node/) est embarqué dans l'image : les soldes
# survivent aux redéploiements (disque Render free = éphémère,
# mais le snapshot de build fait foi à chaque (re)boot).
# ============================================================

# ---------- Build ----------
FROM rust:bookworm AS builder
WORKDIR /build

COPY Cargo.toml Cargo.lock build.rs ./
COPY src/ ./src/

RUN cargo build --release --bin noeud_service

# ---------- Runtime ----------
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /build/target/release/noeud_service ./noeud_service
COPY data/borb_node/ ./data/borb_node/

# Render injecte PORT ; le nœud écoute sur BORB_API.
EXPOSE 8787
CMD ["sh", "-c", "BORB_API=0.0.0.0:${PORT:-8787} exec ./noeud_service"]
