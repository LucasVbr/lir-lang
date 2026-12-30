# The playground: the interpreter in WebAssembly, served by Hono under
# /lir-lang/playground/. Build from the repository root:
#   docker build -f playground/Dockerfile .

FROM rust:1-slim AS wasm
RUN rustup target add wasm32-unknown-unknown
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY examples ./examples
COPY web ./web
RUN cargo build --release --locked --manifest-path web/Cargo.toml --target wasm32-unknown-unknown

FROM node:22-alpine

WORKDIR /app
ENV NODE_ENV=production
ENV BASE_PATH=/lir-lang/playground
ENV EXAMPLES_DIR=/app/examples

COPY playground/package.json playground/package-lock.json ./
RUN npm ci --omit=dev && npm cache clean --force

COPY playground/src ./src
COPY playground/views ./views
COPY playground/public ./public
COPY playground/demos ./demos
COPY examples ./examples
COPY --from=wasm /src/web/target/wasm32-unknown-unknown/release/lir_web.wasm ./public/lir.wasm

USER node
EXPOSE 3000
CMD ["node", "src/index.ts"]
