"""Object Storage (S3-compatible / MinIO) — issues signed URLs for receipt images.

If S3 credentials are configured, boto3 issues a presigned PUT URL.
If unset (local/memory mode), it returns a local stub URL and the upload is a no-op.
"""

from __future__ import annotations

from app.config import Settings


def presign_put(image_key: str, settings: Settings) -> str:
    """Return a presigned PUT URL for uploading to the given key."""
    if not (settings.s3_endpoint_url and settings.s3_access_key and settings.s3_secret_key):
        # Local stub URL (memory mode). No real upload happens.
        return f"http://localhost:3000/local-upload/{image_key}"

    import boto3  # lazy import

    client = boto3.client(
        "s3",
        endpoint_url=settings.s3_endpoint_url,
        aws_access_key_id=settings.s3_access_key,
        aws_secret_access_key=settings.s3_secret_key,
    )
    return client.generate_presigned_url(
        "put_object",
        Params={"Bucket": settings.s3_bucket, "Key": image_key},
        ExpiresIn=900,  # 15 minutes (time-limited access)
    )
