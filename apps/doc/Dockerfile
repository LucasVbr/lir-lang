# The user guide, in English and French, and the playground: one Starlight
# site, served under /lir/ by nginx. All are static files: the interpreter
# runs in the browser.
# Build from the repository root: docker build -f apps/doc/Dockerfile .

# The interpreter in WebAssembly
FROM rust:1-slim AS wasm
RUN rustup target add wasm32-unknown-unknown
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY examples ./examples
COPY web ./web
RUN cargo build --release --locked --manifest-path web/Cargo.toml --target wasm32-unknown-unknown

# The site, from the guide in docs/, the programs of examples/ and the
# grammar of the VS Code extension
FROM node:22-alpine AS site
WORKDIR /src/apps/doc
COPY apps/doc/package.json apps/doc/package-lock.json ./
RUN npm ci
COPY apps/doc ./
COPY docs ../../docs
COPY examples ../../examples
COPY editors/vscode/syntaxes ../../editors/vscode/syntaxes
COPY --from=wasm /src/web/target/wasm32-unknown-unknown/release/lir_web.wasm ./public/playground/lir.wasm
RUN npm run build

FROM nginx:1.27-alpine
COPY apps/doc/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=site /src/apps/doc/dist /usr/share/nginx/html/lir
