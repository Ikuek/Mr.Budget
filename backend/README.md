# backend — Mr. Budget API (FastAPI)

REST/SSE API per design doc "2/4/6/7". Layers: API(`app/api`) -> services(`app/services`) ->
data(`app/db`, `app/models`). `APP_PERSISTENCE` switches persistence between `memory` (default, no DB) and `postgres`.

```sh
uv sync                                          # install dependencies
uv run uvicorn app.main:app --reload --port 3000 # http://127.0.0.1:3000 (docs: /docs)
uv run pytest -q                                 # unit / integration tests
```

Postgres mode uses `infra/docker-compose.yml` (PG16/Redis7/MinIO) and `migrations/0001_init.sql`.
Receipt parsing defaults to an offline stub. Set `ANTHROPIC_API_KEY` to use the Claude Vision path.
