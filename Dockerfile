# Installs the published npm package, so nothing is copied from this repository.
ARG VERSION=0.1.0

FROM node:22-alpine AS install
ARG VERSION
WORKDIR /app
RUN npm install --omit=dev --no-audit --no-fund daily-couple-question@${VERSION}

FROM alpine:3.22
ARG VERSION
LABEL org.opencontainers.image.title="daily-couple-question" \
      org.opencontainers.image.description="One open question per calendar day, the same for both partners, plus a days-together count." \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.url="https://duskfortwo.com/" \
      org.opencontainers.image.source="https://github.com/duskfortwo/daily-couple-question" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.vendor="Dusk" \
      io.modelcontextprotocol.server.name="com.duskfortwo/daily-couple-question"
RUN apk add --no-cache nodejs && adduser -D app
COPY --from=install /app /app
ENV NODE_ENV=production
USER app
ENTRYPOINT ["node", "/app/node_modules/daily-couple-question/dist/mcp.js"]
