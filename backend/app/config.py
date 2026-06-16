"""App settings (environment variables). Per design doc "3. Tech Stack / 7. Infra".

`APP_PERSISTENCE` selects the persistence layer (default memory so it runs without local Docker):
  - memory   : seeded in-memory implementation (no DB)
  - postgres : SQLAlchemy(async) + PostgreSQL 16
"""

from __future__ import annotations

from functools import lru_cache

from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_file=".env", env_file_encoding="utf-8", extra="ignore")

    app_name: str = "Mr. Budget API"

    # Persistence
    persistence: str = Field(default="memory", alias="APP_PERSISTENCE")
    database_url: str = Field(
        default="postgresql+asyncpg://budget:budget@localhost:5432/budget",
        alias="DATABASE_URL",
    )

    # Local JSON persistence for memory mode (empty string disables). Survives restarts
    # so accounts and the shared budget are not lost. Delete the file to reset.
    data_file: str = Field(default=".localdata.json", alias="DATA_FILE")

    # Redis (sessions / job state / cache / rate limiting)
    redis_url: str = Field(default="redis://localhost:6379/0", alias="REDIS_URL")

    # Object Storage (S3-compatible / MinIO)
    s3_endpoint_url: str | None = Field(default=None, alias="S3_ENDPOINT_URL")
    s3_access_key: str | None = Field(default=None, alias="S3_ACCESS_KEY")
    s3_secret_key: str | None = Field(default=None, alias="S3_SECRET_KEY")
    s3_bucket: str = Field(default="receipts", alias="S3_BUCKET")

    # AI (if unset, receipt_parser uses the offline stub)
    anthropic_api_key: str | None = Field(default=None, alias="ANTHROPIC_API_KEY")
    vision_model: str = Field(default="claude-opus-4-8", alias="VISION_MODEL")

    # CORS (frontend :8080)
    cors_origins: list[str] = Field(
        default=["http://127.0.0.1:8080", "http://localhost:8080"],
        alias="CORS_ORIGINS",
    )

    session_ttl_seconds: int = 60 * 60 * 24 * 7  # 7 days

    @property
    def use_postgres(self) -> bool:
        return self.persistence.lower() == "postgres"


@lru_cache
def get_settings() -> Settings:
    return Settings()
