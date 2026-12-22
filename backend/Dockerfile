FROM rust:1-slim-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
# The cache mounts keep compiled dependencies between builds, so the binary is copied out of them.
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/ubuild-api /ubuild-api

# Certificates and glibc only: no shell, no package manager, no root.
FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /ubuild-api /ubuild-api
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s CMD ["/ubuild-api", "healthcheck"]
ENTRYPOINT ["/ubuild-api"]
