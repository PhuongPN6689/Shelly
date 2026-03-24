FROM rust:1.75-slim as builder

WORKDIR /usr/src/shelly
COPY . .

RUN cargo build --release -p shelly-backend

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/src/shelly/target/release/shelly-backend /usr/local/bin/shelly-backend

CMD ["shelly-backend"]
