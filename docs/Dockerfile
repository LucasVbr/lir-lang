# The user guide, in English and French, and the playground, served under
# /lir/ by nginx. All are static files: the interpreter runs in the browser.
# Build from the repository root: docker build -f docs/Dockerfile .

FROM alpine:3.21 AS build
ARG MDBOOK_VERSION=0.5.4
RUN wget -qO- "https://github.com/rust-lang/mdBook/releases/download/v${MDBOOK_VERSION}/mdbook-v${MDBOOK_VERSION}-$(uname -m)-unknown-linux-musl.tar.gz" \
    | tar xz -C /usr/local/bin
COPY docs /docs
RUN mdbook build /docs/en -d /site/lir/en \
 && mdbook build /docs/fr -d /site/lir/fr \
 && cp /docs/index.html /site/lir/index.html \
 && cp /docs/en/theme/favicon.svg /site/lir/favicon.svg

# The interpreter in WebAssembly
FROM rust:1-slim AS wasm
RUN rustup target add wasm32-unknown-unknown
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY examples ./examples
COPY web ./web
RUN cargo build --release --locked --manifest-path web/Cargo.toml --target wasm32-unknown-unknown

# The playground's pages
FROM node:22-alpine AS playground
WORKDIR /src/playground
COPY playground/package.json playground/package-lock.json ./
RUN npm ci --omit=dev
COPY playground ./
COPY examples ../examples
COPY --from=wasm /src/web/target/wasm32-unknown-unknown/release/lir_web.wasm ./public/lir.wasm
RUN npm run build

FROM nginx:1.27-alpine
COPY docs/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /site /usr/share/nginx/html
COPY --from=playground /src/playground/dist /usr/share/nginx/html/lir/playground
