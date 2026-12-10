FROM rust:1.97-bookworm AS build
WORKDIR /app
COPY engine/Cargo.toml engine/Cargo.lock ./
COPY engine/src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 gamegpt
COPY --from=build /app/target/release/gamegpt-engine /usr/local/bin/gamegpt-engine
COPY public/data/playable-countries.json /app/data/playable-countries.json
COPY public/data/economy-profiles.json /app/data/economy-profiles.json
COPY public/data/regions.geojson /app/data/regions.geojson
COPY public/data/cities.geojson /app/data/cities.geojson
COPY public/data/region-aliases.json /app/data/region-aliases.json
COPY public/data/zones.json /app/data/zones.json
COPY public/data/scenarios.json /app/data/scenarios.json
RUN mkdir /app/save && chown gamegpt:gamegpt /app/save
USER gamegpt
ENV GAMEGPT_BIND=0.0.0.0:8081
ENV GAMEGPT_COUNTRIES=/app/data/playable-countries.json GAMEGPT_SAVE=/app/save/save.json
ENV GAMEGPT_ECONOMY=/app/data/economy-profiles.json
ENV GAMEGPT_REGIONS=/app/data/regions.geojson
ENV GAMEGPT_CITIES=/app/data/cities.geojson
ENV GAMEGPT_REGION_ALIASES=/app/data/region-aliases.json
ENV GAMEGPT_ZONES=/app/data/zones.json
ENV GAMEGPT_SCENARIOS=/app/data/scenarios.json
EXPOSE 8081
CMD ["gamegpt-engine"]
