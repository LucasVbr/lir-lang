# The user guide, in English and French, served under /lir-lang/ by nginx.
# Build from the repository root: docker build -f docs/Dockerfile .

FROM alpine:3.21 AS build
ARG MDBOOK_VERSION=0.5.4
RUN wget -qO- "https://github.com/rust-lang/mdBook/releases/download/v${MDBOOK_VERSION}/mdbook-v${MDBOOK_VERSION}-$(uname -m)-unknown-linux-musl.tar.gz" \
    | tar xz -C /usr/local/bin
COPY docs /docs
RUN mdbook build /docs/en -d /site/lir-lang/en \
 && mdbook build /docs/fr -d /site/lir-lang/fr \
 && cp /docs/index.html /site/lir-lang/index.html

FROM nginx:1.27-alpine
COPY docs/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /site /usr/share/nginx/html
