default:
    just --list

# Start PostgreSQL via docker compose
db:
    docker compose up -d
    @echo "Waiting for PostgreSQL to be ready..."
    @until docker compose exec postgres pg_isready -U player; do sleep 1; done

# Run sqlx migrations
migrate:
    sqlx migrate run --database-url postgres://player:player@localhost:5432/player --source migrations

# Scan a music directory
scan root:
    DATABASE_URL=postgres://player:player@localhost:5432/player cargo run --bin scanner -- --root {{root}}

# Run server in development mode
server:
    RUST_LOG=debug cargo run --bin server

# Build WASM frontend
build-frontend:
    cargo leptos build

# Watch and hot-reload everything
dev:
    cargo leptos watch

# Build release artifacts
release:
    cargo leptos build --release

# Check everything compiles
check:
    cargo check --workspace

# Run tests
test:
    cargo test --workspace
