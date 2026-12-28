FROM rust:1.96-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* && groupadd -g 10001 observe && useradd -u 10001 -g observe -M observe && install -d -m 0700 -o observe -g observe /data
COPY --from=builder /src/target/release/lintel-observe /usr/local/bin/lintel-observe
USER observe
ENV OBS_DATA=/data OBS_HOST=0.0.0.0
EXPOSE 8787
ENTRYPOINT ["lintel-observe"]
CMD ["serve"]
