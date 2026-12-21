# syntax=docker/dockerfile:1
# Build from the repository root: docker build -f dungeon-api/Dockerfile -t dungeon-api .

# Alpine uses musl, so the binary is linked statically and needs no libraries at runtime
FROM rust:1.100-alpine AS build
WORKDIR /src
COPY . .
# The downloaded crates and the build output are kept between builds,
# so a code change only recompiles the workspace and not every dependency.
# The cache is not part of the image, so the binary is copied out of it.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p dungeon-api \
    && cp target/release/dungeon-api /dungeon-api

# The image only contains the binary
FROM scratch
COPY --from=build /dungeon-api /dungeon-api

# Run the application as an unprivileged user
USER 1000:1000

EXPOSE 8000

ENTRYPOINT ["/dungeon-api", "--host", "0.0.0.0", "--port", "8000"]
