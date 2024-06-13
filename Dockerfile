FROM lukemathwalker/cargo-chef:latest-rust-bookworm AS chef
WORKDIR /revec

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef as builder
COPY --from=planner /revec/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin revec

FROM debian:bookworm-slim as runtime
WORKDIR /revec
COPY --from=builder /revec/target/release/revec /usr/local/bin

EXPOSE 8000
ENTRYPOINT [ "/usr/local/bin/revec" ]
