FROM rust:1-slim-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
# Dependencies get their own layer, so later builds compile only UBuild. Cache mounts would be simpler, but Railway rejects
# them without a service id in the file.
RUN mkdir src && touch src/lib.rs && echo 'fn main() {}' > src/main.rs && cargo build --release --locked && rm -r src
COPY src ./src
# Cargo compares dates, and copied files can be older than the empty ones above.
RUN touch src/lib.rs src/main.rs && cargo build --release --locked

# Certificates and glibc only: no shell, no package manager, no root.
FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /app/target/release/ubuild-api /ubuild-api
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s CMD ["/ubuild-api", "healthcheck"]
ENTRYPOINT ["/ubuild-api"]
