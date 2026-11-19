# Build from the repository root: docker build -f dungeon-api/Dockerfile -t dungeon-api .

# Alpine uses musl, so the binary is linked statically and needs no libraries at runtime
FROM rust:1.100-alpine AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p dungeon-api

# The image only contains the binary
FROM scratch
COPY --from=build /src/target/release/dungeon-api /dungeon-api

# Run the application as an unprivileged user
USER 1000:1000

EXPOSE 8000

ENTRYPOINT ["/dungeon-api", "--host", "0.0.0.0", "--port", "8000"]
